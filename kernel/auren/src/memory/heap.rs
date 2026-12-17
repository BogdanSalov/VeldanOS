//! First-fit arenas. Only headers are accessed by the allocator while clients
//! hold live pointers into payloads. Block lengths include their header.
#[repr(C, align(16))]
#[derive(Clone, Copy)]
struct Header {
    span: usize,
    tag: usize,
}
const FREE: usize = 0x46524545;
const LIVE: usize = 0x4c495645;
const HEADER: usize = size_of::<Header>();

pub struct Arena {
    base: usize,
    size: usize,
    used: usize,
}
impl Arena {
    pub const EMPTY: Self = Self {
        base: 0,
        size: 0,
        used: 0,
    };
    /// # Safety
    /// Supply exclusive writable storage until the arena is retired, aligned
    /// to 16 bytes. Clients may only access their allocated payloads.
    pub unsafe fn new(base: usize, size: usize) -> Self {
        assert!(
            base != 0
                && base.is_multiple_of(16)
                && size >= HEADER * 2
                && size.is_multiple_of(16)
                && base.checked_add(size).is_some()
        );
        let arena = Self {
            base,
            size,
            used: 0,
        };
        arena.write(0, size, FREE);
        arena
    }
    pub fn base(&self) -> usize {
        self.base
    }
    pub fn size(&self) -> usize {
        self.size
    }
    pub fn used(&self) -> usize {
        self.used
    }
    pub fn required(bytes: usize) -> Option<usize> {
        if bytes == 0 {
            return None;
        }
        Some(bytes.checked_add(HEADER + 15)? & !15)
    }
    fn write(&self, off: usize, span: usize, tag: usize) {
        // SAFETY: created only at an arena boundary or within a free span.
        unsafe { ((self.base + off) as *mut Header).write(Header { span, tag }) }
    }
    fn header(&self, off: usize) -> Option<Header> {
        if self.size.checked_sub(off)? < HEADER {
            return None;
        }
        // SAFETY: each offset is reached by walking validated span lengths.
        let h = unsafe { ((self.base + off) as *const Header).read() };
        (matches!(h.tag, FREE | LIVE)
            && h.span >= 2 * HEADER
            && h.span.is_multiple_of(16)
            && h.span <= self.size - off)
            .then_some(h)
    }
    pub fn allocate(&mut self, bytes: usize) -> Option<usize> {
        let need = Self::required(bytes)?;
        let mut off = 0;
        while off < self.size {
            let h = self.header(off)?;
            if h.tag == FREE && h.span >= need {
                let span = if h.span - need >= 2 * HEADER {
                    self.write(off + need, h.span - need, FREE);
                    need
                } else {
                    h.span
                };
                self.write(off, span, LIVE);
                self.used += span;
                return Some(self.base + off + HEADER);
            }
            off += h.span;
        }
        None
    }
    /// Walk from the base to reject interior pointers and duplicate releases.
    pub fn release(&mut self, addr: usize) -> bool {
        if addr < self.base + HEADER || addr >= self.base + self.size {
            return false;
        }
        let target = addr - self.base - HEADER;
        let mut off = 0;
        let mut previous = None;
        while off <= target {
            let Some(h) = self.header(off) else {
                return false;
            };
            if off == target {
                if h.tag != LIVE {
                    return false;
                }
                let mut end = off + h.span;
                if let Some(next) = self.header(end)
                    && next.tag == FREE
                {
                    end += next.span
                }
                let start = previous.unwrap_or(off);
                self.write(start, end - start, FREE);
                self.used -= h.span;
                return true;
            }
            previous = (h.tag == FREE).then_some(off);
            off += h.span;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[repr(align(16))]
    struct Buffer([u8; 1024]);

    #[test]
    fn splits_and_merges_in_both_directions() {
        let mut buf = Buffer([0; 1024]);
        let mut a = unsafe { Arena::new(buf.0.as_mut_ptr() as usize, 1024) };
        let left = a.allocate(1).unwrap();
        let middle = a.allocate(17).unwrap();
        let right = a.allocate(63).unwrap();
        assert_eq!((left | middle | right) & 15, 0);
        assert!(a.release(left));
        assert!(a.release(right));
        assert!(a.release(middle));
        assert_eq!(a.used(), 0);
        assert_eq!(a.allocate(1024 - HEADER), Some(left));
        assert_eq!(a.allocate(1), None);
    }
    #[test]
    fn rejects_invalid_requests_and_interior_pointers() {
        let mut buf = Buffer([0; 1024]);
        let mut a = unsafe { Arena::new(buf.0.as_mut_ptr() as usize, 1024) };
        for len in [0, usize::MAX, 1024] {
            assert_eq!(a.allocate(len), None)
        }
        let ptr = a.allocate(128).unwrap();
        let before = a.used();
        for bad in [0, ptr - 1, ptr + 16, usize::MAX] {
            assert!(!a.release(bad))
        }
        assert_eq!(a.used(), before);
        assert!(a.release(ptr));
        assert!(!a.release(ptr));
    }
}
