//! Conservative normalization of firmware memory descriptors for UBS inventory.
//!
//! This layer deliberately does not emit RDR records or grant access rights.
//! It classifies each firmware descriptor and marks whole descriptors that
//! intersect a live loader reservation as unavailable to the general allocator.
//! Fine-grained splitting and effective cache-policy derivation are required
//! before these entries can become wire-level RDR resources.

use crate::memory_map::{
    MemoryMapSnapshot, MemoryRegion, MemoryRegionKind, TransitionMemoryPlan,
    MAX_MEMORY_REGIONS,
};

pub const CLASS_UNKNOWN: u16 = 0;
pub const CLASS_USABLE_RAM: u16 = 1;
pub const CLASS_RESERVED_RAM: u16 = 2;
pub const CLASS_BOOT_ALLOCATION: u16 = 3;
pub const CLASS_FIRMWARE_OWNED: u16 = 4;
pub const CLASS_PERSISTENT_MEMORY: u16 = 5;
pub const CLASS_DEVICE_MEMORY: u16 = 6;
pub const CLASS_UNUSABLE: u16 = 7;
pub const CLASS_SPECIAL_PURPOSE: u16 = 8;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MemoryInventoryEntry {
    /// Original, losslessly preserved firmware descriptor.
    pub region: MemoryRegion,
    /// Candidate ABI 1.0 classification registry value.
    pub classification: u16,
    /// True only when this complete descriptor is a conventional-memory
    /// candidate and does not intersect any live transition reservation.
    pub allocator_candidate: bool,
    /// A reservation intersects this descriptor. The entire descriptor is
    /// withheld until finer-grained resource splitting is implemented.
    pub contains_reservation: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemoryInventoryError {
    TooManyRegions,
    InvalidReservation,
    AddressOverflow,
}

pub struct MemoryInventory {
    entries: [Option<MemoryInventoryEntry>; MAX_MEMORY_REGIONS],
    count: usize,
}

impl MemoryInventory {
    pub fn build(
        map: &MemoryMapSnapshot,
        reservations: &TransitionMemoryPlan,
    ) -> Result<Self, MemoryInventoryError> {
        if map.len() > MAX_MEMORY_REGIONS {
            return Err(MemoryInventoryError::TooManyRegions);
        }

        let mut inventory = Self {
            entries: [None; MAX_MEMORY_REGIONS],
            count: 0,
        };

        // A ledger built against another/stale snapshot must never silently
        // disappear from the inventory.
        for reservation_index in 0..reservations.len() {
            let reservation = reservations.reservation(reservation_index)
                .ok_or(MemoryInventoryError::InvalidReservation)?;
            if reservation.length == 0 {
                return Err(MemoryInventoryError::InvalidReservation);
            }
            let reservation_end = reservation.physical_start
                .checked_add(reservation.length)
                .ok_or(MemoryInventoryError::AddressOverflow)?;
            let contained = (0..map.len()).any(|index| {
                map.region(index).is_some_and(|region| {
                    reservation.physical_start >= region.physical_start
                        && region.physical_end().is_some_and(|end| reservation_end <= end)
                })
            });
            if !contained {
                return Err(MemoryInventoryError::InvalidReservation);
            }
        }

        for index in 0..map.len() {
            let region = map.region(index).ok_or(MemoryInventoryError::TooManyRegions)?;
            let region_end = region.physical_end().ok_or(MemoryInventoryError::AddressOverflow)?;
            let mut contains_reservation = false;

            for reservation_index in 0..reservations.len() {
                let reservation = reservations.reservation(reservation_index)
                    .ok_or(MemoryInventoryError::InvalidReservation)?;
                if reservation.length == 0 {
                    return Err(MemoryInventoryError::InvalidReservation);
                }
                let reservation_end = reservation.physical_start
                    .checked_add(reservation.length)
                    .ok_or(MemoryInventoryError::AddressOverflow)?;
                if region.physical_start < reservation_end
                    && reservation.physical_start < region_end
                {
                    contains_reservation = true;
                }
            }

            // Never describe an entire descriptor as allocatable when any
            // portion is reserved. Until split-resource support exists, the
            // whole conventional descriptor is conservatively withheld.
            let classification = match (region.kind, contains_reservation) {
                (MemoryRegionKind::Conventional, true) => CLASS_RESERVED_RAM,
                (MemoryRegionKind::BootServicesCode | MemoryRegionKind::BootServicesData, true) => CLASS_BOOT_ALLOCATION,
                (kind, _) => classify_region(kind),
            };
            let allocator_candidate = region.kind == MemoryRegionKind::Conventional
                && !contains_reservation;

            inventory.entries[inventory.count] = Some(MemoryInventoryEntry {
                region,
                classification,
                allocator_candidate,
                contains_reservation,
            });
            inventory.count += 1;
        }

        Ok(inventory)
    }

    pub const fn len(&self) -> usize { self.count }
    pub const fn is_empty(&self) -> bool { self.count == 0 }

    pub fn entry(&self, index: usize) -> Option<MemoryInventoryEntry> {
        self.entries.get(index).copied().flatten()
    }

    pub fn allocatable_bytes(&self) -> u64 {
        self.entries[..self.count].iter().flatten()
            .filter(|entry| entry.allocator_candidate)
            .fold(0u64, |total, entry| total.saturating_add(entry.region.length))
    }
}

fn classify_region(kind: MemoryRegionKind) -> u16 {
    match kind {
        MemoryRegionKind::Conventional => CLASS_USABLE_RAM,
        MemoryRegionKind::LoaderCode
        | MemoryRegionKind::LoaderData => CLASS_BOOT_ALLOCATION,
        MemoryRegionKind::BootServicesCode
        | MemoryRegionKind::BootServicesData => CLASS_FIRMWARE_OWNED,
        MemoryRegionKind::RuntimeServicesCode
        | MemoryRegionKind::RuntimeServicesData => CLASS_FIRMWARE_OWNED,
        MemoryRegionKind::AcpiReclaim
        | MemoryRegionKind::AcpiNvs => CLASS_RESERVED_RAM,
        MemoryRegionKind::Persistent => CLASS_PERSISTENT_MEMORY,
        MemoryRegionKind::Mmio => CLASS_DEVICE_MEMORY,
        MemoryRegionKind::Unusable => CLASS_UNUSABLE,
        MemoryRegionKind::Reserved
        | MemoryRegionKind::MmioPortSpace
        | MemoryRegionKind::PalCode
        | MemoryRegionKind::Unaccepted => CLASS_SPECIAL_PURPOSE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory_map::{MemoryRegion, PAGE_SIZE};

    fn map(regions: &[MemoryRegion]) -> MemoryMapSnapshot {
        let mut slots = [None; MAX_MEMORY_REGIONS];
        for (index, region) in regions.iter().copied().enumerate() {
            slots[index] = Some(region);
        }
        MemoryMapSnapshot {
            regions: slots,
            count: regions.len(),
            descriptor_size: 40,
            descriptor_version: 1,
        }
    }

    fn region(start: u64, pages: u64, kind: MemoryRegionKind) -> MemoryRegion {
        MemoryRegion {
            physical_start: start,
            length: pages * PAGE_SIZE,
            kind,
            attributes: 0x8000_0000_0000_0008,
        }
    }

    #[test]
    fn conventional_memory_without_reservations_is_only_allocator_candidate() {
        let snapshot = map(&[region(0x100000, 8, MemoryRegionKind::Conventional)]);
        let inventory = MemoryInventory::build(&snapshot, &TransitionMemoryPlan::new()).unwrap();
        let entry = inventory.entry(0).unwrap();
        assert_eq!(entry.classification, CLASS_USABLE_RAM);
        assert!(entry.allocator_candidate);
        assert!(!entry.contains_reservation);
        assert_eq!(inventory.allocatable_bytes(), 8 * PAGE_SIZE);
    }

    #[test]
    fn any_reservation_withholds_the_whole_descriptor() {
        let snapshot = map(&[region(0x100000, 8, MemoryRegionKind::Conventional)]);
        let mut reservations = TransitionMemoryPlan::new();
        // The inventory consumes a validated ledger; construct a valid
        // reservation through the public API, as production code does.
        reservations.reserve(&snapshot, crate::memory_map::ReservationKind::Other,
            0x102000, PAGE_SIZE).unwrap();
        let inventory = MemoryInventory::build(&snapshot, &reservations).unwrap();
        let entry = inventory.entry(0).unwrap();
        assert_eq!(entry.classification, CLASS_RESERVED_RAM);
        assert!(!entry.allocator_candidate);
        assert!(entry.contains_reservation);
        assert_eq!(inventory.allocatable_bytes(), 0);
    }

    #[test]
    fn firmware_and_device_memory_are_never_allocator_candidates() {
        let snapshot = map(&[
            region(0x100000, 1, MemoryRegionKind::BootServicesData),
            region(0x200000, 1, MemoryRegionKind::RuntimeServicesData),
            region(0x300000, 1, MemoryRegionKind::Mmio),
            region(0x400000, 1, MemoryRegionKind::AcpiReclaim),
            region(0x500000, 1, MemoryRegionKind::Persistent),
        ]);
        let inventory = MemoryInventory::build(&snapshot, &TransitionMemoryPlan::new()).unwrap();
        assert_eq!(inventory.entry(0).unwrap().classification, CLASS_FIRMWARE_OWNED);
        assert_eq!(inventory.entry(1).unwrap().classification, CLASS_FIRMWARE_OWNED);
        assert_eq!(inventory.entry(2).unwrap().classification, CLASS_DEVICE_MEMORY);
        assert_eq!(inventory.entry(3).unwrap().classification, CLASS_RESERVED_RAM);
        assert_eq!(inventory.entry(4).unwrap().classification, CLASS_PERSISTENT_MEMORY);
        assert_eq!(inventory.allocatable_bytes(), 0);
    }

    #[test]
    fn original_firmware_attributes_survive_normalization() {
        let snapshot = map(&[region(0x100000, 1, MemoryRegionKind::Conventional)]);
        let inventory = MemoryInventory::build(&snapshot, &TransitionMemoryPlan::new()).unwrap();
        assert_eq!(inventory.entry(0).unwrap().region.attributes, 0x8000_0000_0000_0008);
    }
}
