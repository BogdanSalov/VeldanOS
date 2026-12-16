//! Bounded, lossless splitting of firmware memory descriptors around live reservations.
//!
//! This is an intermediate inventory, not an RDR producer. It preserves raw
//! firmware attributes and does not infer ownership, access rights, cache policy,
//! or post-ExitBootServices reclamation.

use crate::memory_map::{
    MemoryMapSnapshot, MemoryRegion, MemoryRegionKind, TransitionMemoryPlan,
    MAX_MEMORY_REGIONS, MAX_TRANSITION_RESERVATIONS,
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

/// At most two extra fragments are introduced by each non-overlapping
/// reservation (one free prefix and one reserved fragment).
pub const MAX_MEMORY_INVENTORY_ENTRIES: usize =
    MAX_MEMORY_REGIONS + (MAX_TRANSITION_RESERVATIONS * 2);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MemoryInventoryEntry {
    /// Fragment of the original firmware descriptor; attributes are unchanged.
    pub region: MemoryRegion,
    /// Candidate ABI 1.0 classification registry value.
    pub classification: u16,
    /// Only unreserved conventional RAM is an allocator candidate.
    pub allocator_candidate: bool,
    /// This exact fragment is covered by a live transition reservation.
    pub reserved_by_loader: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemoryInventoryError {
    TooManyRegions,
    InvalidReservation,
    AddressOverflow,
    CapacityExceeded,
}

#[derive(Debug)]
pub struct MemoryInventory {
    entries: [Option<MemoryInventoryEntry>; MAX_MEMORY_INVENTORY_ENTRIES],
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

        // Validate the complete ledger before emitting any fragment. A stale
        // reservation must never silently disappear from the inventory.
        for reservation_index in 0..reservations.len() {
            let reservation = reservations.reservation(reservation_index)
                .ok_or(MemoryInventoryError::InvalidReservation)?;
            if reservation.length == 0
                || reservation.physical_start % crate::memory_map::PAGE_SIZE != 0
                || reservation.length % crate::memory_map::PAGE_SIZE != 0
            {
                return Err(MemoryInventoryError::InvalidReservation);
            }
            let end = reservation.physical_start.checked_add(reservation.length)
                .ok_or(MemoryInventoryError::AddressOverflow)?;
            let containing = (0..map.len()).filter(|&i| {
                map.region(i).is_some_and(|r| {
                    r.physical_start <= reservation.physical_start
                        && r.physical_end().is_some_and(|re| end <= re)
                })
            }).count();
            if containing != 1 {
                return Err(MemoryInventoryError::InvalidReservation);
            }
        }

        let mut inventory = Self {
            entries: [None; MAX_MEMORY_INVENTORY_ENTRIES],
            count: 0,
        };

        for index in 0..map.len() {
            let original = map.region(index).ok_or(MemoryInventoryError::TooManyRegions)?;
            let region_end = original.physical_end()
                .ok_or(MemoryInventoryError::AddressOverflow)?;
            let mut cursor = original.physical_start;

            loop {
                // Find the lowest reservation start at or after cursor that
                // intersects this descriptor. Ledger order is intentionally
                // irrelevant.
                let mut next: Option<(u64, u64)> = None;
                for reservation_index in 0..reservations.len() {
                    let r = reservations.reservation(reservation_index)
                        .ok_or(MemoryInventoryError::InvalidReservation)?;
                    let r_end = r.physical_start.checked_add(r.length)
                        .ok_or(MemoryInventoryError::AddressOverflow)?;
                    if r.physical_start >= cursor && r.physical_start < region_end
                        && next.map_or(true, |(start, _)| r.physical_start < start)
                    {
                        next = Some((r.physical_start, r_end));
                    }
                }

                let Some((reserved_start, reserved_end)) = next else {
                    if cursor < region_end {
                        inventory.push_fragment(original, cursor, region_end, false)?;
                    }
                    break;
                };

                if reserved_start > cursor {
                    inventory.push_fragment(original, cursor, reserved_start, false)?;
                }
                inventory.push_fragment(original, reserved_start, reserved_end, true)?;
                cursor = reserved_end;
            }
        }

        Ok(inventory)
    }

    fn push_fragment(
        &mut self,
        original: MemoryRegion,
        start: u64,
        end: u64,
        reserved: bool,
    ) -> Result<(), MemoryInventoryError> {
        if start >= end || self.count == MAX_MEMORY_INVENTORY_ENTRIES {
            return Err(MemoryInventoryError::CapacityExceeded);
        }
        let region = MemoryRegion {
            physical_start: start,
            length: end.checked_sub(start).ok_or(MemoryInventoryError::AddressOverflow)?,
            kind: original.kind,
            attributes: original.attributes,
        };
        let classification = if reserved {
            CLASS_BOOT_ALLOCATION
        } else {
            classify_region(original.kind)
        };
        let allocator_candidate = !reserved && original.kind == MemoryRegionKind::Conventional;
        self.entries[self.count] = Some(MemoryInventoryEntry {
            region,
            classification,
            allocator_candidate,
            reserved_by_loader: reserved,
        });
        self.count += 1;
        Ok(())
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
        MemoryRegionKind::LoaderCode | MemoryRegionKind::LoaderData => CLASS_BOOT_ALLOCATION,
        MemoryRegionKind::BootServicesCode | MemoryRegionKind::BootServicesData
        | MemoryRegionKind::RuntimeServicesCode | MemoryRegionKind::RuntimeServicesData => CLASS_FIRMWARE_OWNED,
        MemoryRegionKind::AcpiReclaim | MemoryRegionKind::AcpiNvs => CLASS_RESERVED_RAM,
        MemoryRegionKind::Persistent => CLASS_PERSISTENT_MEMORY,
        MemoryRegionKind::Mmio => CLASS_DEVICE_MEMORY,
        MemoryRegionKind::Unusable => CLASS_UNUSABLE,
        MemoryRegionKind::Reserved | MemoryRegionKind::MmioPortSpace
        | MemoryRegionKind::PalCode | MemoryRegionKind::Unaccepted => CLASS_SPECIAL_PURPOSE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory_map::{MemoryRegion, ReservationKind, TransitionMemoryPlan, PAGE_SIZE};

    fn map(regions: &[MemoryRegion]) -> MemoryMapSnapshot {
        let mut slots = [None; MAX_MEMORY_REGIONS];
        for (index, region) in regions.iter().copied().enumerate() {
            slots[index] = Some(region);
        }
        MemoryMapSnapshot { regions: slots, count: regions.len(), descriptor_size: 40, descriptor_version: 1 }
    }

    fn region(start: u64, pages: u64, kind: MemoryRegionKind) -> MemoryRegion {
        MemoryRegion { physical_start: start, length: pages * PAGE_SIZE, kind, attributes: 0x8000_0000_0000_0008 }
    }

    #[test]
    fn conventional_descriptor_is_split_around_reservation() {
        let snapshot = map(&[region(0x100000, 8, MemoryRegionKind::Conventional)]);
        let mut reservations = TransitionMemoryPlan::new();
        reservations.reserve(&snapshot, ReservationKind::Other, 0x102000, 2 * PAGE_SIZE).unwrap();
        let inventory = MemoryInventory::build(&snapshot, &reservations).unwrap();
        assert_eq!(inventory.len(), 3);
        let before = inventory.entry(0).unwrap();
        let reserved = inventory.entry(1).unwrap();
        let after = inventory.entry(2).unwrap();
        assert_eq!((before.region.physical_start, before.region.length), (0x100000, 2 * PAGE_SIZE));
        assert_eq!((reserved.region.physical_start, reserved.region.length), (0x102000, 2 * PAGE_SIZE));
        assert_eq!((after.region.physical_start, after.region.length), (0x104000, 4 * PAGE_SIZE));
        assert!(before.allocator_candidate && after.allocator_candidate);
        assert!(!reserved.allocator_candidate && reserved.reserved_by_loader);
        assert_eq!(reserved.classification, CLASS_BOOT_ALLOCATION);
        assert_eq!(inventory.allocatable_bytes(), 6 * PAGE_SIZE);
        assert!(inventory.entry(0).unwrap().region.attributes == 0x8000_0000_0000_0008);
    }

    #[test]
    fn multiple_reservations_are_sorted_and_split_without_gaps_or_overlap() {
        let snapshot = map(&[region(0x100000, 10, MemoryRegionKind::Conventional)]);
        let mut reservations = TransitionMemoryPlan::new();
        reservations.reserve(&snapshot, ReservationKind::Other, 0x106000, PAGE_SIZE).unwrap();
        reservations.reserve(&snapshot, ReservationKind::Other, 0x102000, PAGE_SIZE).unwrap();
        let inventory = MemoryInventory::build(&snapshot, &reservations).unwrap();
        assert_eq!(inventory.len(), 5);
        let expected = [(0x100000, 2), (0x102000, 1), (0x103000, 3), (0x106000, 1), (0x107000, 3)];
        for (i, (start, pages)) in expected.into_iter().enumerate() {
            let entry = inventory.entry(i).unwrap();
            assert_eq!(entry.region.physical_start, start);
            assert_eq!(entry.region.length, pages * PAGE_SIZE);
        }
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
    fn reservation_in_boot_services_splits_firmware_ownership_only_for_live_fragment() {
        let snapshot = map(&[region(0x200000, 4, MemoryRegionKind::BootServicesData)]);
        let mut reservations = TransitionMemoryPlan::new();
        reservations.reserve(&snapshot, ReservationKind::ActiveStack, 0x201000, PAGE_SIZE).unwrap();
        let inventory = MemoryInventory::build(&snapshot, &reservations).unwrap();
        assert_eq!(inventory.len(), 3);
        assert_eq!(inventory.entry(0).unwrap().classification, CLASS_FIRMWARE_OWNED);
        assert_eq!(inventory.entry(1).unwrap().classification, CLASS_BOOT_ALLOCATION);
        assert_eq!(inventory.entry(2).unwrap().classification, CLASS_FIRMWARE_OWNED);
        assert!(!inventory.entry(0).unwrap().reserved_by_loader);
        assert!(inventory.entry(1).unwrap().reserved_by_loader);
    }

    #[test]
    fn stale_reservations_outside_snapshot_are_rejected() {
        let snapshot = map(&[region(0x100000, 2, MemoryRegionKind::Conventional)]);
        let mut reservations = TransitionMemoryPlan::new();
        reservations.reserve(&snapshot, ReservationKind::Other, 0x100000, PAGE_SIZE).unwrap();
        let other = map(&[region(0x300000, 2, MemoryRegionKind::Conventional)]);
        assert_eq!(MemoryInventory::build(&other, &reservations).unwrap_err(), MemoryInventoryError::InvalidReservation);
    }
}
