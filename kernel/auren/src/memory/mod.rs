//! Architecture-independent early memory accounting.
//!
//! Physical addresses are not pointers. Mapping requires an architecture
//! backend and explicit authority over both the frame and virtual address.

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct PhysAddr(pub u64);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct VirtAddr(pub u64);

pub const FRAME_SIZE: u64 = 4096;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemoryError {
    InvalidRange,
    Overlap,
    Capacity,
    UnknownAllocation,
    Exhausted,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Range {
    start: u64,
    end: u64,
}

/// Bounded single-CPU boot allocator. Metadata lives outside the managed RAM.
/// Does not allocate heap memory, map frames, or infer unreported free RAM.
pub struct FrameAllocator<const N: usize, const PAGE: u64 = FRAME_SIZE> {
    free: [Option<Range>; N],
    allocated: [Option<u64>; N],
}
impl<const N: usize, const PAGE: u64> Default for FrameAllocator<N, PAGE> {
    fn default() -> Self {
        Self::new()
    }
}
impl<const N: usize, const PAGE: u64> FrameAllocator<N, PAGE> {
    pub const fn new() -> Self {
        Self {
            free: [None; N],
            allocated: [None; N],
        }
    }
    /// Only call with an exclusive, explicitly allocatable physical extent.
    pub fn add_region(&mut self, base: PhysAddr, length: u64) -> Result<(), MemoryError> {
        if !PAGE.is_power_of_two() {
            return Err(MemoryError::InvalidRange);
        }
        let end = base
            .0
            .checked_add(length)
            .ok_or(MemoryError::InvalidRange)?;
        let start = base
            .0
            .checked_add(PAGE - 1)
            .ok_or(MemoryError::InvalidRange)?
            & !(PAGE - 1);
        let end = end & !(PAGE - 1);
        if start >= end {
            return Err(MemoryError::InvalidRange);
        }
        if self
            .allocated
            .iter()
            .flatten()
            .any(|&p| p >= start && p < end)
        {
            return Err(MemoryError::Overlap);
        }
        self.insert(Range { start, end })
    }
    fn insert(&mut self, mut range: Range) -> Result<(), MemoryError> {
        if self
            .free
            .iter()
            .flatten()
            .any(|r| range.start < r.end && r.start < range.end)
        {
            return Err(MemoryError::Overlap);
        }
        let slot = self.free.iter().position(Option::is_none);
        if slot.is_none()
            && !self
                .free
                .iter()
                .flatten()
                .any(|r| r.end == range.start || r.start == range.end)
        {
            return Err(MemoryError::Capacity);
        }
        for entry in &mut self.free {
            if let Some(r) = *entry
                && (r.end == range.start || r.start == range.end)
            {
                range.start = range.start.min(r.start);
                range.end = range.end.max(r.end);
                *entry = None;
            }
        }
        let index = self
            .free
            .iter()
            .position(Option::is_none)
            .ok_or(MemoryError::Capacity)?;
        self.free[index] = Some(range);
        Ok(())
    }
    pub fn allocate(&mut self) -> Result<PhysAddr, MemoryError> {
        let slot = self
            .allocated
            .iter()
            .position(Option::is_none)
            .ok_or(MemoryError::Capacity)?;
        let free = self
            .free
            .iter_mut()
            .flatten()
            .next()
            .ok_or(MemoryError::Exhausted)?;
        let address = free.start;
        free.start += PAGE;
        self.allocated[slot] = Some(address);
        if free.start == free.end {
            let i = self
                .free
                .iter()
                .position(|r| r.is_some_and(|r| r.start == r.end))
                .unwrap();
            self.free[i] = None;
        }
        Ok(PhysAddr(address))
    }
    pub fn release(&mut self, frame: PhysAddr) -> Result<(), MemoryError> {
        let slot = self
            .allocated
            .iter()
            .position(|p| *p == Some(frame.0))
            .ok_or(MemoryError::UnknownAllocation)?;
        let end = frame.0.checked_add(PAGE).ok_or(MemoryError::InvalidRange)?;
        self.insert(Range {
            start: frame.0,
            end,
        })?;
        self.allocated[slot] = None;
        Ok(())
    }
    pub fn free_frames(&self) -> u64 {
        self.free
            .iter()
            .flatten()
            .map(|r| (r.end - r.start) / PAGE)
            .sum()
    }
}

/// A future architecture backend implements translation and TLB maintenance.
/// Implementations must enforce page alignment, ownership and permissions.
pub trait AddressSpace {
    type Error;
    fn translate(&self, address: VirtAddr) -> Result<Option<PhysAddr>, Self::Error>;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allocate_release_and_reject_double_free() {
        let mut m = FrameAllocator::<4>::new();
        m.add_region(PhysAddr(0x1001), 0x4fff).unwrap();
        assert_eq!(m.free_frames(), 4);
        let a = m.allocate().unwrap();
        let b = m.allocate().unwrap();
        assert_ne!(a, b);
        m.release(a).unwrap();
        assert_eq!(m.release(a), Err(MemoryError::UnknownAllocation));
        m.release(b).unwrap();
        assert_eq!(m.free_frames(), 4);
    }
    #[test]
    fn rejects_overlaps_and_overflow() {
        let mut m = FrameAllocator::<2>::new();
        m.add_region(PhysAddr(0x1000), 0x2000).unwrap();
        assert_eq!(
            m.add_region(PhysAddr(0x2000), 0x1000),
            Err(MemoryError::Overlap)
        );
        assert_eq!(
            m.add_region(PhysAddr(u64::MAX - 1), 4),
            Err(MemoryError::InvalidRange)
        );
        let a = m.allocate().unwrap();
        assert_eq!(m.add_region(a, FRAME_SIZE), Err(MemoryError::Overlap));
    }
    #[test]
    fn capacity_failure_preserves_allocation() {
        let mut m = FrameAllocator::<1>::new();
        m.add_region(PhysAddr(0x1000), 0x2000).unwrap();
        let a = m.allocate().unwrap();
        assert_eq!(m.allocate(), Err(MemoryError::Capacity));
        m.release(a).unwrap();
        assert_eq!(m.free_frames(), 2);
    }
}

pub mod heap;
pub mod physical;
pub mod virtual_memory;
