//! UBS 1.0 72-byte handoff-root encoder.
//!
//! This encodes framing and identity metadata only. A valid root does not by
//! itself establish CHP conformance: callers must supply a complete, validated
//! mandatory record set and matching profile/architecture contracts.

pub const ROOT_HEADER_SIZE: usize = 72;
pub const ROOT_MAGIC: [u8; 8] = [0x55, 0x42, 0x53, 0x00, 0x0d, 0x0a, 0x1a, 0x0a];
pub const ABI_MAJOR: u16 = 1;
pub const ABI_MINOR: u16 = 0;
pub const CHP_CORE_ID: u32 = 1;
pub const CHP_CORE_MAJOR: u16 = 1;
pub const CHP_CORE_MINOR: u16 = 0;
pub const CHP_BASELINE_PROFILE_ID: u32 = 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RootEncodeError {
    EmptyRecordStream,
    InvalidRecordCount,
    InvalidProfileIdentity,
    InvalidArchitectureIdentity,
    InvalidEntryProfileIdentity,
    SizeOverflow,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HandoffRoot {
    pub profile_id: u32,
    pub profile_major: u16,
    pub profile_minor: u16,
    pub architecture_id: u16,
    pub architecture_revision: u16,
    pub entry_profile_id: u32,
    pub entry_profile_major: u16,
    pub entry_profile_minor: u16,
}

impl HandoffRoot {
    pub fn encode(self, records_size: usize, record_count: u32)
        -> Result<[u8; ROOT_HEADER_SIZE], RootEncodeError>
    {
        if records_size == 0 { return Err(RootEncodeError::EmptyRecordStream); }
        if record_count == 0 { return Err(RootEncodeError::InvalidRecordCount); }
        if self.profile_id == 0 || self.profile_major == 0 {
            return Err(RootEncodeError::InvalidProfileIdentity);
        }
        if self.architecture_id == 0 || self.architecture_revision == 0 {
            return Err(RootEncodeError::InvalidArchitectureIdentity);
        }
        if self.entry_profile_id == 0 || self.entry_profile_major == 0 {
            return Err(RootEncodeError::InvalidEntryProfileIdentity);
        }
        let total_size_usize = ROOT_HEADER_SIZE.checked_add(records_size)
            .ok_or(RootEncodeError::SizeOverflow)?;
        let total_size = u64::try_from(total_size_usize)
            .map_err(|_| RootEncodeError::SizeOverflow)?;
        let records_size = u64::try_from(records_size)
            .map_err(|_| RootEncodeError::SizeOverflow)?;
        let mut out = [0u8; ROOT_HEADER_SIZE];
        out[0..8].copy_from_slice(&ROOT_MAGIC);
        put16(&mut out, 8, ABI_MAJOR);
        put16(&mut out, 10, ABI_MINOR);
        put16(&mut out, 12, ROOT_HEADER_SIZE as u16);
        // root_flags [14,16) are zero for ABI 1.0.
        put64(&mut out, 16, total_size);
        put64(&mut out, 24, ROOT_HEADER_SIZE as u64);
        put64(&mut out, 32, records_size);
        put32(&mut out, 40, record_count);
        put32(&mut out, 44, self.profile_id);
        put16(&mut out, 48, self.profile_major);
        put16(&mut out, 50, self.profile_minor);
        put16(&mut out, 52, self.architecture_id);
        put16(&mut out, 54, self.architecture_revision);
        put32(&mut out, 56, self.entry_profile_id);
        put16(&mut out, 60, CHP_CORE_MAJOR);
        put16(&mut out, 62, CHP_CORE_MINOR);
        put32(&mut out, 64, CHP_CORE_ID);
        put16(&mut out, 68, self.entry_profile_major);
        put16(&mut out, 70, self.entry_profile_minor);
        Ok(out)
    }
}

fn put16(out: &mut [u8], offset: usize, value: u16) {
    out[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}
fn put32(out: &mut [u8], offset: usize, value: u32) {
    out[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}
fn put64(out: &mut [u8], offset: usize, value: u64) {
    out[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> HandoffRoot {
        HandoffRoot {
            profile_id: CHP_BASELINE_PROFILE_ID, profile_major: 1, profile_minor: 0,
            architecture_id: 1, architecture_revision: 1,
            entry_profile_id: 0x0001_0001, entry_profile_major: 1, entry_profile_minor: 0,
        }
    }

    #[test]
    fn encodes_exact_root_header_and_checked_extent() {
        let bytes = root().encode(136, 1).unwrap();
        assert_eq!(&bytes[0..8], &ROOT_MAGIC);
        assert_eq!(&bytes[8..10], &1u16.to_le_bytes());
        assert_eq!(&bytes[12..14], &72u16.to_le_bytes());
        assert_eq!(&bytes[14..16], &[0; 2]);
        assert_eq!(&bytes[16..24], &208u64.to_le_bytes());
        assert_eq!(&bytes[24..32], &72u64.to_le_bytes());
        assert_eq!(&bytes[32..40], &136u64.to_le_bytes());
        assert_eq!(&bytes[40..44], &1u32.to_le_bytes());
        assert_eq!(&bytes[64..68], &1u32.to_le_bytes());
    }

    #[test]
    fn rejects_missing_or_zero_profile_and_architecture_identity() {
        assert_eq!(root().encode(0, 1), Err(RootEncodeError::EmptyRecordStream));
        assert_eq!(root().encode(24, 0), Err(RootEncodeError::InvalidRecordCount));
        let mut bad = root(); bad.profile_id = 0;
        assert_eq!(bad.encode(24, 1), Err(RootEncodeError::InvalidProfileIdentity));
        let mut bad = root(); bad.architecture_revision = 0;
        assert_eq!(bad.encode(24, 1), Err(RootEncodeError::InvalidArchitectureIdentity));
    }
}
