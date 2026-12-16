//! Exact x86_64 EPD architecture-state wire block (128 bytes).
//!
//! The fields are byte arrays rather than native integers so the type has
//! byte alignment and does not imply host-endian interpretation. Producers
//! and consumers must encode/decode multi-byte fields explicitly as LE.

use core::mem::{offset_of, size_of};

pub const ARCHITECTURE_ID_X86_64: u16 = 1;
pub const ARCHITECTURE_BINDING_REVISION: u16 = 1;
pub const ENTRY_PROFILE_X86_64_LONG_MODE_CPL0_BARE_METAL: u32 = 0x0001_0001;
pub const ENTRY_PROFILE_X86_64_LONG_MODE_CPL0_GUEST: u32 = 0x0001_0002;
pub const ARCHITECTURE_STATE_KIND_X86_64: u16 = 1;
pub const ARCHITECTURE_STATE_SIZE: u16 = 128;
pub const EPD_ARCHITECTURE_STATE_RECORD_OFFSET: usize = 160;
pub const EPD_MINIMUM_RECORD_SIZE: usize = 288;

pub const PAGING_MODE_FOUR_LEVEL: u16 = 1;
pub const PAGING_MODE_FIVE_LEVEL: u16 = 2;
pub const STATE_UNSUPPORTED_OR_DISABLED: u16 = 1;
pub const STATE_ENABLED: u16 = 2;
pub const MTRR_STATE_NOT_APPLICABLE: u16 = 3;
pub const NMI_ROUTING_ARCHITECTURAL_LOCAL: u16 = 1;
pub const NMI_ROUTING_PLATFORM_DEFINED: u16 = 2;

/// Wire representation of EPD record bytes [160, 288).
///
/// Every member is an opaque little-endian byte sequence. Do not transmute
/// this structure to or from a native register snapshot.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct X86_64ArchitectureStateWire {
    pub cr0_le: [u8; 8],
    pub cr3_le: [u8; 8],
    pub cr4_le: [u8; 8],
    pub efer_le: [u8; 8],
    pub rflags_le: [u8; 8],
    pub gdtr_base_le: [u8; 8],
    pub idtr_base_le: [u8; 8],
    pub gdtr_limit_le: [u8; 2],
    pub idtr_limit_le: [u8; 2],
    pub cs_selector_le: [u8; 2],
    pub ss_selector_le: [u8; 2],
    pub ds_selector_le: [u8; 2],
    pub es_selector_le: [u8; 2],
    pub fs_selector_le: [u8; 2],
    pub gs_selector_le: [u8; 2],
    pub tr_selector_le: [u8; 2],
    pub paging_mode_le: [u8; 2],
    pub physical_address_bits: u8,
    pub linear_address_bits: u8,
    pub nx_state_le: [u8; 2],
    pub smep_state_le: [u8; 2],
    pub smap_state_le: [u8; 2],
    pub pcid_state_le: [u8; 2],
    pub mtrr_state_le: [u8; 2],
    pub nmi_routing_state_le: [u8; 2],
    pub pat_msr_le: [u8; 8],
    pub reserved: [u8; 30],
}

const _: [(); 128] = [(); size_of::<X86_64ArchitectureStateWire>()];
const _: [(); 1] = [(); core::mem::align_of::<X86_64ArchitectureStateWire>()];
macro_rules! assert_wire_offset {
    ($field:ident, $offset:expr) => {
        const _: [(); $offset] = [(); offset_of!(X86_64ArchitectureStateWire, $field)];
    };
}
assert_wire_offset!(cr0_le, 0);
assert_wire_offset!(cr3_le, 8);
assert_wire_offset!(cr4_le, 16);
assert_wire_offset!(efer_le, 24);
assert_wire_offset!(rflags_le, 32);
assert_wire_offset!(gdtr_base_le, 40);
assert_wire_offset!(idtr_base_le, 48);
assert_wire_offset!(gdtr_limit_le, 56);
assert_wire_offset!(idtr_limit_le, 58);
assert_wire_offset!(cs_selector_le, 60);
assert_wire_offset!(ss_selector_le, 62);
assert_wire_offset!(ds_selector_le, 64);
assert_wire_offset!(es_selector_le, 66);
assert_wire_offset!(fs_selector_le, 68);
assert_wire_offset!(gs_selector_le, 70);
assert_wire_offset!(tr_selector_le, 72);
assert_wire_offset!(paging_mode_le, 74);
assert_wire_offset!(physical_address_bits, 76);
assert_wire_offset!(linear_address_bits, 77);
assert_wire_offset!(nx_state_le, 78);
assert_wire_offset!(smep_state_le, 80);
assert_wire_offset!(smap_state_le, 82);
assert_wire_offset!(pcid_state_le, 84);
assert_wire_offset!(mtrr_state_le, 86);
assert_wire_offset!(nmi_routing_state_le, 88);
assert_wire_offset!(pat_msr_le, 90);
assert_wire_offset!(reserved, 98);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x86_64_architecture_state_wire_is_exactly_128_bytes() {
        assert_eq!(size_of::<X86_64ArchitectureStateWire>(), 128);
        assert_eq!(offset_of!(X86_64ArchitectureStateWire, pat_msr_le), 90);
        assert_eq!(offset_of!(X86_64ArchitectureStateWire, reserved), 98);
    }

    #[test]
    fn profile_identifiers_match_the_abi_supplement() {
        assert_eq!(ENTRY_PROFILE_X86_64_LONG_MODE_CPL0_BARE_METAL, 0x0001_0001);
        assert_eq!(ENTRY_PROFILE_X86_64_LONG_MODE_CPL0_GUEST, 0x0001_0002);
    }
}
