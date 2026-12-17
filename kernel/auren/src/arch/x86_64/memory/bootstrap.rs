//! Construct the permanent kernel root while the loader identity mappings
//! are still active. All tables reside in the fixed-address kernel image.
use super::*;
use core::ptr::addr_of_mut;

#[repr(C, align(4096))]
struct Tables {
    root: [usize; 512],
    identity: [usize; 512],
    direct: [usize; 512],
    directories: [[usize; 512]; DIRECT_SIZE >> 30],
    small: [[usize; 512]; LOW_END / LARGE],
}
static mut TABLES: Tables = Tables {
    root: [0; 512],
    identity: [0; 512],
    direct: [0; 512],
    directories: [[0; 512]; DIRECT_SIZE >> 30],
    small: [[0; 512]; LOW_END / LARGE],
};

unsafe extern "C" {
    static kernel_start: u8;
    static kernel_text_end: u8;
    static kernel_data_start: u8;
    static kernel_end: u8;
}

#[unsafe(no_mangle)]
pub(super) extern "C" fn get_kern_directory() -> usize {
    addr_of_mut!(TABLES) as usize
}

pub(super) fn kernel_pde(index: usize) -> usize {
    let first = unsafe { addr_of_mut!(TABLES.directories) as usize };
    read(slot(first, index))
}

/// Called once from ubs_start, before switching to the permanent kernel stack.
#[unsafe(no_mangle)]
extern "C" fn auren_prepare_root() -> usize {
    let t = unsafe { &mut *addr_of_mut!(TABLES) };
    let rw = PRESENT | RW;
    t.root[0] = t.identity.as_ptr() as usize | rw;
    t.root[index(DIRECT, 39)] = t.direct.as_ptr() as usize | rw;
    for (i, dir) in t.directories.iter_mut().enumerate() {
        t.direct[i] = dir.as_ptr() as usize | rw;
        if i < 4 {
            t.identity[i] = t.direct[i]
        }
        for (j, e) in dir.iter_mut().enumerate() {
            *e = (i << 30) | (j << 21) | HUGE | rw;
        }
    }
    let start = core::ptr::addr_of!(kernel_start) as usize;
    let end = core::ptr::addr_of!(kernel_end) as usize;
    let text_end = core::ptr::addr_of!(kernel_text_end) as usize;
    let data = core::ptr::addr_of!(kernel_data_start) as usize;
    for v in (start..end).step_by(PAGE) {
        let i = v / LARGE;
        let mut e = v | PRESENT;
        if v >= text_end {
            e |= NX
        }
        if v >= data {
            e |= RW
        }
        t.small[i][index(v, 12)] = e;
        t.directories[0][i] = t.small[i].as_ptr() as usize | rw;
    }
    t.root.as_ptr() as usize
}

// The early video console runs before PMM initialization. A separate mapping
// is needed only when the aperture lies outside the direct map.
#[repr(C, align(4096))]
struct Aperture {
    pdpt: [usize; 512],
    pd: [[usize; 512]; 2],
}
static mut VIDEO: Aperture = Aperture {
    pdpt: [0; 512],
    pd: [[0; 512]; 2],
};
#[unsafe(no_mangle)]
extern "C" fn auren_early_display(phys: usize, len: usize) -> usize {
    const VIDEO_BASE: usize = 0xfffffe0000000000;
    let Some((start, end)) = page_interval(phys, len, LARGE) else {
        return 0;
    };
    if end <= DIRECT_SIZE {
        return DIRECT + phys;
    }
    if end > FRAME + PAGE || end - start > 2 << 30 {
        return 0;
    }
    let t = unsafe { &mut *addr_of_mut!(VIDEO) };
    for (i, p) in (start..end).step_by(LARGE).enumerate() {
        t.pd[i / 512][i % 512] = p | PRESENT | RW | HUGE | 8 | NX;
    }
    for i in 0..2 {
        t.pdpt[i] = t.pd[i].as_ptr() as usize | PRESENT | RW
    }
    write(
        slot(kernel(), index(VIDEO_BASE, 39)),
        t.pdpt.as_ptr() as usize | PRESENT | RW,
    );
    unsafe { load_pdbr(kernel()) }
    VIDEO_BASE + (phys - start)
}
