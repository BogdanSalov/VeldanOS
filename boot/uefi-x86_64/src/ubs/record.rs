//! Common UBS 1.0 record framing primitives.
//!
//! This module deliberately encodes only the common 24-byte record header.
//! Type-specific payloads must be validated by their own schema encoders; this
//! layer never guesses a payload layout or treats unknown records as known.

pub const RECORD_HEADER_SIZE: usize = 24;
pub const RECORD_ALIGNMENT: usize = 8;
pub const RECORD_SCHEMA_MAJOR: u16 = 1;
pub const RECORD_SCHEMA_MINOR: u16 = 0;
pub const RECORD_FLAG_CRITICAL: u16 = 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecordHeaderError {
    ZeroType,
    ZeroInstanceId,
    InvalidRecordSize,
    UnsupportedSchema,
    ReservedFlags,
}

/// Semantic inputs for the common record header. record_size includes this
/// header and payload but excludes stream-alignment padding.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RecordHeader {
    pub type_id: u32,
    pub schema_major: u16,
    pub schema_minor: u16,
    pub flags: u16,
    pub record_size: u32,
    pub instance_id: u32,
}

impl RecordHeader {
    pub fn encode(self) -> Result<[u8; RECORD_HEADER_SIZE], RecordHeaderError> {
        if self.type_id == 0 { return Err(RecordHeaderError::ZeroType); }
        if self.instance_id == 0 { return Err(RecordHeaderError::ZeroInstanceId); }
        if self.record_size < RECORD_HEADER_SIZE as u32 {
            return Err(RecordHeaderError::InvalidRecordSize);
        }
        if self.schema_major != RECORD_SCHEMA_MAJOR || self.schema_minor > RECORD_SCHEMA_MINOR {
            return Err(RecordHeaderError::UnsupportedSchema);
        }
        if self.flags & !RECORD_FLAG_CRITICAL != 0 {
            return Err(RecordHeaderError::ReservedFlags);
        }
        let mut bytes = [0u8; RECORD_HEADER_SIZE];
        bytes[0..4].copy_from_slice(&self.type_id.to_le_bytes());
        bytes[4..6].copy_from_slice(&self.schema_major.to_le_bytes());
        bytes[6..8].copy_from_slice(&self.schema_minor.to_le_bytes());
        bytes[8..10].copy_from_slice(&(RECORD_HEADER_SIZE as u16).to_le_bytes());
        bytes[10..12].copy_from_slice(&self.flags.to_le_bytes());
        bytes[12..16].copy_from_slice(&self.record_size.to_le_bytes());
        bytes[16..20].copy_from_slice(&self.instance_id.to_le_bytes());
        // bytes [20,24) are reserved and remain zero.
        Ok(bytes)
    }
}

/// Returns the next 8-byte-aligned record start using checked arithmetic.
pub fn aligned_record_extent(start: usize, record_size: usize) -> Option<(usize, usize)> {
    if record_size < RECORD_HEADER_SIZE { return None; }
    let end = start.checked_add(record_size)?;
    let aligned = end.checked_add(RECORD_ALIGNMENT - 1)? & !(RECORD_ALIGNMENT - 1);
    Some((end, aligned))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header() -> RecordHeader {
        RecordHeader {
            type_id: 5, schema_major: 1, schema_minor: 0,
            flags: RECORD_FLAG_CRITICAL, record_size: 136, instance_id: 7,
        }
    }

    #[test]
    fn encodes_common_header_in_little_endian_and_zeroes_reserved() {
        let bytes = header().encode().unwrap();
        assert_eq!(&bytes[0..4], &5u32.to_le_bytes());
        assert_eq!(&bytes[4..6], &1u16.to_le_bytes());
        assert_eq!(&bytes[8..10], &24u16.to_le_bytes());
        assert_eq!(&bytes[10..12], &1u16.to_le_bytes());
        assert_eq!(&bytes[12..16], &136u32.to_le_bytes());
        assert_eq!(&bytes[16..20], &7u32.to_le_bytes());
        assert_eq!(&bytes[20..24], &[0; 4]);
    }

    #[test]
    fn rejects_zero_identity_invalid_size_and_reserved_flags() {
        let mut value = header(); value.type_id = 0;
        assert_eq!(value.encode(), Err(RecordHeaderError::ZeroType));
        let mut value = header(); value.instance_id = 0;
        assert_eq!(value.encode(), Err(RecordHeaderError::ZeroInstanceId));
        let mut value = header(); value.record_size = 23;
        assert_eq!(value.encode(), Err(RecordHeaderError::InvalidRecordSize));
        let mut value = header(); value.flags = 2;
        assert_eq!(value.encode(), Err(RecordHeaderError::ReservedFlags));
    }

    #[test]
    fn aligns_record_end_without_trailing_padding_in_record_size() {
        assert_eq!(aligned_record_extent(24, 136), Some((160, 160)));
        assert_eq!(aligned_record_extent(24, 137), Some((161, 168)));
        assert_eq!(aligned_record_extent(usize::MAX - 8, 24), None);
    }
}
