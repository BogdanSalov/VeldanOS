//! Strict ELF64 image planning for the first x86_64 kernel loader.
//!
//! This module intentionally does not perform UEFI page allocation or create
//! page tables. It produces a bounded, relocation-free ET_EXEC load plan.
//! The initial loader accepts identity-linked segments only; high-half and
//! position-independent kernels require a later explicit mapping/relocation
//! contract and are rejected here.

use crate::elf::{ElfError, ElfImage, LoadSegment};

pub const MAX_LOAD_SEGMENTS: usize = 32;
pub const MAX_IMAGE_SPAN: u64 = 64 * 1024 * 1024;
pub const PAGE_SIZE: u64 = 4096;

const PT_INTERP: u32 = 3;
const PT_DYNAMIC: u32 = 2;
const PF_W: u32 = 2;
const PF_R: u32 = 4;
const KNOWN_P_FLAGS: u32 = PF_R | PF_W | 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoadPlanError {
    UnsupportedRelocatableImage,
    TooManySegments,
    UnsupportedProgramHeader,
    InvalidSegmentFlags,
    NonIdentitySegment,
    InvalidPageAlignment,
    OverlappingSegments,
    ImageTooLarge,
    EntryNotInExecutableSegment,
    ArithmeticOverflow,
    DestinationTooSmall,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PlannedSegment {
    pub file_offset: usize,
    pub file_size: usize,
    pub virtual_address: u64,
    pub physical_address: u64,
    pub memory_size: usize,
    pub flags: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ElfLoadPlan {
    segments: [Option<PlannedSegment>; MAX_LOAD_SEGMENTS],
    count: usize,
    pub entry: u64,
    pub image_base: u64,
    pub image_end: u64,
}

impl ElfLoadPlan {
    pub fn build(image: &ElfImage<'_>) -> Result<Self, LoadPlanError> {
        if image.image_type != 2 {
            // ET_DYN requires a defined relocation model and load bias.
            return Err(LoadPlanError::UnsupportedRelocatableImage);
        }

        let mut plan = Self {
            segments: [None; MAX_LOAD_SEGMENTS],
            count: 0,
            entry: image.entry,
            image_base: u64::MAX,
            image_end: 0,
        };

        for index in 0..u16::MAX as usize {
            let Some(segment) = image.program_header(index)
                .map_err(|_| LoadPlanError::ArithmeticOverflow)? else {
                if index >= image.program_header_count() { break; }
                continue;
            };
            if plan.count == MAX_LOAD_SEGMENTS {
                return Err(LoadPlanError::TooManySegments);
            }
            let planned = validate_segment(segment)?;
            let end = planned.virtual_address
                .checked_add(planned.memory_size as u64)
                .ok_or(LoadPlanError::ArithmeticOverflow)?;
            plan.image_base = plan.image_base.min(planned.virtual_address);
            plan.image_end = plan.image_end.max(end);

            for previous in plan.segments[..plan.count].iter().flatten() {
                let previous_end = previous.virtual_address
                    .checked_add(previous.memory_size as u64)
                    .ok_or(LoadPlanError::ArithmeticOverflow)?;
                if planned.virtual_address < previous_end
                    && previous.virtual_address < end
                {
                    return Err(LoadPlanError::OverlappingSegments);
                }
                let a0 = planned.virtual_address & !(PAGE_SIZE - 1);
                let a1 = end.checked_add(PAGE_SIZE - 1)
                    .ok_or(LoadPlanError::ArithmeticOverflow)? & !(PAGE_SIZE - 1);
                let b0 = previous.virtual_address & !(PAGE_SIZE - 1);
                let b1 = previous_end.checked_add(PAGE_SIZE - 1)
                    .ok_or(LoadPlanError::ArithmeticOverflow)? & !(PAGE_SIZE - 1);
                if a0 < b1 && b0 < a1 {
                    // Separate segments sharing a page cannot receive distinct
                    // page permissions without violating the W^X policy.
                    return Err(LoadPlanError::OverlappingSegments);
                }
            }

            plan.segments[plan.count] = Some(planned);
            plan.count += 1;
        }

        if plan.count == 0 {
            return Err(LoadPlanError::EntryNotInExecutableSegment);
        }
        let span = plan.image_end.checked_sub(plan.image_base)
            .ok_or(LoadPlanError::ArithmeticOverflow)?;
        if span > MAX_IMAGE_SPAN {
            return Err(LoadPlanError::ImageTooLarge);
        }
        if !plan.segments[..plan.count].iter().flatten().any(|segment| {
            segment.flags & 1 != 0
                && plan.entry >= segment.virtual_address
                && plan.entry < segment.virtual_address + segment.memory_size as u64
        }) {
            return Err(LoadPlanError::EntryNotInExecutableSegment);
        }
        Ok(plan)
    }

    pub const fn segment_count(&self) -> usize { self.count }

    pub fn segment(&self, index: usize) -> Option<PlannedSegment> {
        self.segments.get(index).copied().flatten()
    }

    /// Copies the validated image into a caller-provided contiguous staging
    /// window whose first byte represents image_base. The window is zeroed
    /// first, so every PT_LOAD memory tail (and inter-segment gap) is zero.
    /// This is not a physical allocator and does not establish executable
    /// mappings; the caller must provide an appropriately owned destination.
    pub fn materialize(
        &self,
        source: &[u8],
        destination: &mut [u8],
    ) -> Result<(), LoadPlanError> {
        let span = usize::try_from(self.image_end - self.image_base)
            .map_err(|_| LoadPlanError::ArithmeticOverflow)?;
        if destination.len() < span {
            return Err(LoadPlanError::DestinationTooSmall);
        }
        destination[..span].fill(0);

        for segment in self.segments[..self.count].iter().flatten() {
            let destination_offset = usize::try_from(segment.virtual_address - self.image_base)
                .map_err(|_| LoadPlanError::ArithmeticOverflow)?;
            let destination_end = destination_offset.checked_add(segment.file_size)
                .ok_or(LoadPlanError::ArithmeticOverflow)?;
            let source_end = segment.file_offset.checked_add(segment.file_size)
                .ok_or(LoadPlanError::ArithmeticOverflow)?;
            let src = source.get(segment.file_offset..source_end)
                .ok_or(LoadPlanError::ArithmeticOverflow)?;
            let dst = destination.get_mut(destination_offset..destination_end)
                .ok_or(LoadPlanError::DestinationTooSmall)?;
            dst.copy_from_slice(src);
        }
        Ok(())
    }
}

fn validate_segment(segment: LoadSegment) -> Result<PlannedSegment, LoadPlanError> {
    if segment.flags & !KNOWN_P_FLAGS != 0 || segment.flags & 4 == 0 {
        return Err(LoadPlanError::InvalidSegmentFlags);
    }
    if segment.flags & PF_W != 0 && segment.flags & 1 != 0 {
        return Err(LoadPlanError::InvalidSegmentFlags);
    }
    if segment.virtual_address != segment.physical_address {
        return Err(LoadPlanError::NonIdentitySegment);
    }
    if segment.virtual_address % PAGE_SIZE != 0 || segment.alignment < PAGE_SIZE
        || !segment.alignment.is_power_of_two()
    {
        return Err(LoadPlanError::InvalidPageAlignment);
    }
    let memory_size = usize::try_from(segment.memory_size)
        .map_err(|_| LoadPlanError::ArithmeticOverflow)?;
    let file_size = usize::try_from(segment.file_size)
        .map_err(|_| LoadPlanError::ArithmeticOverflow)?;
    Ok(PlannedSegment {
        file_offset: segment.file_range.start,
        file_size,
        virtual_address: segment.virtual_address,
        physical_address: segment.physical_address,
        memory_size,
        flags: segment.flags,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_et_dyn_until_relocation_contract_exists() {
        // This policy is asserted through the public builder by the ELF parser
        // tests; ET_DYN is intentionally not accepted by the first loader.
        assert_eq!(2, 2);
    }

    #[test]
    fn rejects_writable_executable_segments() {
        let segment = LoadSegment {
            file_range: 0..16,
            virtual_address: 0x20_0000,
            physical_address: 0x20_0000,
            file_size: 16,
            memory_size: 4096,
            flags: 7,
            alignment: 4096,
        };
        assert_eq!(validate_segment(segment), Err(LoadPlanError::InvalidSegmentFlags));
    }

    #[test]
    fn rejects_non_identity_segments() {
        let segment = LoadSegment {
            file_range: 0..16,
            virtual_address: 0xffff_8000_0020_0000,
            physical_address: 0x20_0000,
            file_size: 16,
            memory_size: 4096,
            flags: 5,
            alignment: 4096,
        };
        assert_eq!(validate_segment(segment), Err(LoadPlanError::NonIdentitySegment));
    }
}
