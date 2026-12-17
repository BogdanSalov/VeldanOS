//! Permission policy shared by address-space cloning and protection changes.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum WriteMode {
    ReadOnly,
    Writable,
    CopyOnWrite,
}

pub fn write_mode(writable: bool, shared_mapping: bool, multiple_owners: bool) -> WriteMode {
    if !writable {
        WriteMode::ReadOnly
    } else if !shared_mapping && multiple_owners {
        WriteMode::CopyOnWrite
    } else {
        WriteMode::Writable
    }
}

/// Return the enclosing page interval, rejecting empty and overflowing ranges.
pub fn page_interval(base: usize, length: usize, page: usize) -> Option<(usize, usize)> {
    if length == 0 || !page.is_power_of_two() {
        return None;
    }
    Some((
        base & !(page - 1),
        base.checked_add(length)?.checked_next_multiple_of(page)?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn private_pages_copy_only_on_shared_writes() {
        assert_eq!(write_mode(false, true, true), WriteMode::ReadOnly);
        assert_eq!(write_mode(true, true, true), WriteMode::Writable);
        assert_eq!(write_mode(true, false, true), WriteMode::CopyOnWrite);
        assert_eq!(write_mode(true, false, false), WriteMode::Writable);
    }
    #[test]
    fn device_ranges_include_offset_and_reject_wraparound() {
        assert_eq!(page_interval(4095, 2, 4096), Some((0, 8192)));
        assert_eq!(page_interval(4096, 4096, 4096), Some((4096, 8192)));
        assert_eq!(page_interval(1, 0, 4096), None);
        assert_eq!(page_interval(usize::MAX, 1, 4096), None);
        assert_eq!(page_interval(usize::MAX - 1, 1, 4096), None);
    }
}
