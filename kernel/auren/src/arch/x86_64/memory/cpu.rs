//! x86_64 paging controls and the per-CPU scheduler boundary.
use super::{NX, kernel, physical};
use core::{
    arch::{asm, x86_64::__cpuid_count},
    sync::atomic::{AtomicBool, Ordering},
};

static PAT_WC: AtomicBool = AtomicBool::new(false);

unsafe extern "C" {
    fn myos_set_current_root(root: usize);
}

fn update_msr(index: u32, clear: u32, set: u32) {
    let lo: u32;
    let hi: u32;
    // Callers establish support through CPUID before accessing these MSRs.
    unsafe {
        asm!("rdmsr",in("ecx")index,out("eax")lo,out("edx")hi);
        asm!("wrmsr",in("ecx")index,in("eax")(lo&!clear)|set,in("edx")hi);
    }
}

#[unsafe(no_mangle)]
extern "C" fn vmm_init() {
    unsafe { myos_set_current_root(kernel()) }
    if __cpuid_count(1, 0).edx & (1 << 16) != 0 {
        // PAT slot 1 = write combining, selected with PWT.
        update_msr(0x277, 0xff00, 0x100);
        unsafe { load_pdbr(get_pdbr()) }
        PAT_WC.store(true, Ordering::Release);
    }
    // The UBS x86_64 profile already uses NX for non-executable kernel pages.
    assert!(
        __cpuid_count(0x80000000, 0).eax >= 0x80000001
            && __cpuid_count(0x80000001, 0).edx & (1 << 20) != 0
    );
    update_msr(0xc0000080, 0, 1 << 11);
    if __cpuid_count(0, 0).eax >= 7 && __cpuid_count(7, 0).ebx & (1 << 7) != 0 {
        let cr4: usize;
        unsafe {
            asm!("mov {}, cr4",out(reg)cr4);
            asm!("mov cr4, {}",in(reg)cr4|(1<<20)); // SMEP
        }
    }
    unsafe { asm!("mov cr0, {}",in(reg)get_cr0()|(1<<16)) } // supervisor write protect
}

#[unsafe(no_mangle)]
pub(super) extern "C" fn vmm_cache_flags(wc: i32) -> usize {
    if wc != 0 && PAT_WC.load(Ordering::Acquire) {
        8
    } else {
        0x18
    }
}
#[unsafe(no_mangle)]
pub(super) extern "C" fn vmm_nx_flag() -> usize {
    NX
}
#[unsafe(no_mangle)]
extern "C" fn vmm_smap_active() -> i32 {
    // Legacy syscall handlers still access user buffers directly.
    0
}

#[unsafe(no_mangle)]
extern "C" fn change_page_directory(root: usize) {
    unsafe {
        myos_set_current_root(root);
        load_pdbr(physical(root));
    }
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn load_pdbr(addr: usize) {
    unsafe { asm!("mov cr3, {}",in(reg)addr) }
}
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn flush_tlb(addr: usize) {
    unsafe { asm!("invlpg [{}]",in(reg)addr) }
}
#[unsafe(no_mangle)]
extern "C" fn get_pdbr() -> usize {
    let v;
    unsafe { asm!("mov {}, cr3",out(reg)v) }
    v
}
#[unsafe(no_mangle)]
extern "C" fn get_cr0() -> usize {
    let v;
    unsafe { asm!("mov {}, cr0",out(reg)v) }
    v
}
#[unsafe(no_mangle)]
extern "C" fn get_cr2() -> usize {
    let v;
    unsafe { asm!("mov {}, cr2",out(reg)v) }
    v
}
