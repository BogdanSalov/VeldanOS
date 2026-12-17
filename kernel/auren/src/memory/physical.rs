//! Frame ownership for an already validated RAM inventory.
//! Separate free and live bits prevent a bogus free from granting reserved RAM.

pub struct Frames<const WORDS: usize, const FRAME_SIZE: u64 = 4096> {
    free: [u64; WORDS],
    live: [u64; WORDS],
    pub limit: usize,
    pub available: usize,
    pub initial: usize,
    first: usize,
    refs: &'static mut [u8],
}

impl<const W: usize, const FRAME_SIZE: u64> Default for Frames<W, FRAME_SIZE> {
    fn default() -> Self {
        Self::new()
    }
}
impl<const W: usize, const FRAME_SIZE: u64> Frames<W, FRAME_SIZE> {
    pub const fn new() -> Self {
        Self {
            free: [0; W],
            live: [0; W],
            limit: 0,
            available: 0,
            initial: 0,
            first: 0,
            refs: &mut [],
        }
    }

    /// Only used during bootstrap, before the first allocation.
    pub fn grant(&mut self, start: usize, end: usize) {
        let end = end.min(W * 64);
        if start >= end {
            return;
        }
        self.limit = self.limit.max(end);
        for i in start.max(1)..end {
            let bit = 1 << (i % 64);
            if (self.free[i / 64] | self.live[i / 64]) & bit == 0 {
                self.free[i / 64] |= bit;
                self.available += 1;
            }
        }
    }

    pub fn reserve(&mut self, start: usize, end: usize) {
        for i in start..end.min(self.limit) {
            let bit = 1 << (i % 64);
            if self.free[i / 64] & bit != 0 {
                self.free[i / 64] &= !bit;
                self.available -= 1
            }
        }
    }

    /// Pin the metadata pages so even a mistaken free cannot recycle them.
    pub fn attach_counts(&mut self, start: usize, counts: &'static mut [u8]) {
        assert!(counts.len() >= self.limit);
        for i in start..start + counts.len().div_ceil(FRAME_SIZE as usize) {
            self.live[i / 64] &= !(1 << (i % 64));
        }
        counts.fill(0);
        self.refs = counts;
    }

    pub fn allocate(&mut self, n: usize, ceiling: u64) -> Option<usize> {
        let end = self
            .limit
            .min((ceiling.saturating_add(1) / FRAME_SIZE) as usize);
        if n == 0 || n > self.available || n > end {
            return None;
        }
        let mut i = self.first;
        while i + n <= end {
            let word = self.free[i / 64] & (u64::MAX << (i % 64));
            if word == 0 {
                i = (i / 64 + 1) * 64;
                continue;
            }
            i = i / 64 * 64 + word.trailing_zeros() as usize;
            if i + n > end {
                break;
            }
            if let Some(busy) = (i + 1..i + n).find(|j| self.free[j / 64] & (1 << (j % 64)) == 0) {
                i = busy + 1;
                continue;
            }
            for j in i..i + n {
                let bit = 1 << (j % 64);
                self.free[j / 64] &= !bit;
                self.live[j / 64] |= bit;
            }
            if n == 1 || i == self.first {
                self.first = i + n
            }
            self.available -= n;
            return Some(i);
        }
        None
    }
    fn allocated(&self, i: usize) -> bool {
        i < self.limit && self.live[i / 64] & (1 << (i % 64)) != 0
    }
    pub fn retain(&mut self, i: usize) -> bool {
        if !self.allocated(i) {
            return false;
        }
        let Some(count) = self.refs.get_mut(i) else {
            return false;
        };
        let Some(new) = count.checked_add(1) else {
            return false;
        };
        *count = new;
        true
    }
    pub fn shared(&self, i: usize) -> bool {
        self.refs.get(i).is_some_and(|c| *c != 0)
    }
    pub fn release(&mut self, i: usize) {
        if !self.allocated(i) {
            return;
        }
        if self.shared(i) {
            self.refs[i] -= 1;
            return;
        }
        let bit = 1 << (i % 64);
        self.live[i / 64] &= !bit;
        self.free[i / 64] |= bit;
        self.first = self.first.min(i);
        self.available += 1;
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::boxed::Box;
    const FRAME_SIZE: u64 = 4096;

    #[test]
    fn supports_another_frame_granularity() {
        let mut frames = Frames::<1, 16384>::new();
        frames.grant(1, 5);
        assert_eq!(frames.allocate(2, 3 * 16384 - 1), Some(1));
        frames.release(1);
        assert_eq!(frames.allocate(1, 2 * 16384 - 1), Some(1));
    }

    #[test]
    fn dma_ceiling_is_inclusive_and_cannot_cross_a_hole() {
        let mut frames = Frames::<3>::new();
        frames.grant(61, 70);
        frames.reserve(62, 63);
        assert_eq!(frames.allocate(0, u64::MAX), None);
        assert_eq!(frames.allocate(3, 66 * FRAME_SIZE - 2), None);
        assert_eq!(frames.allocate(3, 66 * FRAME_SIZE - 1), Some(63));
        assert_eq!(frames.allocate(1, u64::MAX), Some(61));
        assert_eq!(frames.allocate(4, u64::MAX), Some(66));
        assert_eq!(frames.available, 0);
    }

    #[test]
    fn reserved_holes_and_metadata_never_become_allocatable() {
        let mut frames = Frames::<2>::new();
        frames.grant(0, 16);
        frames.reserve(0, 8);
        frames.grant(20, 22);
        let meta = frames.allocate(1, u64::MAX).unwrap();
        frames.attach_counts(meta, Box::leak(Box::new([0; 22])));
        for i in [0, 7, meta, 16, 19, 22, usize::MAX] {
            frames.release(i);
            assert!(!frames.retain(i));
        }
        assert_eq!(frames.available, 9);
        assert_eq!(frames.allocate(7, u64::MAX), Some(9));
        assert_eq!(frames.allocate(2, u64::MAX), Some(20));
        assert_eq!(frames.allocate(1, u64::MAX), None);
    }

    #[test]
    fn cow_refcount_saturates_and_last_owner_recycles_once() {
        let mut frames = Frames::<1>::new();
        frames.grant(1, 3);
        let metadata = frames.allocate(1, u64::MAX).unwrap();
        frames.attach_counts(metadata, Box::leak(Box::new([0; 3])));
        let i = frames.allocate(1, u64::MAX).unwrap();
        for _ in 0..255 {
            assert!(frames.retain(i))
        }
        assert!(!frames.retain(i));
        for _ in 0..255 {
            assert!(frames.shared(i));
            frames.release(i);
            assert_eq!(frames.available, 0);
        }
        assert!(!frames.shared(i));
        frames.release(i);
        frames.release(i);
        assert_eq!(frames.available, 1);
        assert_eq!(frames.allocate(1, u64::MAX), Some(i));
    }
}
