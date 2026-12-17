//! x86_64 operations required by the shared boot-time memory managers.
use core::arch::asm;

pub(crate) const PAGE: usize = 4096;
pub(crate) const DIRECT: usize = 0xffff800000000000;
pub(crate) const DIRECT_SIZE: usize = 1 << 36;
pub(crate) const LOW_END: usize = 48 << 20;

pub(crate) fn reserved_low_end() -> usize {
    LOW_END
}
pub(crate) fn physical_to_virtual(address: usize) -> usize {
    DIRECT + address
}
pub(crate) fn virtual_to_physical(address: usize) -> usize {
    address - DIRECT
}

pub(crate) fn disable_interrupts() -> usize {
    let flags;
    unsafe { asm!("pushfq", "pop {}", "cli", out(reg) flags) }
    flags
}
pub(crate) fn restore_interrupts(flags: usize) {
    if flags & 512 != 0 {
        unsafe { asm!("sti") }
    }
}
pub(crate) fn poll_wait() {
    unsafe extern "C" {
        fn tlb_poll();
    }
    unsafe { tlb_poll() }
}
