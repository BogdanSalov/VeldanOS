//! Four-level x86_64 paging. Adapted from MyOS mm/vmm.c and paging.c,
//! Copyright 2016 Davide Pianca, Apache-2.0 (see myos/LICENSE).
//! The process subsystem keeps roots alive and serializes process teardown.
//! Leaf removal precedes shootdown, which precedes frame reuse.
use crate::arch::x86_64::platform::{DIRECT, DIRECT_SIZE, LOW_END, PAGE};
use crate::runtime::{IrqLock, pmm};
use auren::memory::virtual_memory::{WriteMode, page_interval, write_mode};
use core::sync::atomic::{AtomicUsize, Ordering::SeqCst};

mod bootstrap;
mod cpu;
use cpu::{flush_tlb, load_pdbr, vmm_cache_flags, vmm_nx_flag};
mod process;
mod ranges;

const PRESENT: usize = 1;
const RW: usize = 2;
const USER: usize = 4;
const HUGE: usize = 0x80;
const COW: usize = 0x200;
const DEVICE: usize = 0x400;
const SHARED: usize = 0x800;
const NX: usize = 1 << 63;
const FRAME: usize = 0x000f_ffff_ffff_f000;
const USER_END: usize = 1 << 47;
const LARGE: usize = 1 << 21;

unsafe extern "C" {
    fn get_page_directory() -> usize;
    fn tlb_flush_kernel(addr: usize);
    fn tlb_flush_user(root: usize, start: usize, end: usize);
}

fn kernel() -> usize {
    bootstrap::get_kern_directory()
}
fn current() -> usize {
    unsafe { get_page_directory() }
}
fn user(root: usize, v: usize) -> bool {
    root != 0 && root != kernel() && (LOW_END..USER_END).contains(&v)
}
fn local_flush(root: usize, v: usize) {
    if root == current() {
        unsafe { flush_tlb(v) }
    }
}
fn physical(ptr: usize) -> usize {
    if ptr >= DIRECT { ptr - DIRECT } else { ptr }
}
fn index(v: usize, shift: usize) -> usize {
    (v >> shift) & 511
}
fn slot(table: usize, i: usize) -> usize {
    table + i * 8
}
fn read(addr: usize) -> usize {
    // The caller owns a live, aligned page table until the walk finishes.
    unsafe { AtomicUsize::from_ptr(addr as *mut usize).load(SeqCst) }
}
fn write(addr: usize, value: usize) {
    unsafe { AtomicUsize::from_ptr(addr as *mut usize).store(value, SeqCst) }
}
fn replace(addr: usize, old: usize, new: usize) -> Result<usize, usize> {
    unsafe { AtomicUsize::from_ptr(addr as *mut usize).compare_exchange(old, new, SeqCst, SeqCst) }
}

fn zeroed() -> Option<usize> {
    let phys = pmm::alloc(1, u64::MAX)?;
    unsafe { core::ptr::write_bytes((DIRECT + phys) as *mut u8, 0, PAGE) };
    Some(phys)
}
#[unsafe(no_mangle)]
extern "C" fn page_table_malloc() -> usize {
    zeroed().map_or(0, |p| DIRECT + p)
}
#[unsafe(no_mangle)]
extern "C" fn page_table_free(table: usize) {
    if table != 0 {
        pmm::free(physical(table))
    }
}

fn child(e: usize) -> Option<usize> {
    let p = e & FRAME;
    (e & (PRESENT | HUGE) == PRESENT && p < DIRECT_SIZE).then_some(DIRECT + p)
}

/// If two faults install the same intermediate level, return the losing page.
fn descend(addr: usize, create: bool, user_page: bool) -> Option<usize> {
    let mut e = read(addr);
    if e == 0 && create {
        let phys = zeroed()?;
        let new = phys | PRESENT | RW | if user_page { USER } else { 0 };
        match replace(addr, 0, new) {
            Ok(_) => return Some(DIRECT + phys),
            Err(winner) => {
                pmm::free(phys);
                e = winner
            }
        }
    }
    let table = child(e)?;
    if user_page && e & USER == 0 {
        unsafe {
            AtomicUsize::from_ptr(addr as *mut usize).fetch_or(USER, SeqCst);
        }
    }
    Some(table)
}
fn leaf(root: usize, v: usize, create: bool) -> Option<usize> {
    if root == 0 || (USER_END..DIRECT).contains(&v) {
        return None;
    }
    let mut table = root;
    for shift in [39, 30, 21] {
        table = descend(slot(table, index(v, shift)), create, create && v < USER_END)?;
    }
    Some(slot(table, index(v, 12)))
}
#[unsafe(no_mangle)]
extern "C" fn vmm_pte(root: usize, v: usize) -> usize {
    leaf(root, v, false).unwrap_or(0)
}

#[unsafe(no_mangle)]
extern "C" fn get_phys_addr(root: usize, v: usize) -> usize {
    if root == 0 || (USER_END..DIRECT).contains(&v) {
        return 0;
    }
    let mut table = root;
    for shift in [39, 30, 21, 12] {
        let e = read(slot(table, index(v, shift)));
        if e & PRESENT == 0 {
            return 0;
        }
        if shift == 12 {
            return e & FRAME;
        }
        if e & HUGE != 0 && shift != 39 {
            let offset = (1 << shift) - 1;
            return (e & FRAME & !offset) | (v & offset & FRAME);
        }
        let Some(next) = child(e) else { return 0 };
        table = next;
    }
    0
}

fn editable(root: usize, v: usize) -> bool {
    user(root, v) || (root == kernel() && v >= DIRECT + DIRECT_SIZE)
}
#[unsafe(no_mangle)]
extern "C" fn vmm_map_phys(root: usize, v: usize, p: usize, flags: usize) -> i32 {
    if !editable(root, v)
        || !v.is_multiple_of(PAGE)
        || p & !FRAME != 0
        || flags & FRAME != 0
        || (v >= DIRECT && flags & USER != 0)
    {
        return 0;
    }
    let Some(addr) = leaf(root, v, true) else {
        return 0;
    };
    if replace(addr, 0, p | flags | PRESENT).is_err() {
        return 0;
    }
    local_flush(root, v);
    1
}
#[unsafe(no_mangle)]
extern "C" fn vmm_map(root: usize, v: usize, flags: usize) -> i32 {
    let Some(p) = zeroed() else { return 0 };
    if vmm_map_phys(root, v, p, flags) == 0 {
        pmm::free(p);
        return 0;
    }
    1
}
fn unmap(root: usize, v: usize, release: bool) {
    if !editable(root, v) {
        return;
    }
    let Some(addr) = leaf(root, v, false) else {
        return;
    };
    let old = unsafe { AtomicUsize::from_ptr(addr as *mut usize).swap(0, SeqCst) };
    if old & PRESENT == 0 {
        return;
    }
    if v >= DIRECT {
        unsafe { tlb_flush_kernel(v) }
    } else {
        local_flush(root, v);
        unsafe { tlb_flush_user(root, v, v + PAGE) }
    }
    if release && old & DEVICE == 0 {
        pmm::free(old & FRAME)
    }
}
#[unsafe(no_mangle)]
extern "C" fn vmm_unmap(root: usize, v: usize) {
    unmap(root, v, true)
}
#[unsafe(no_mangle)]
extern "C" fn vmm_unmap_phys(root: usize, v: usize) {
    unmap(root, v, false)
}

static MMIO: IrqLock<usize> = IrqLock::new(0xffff900000000000);
#[unsafe(no_mangle)]
extern "C" fn vmm_map_mmio(phys: usize, size: usize, wc: i32) -> usize {
    let Some((start, end)) = page_interval(phys, size, PAGE) else {
        return 0;
    };
    if end > FRAME + PAGE {
        return 0;
    }
    let flags = RW | DEVICE | vmm_cache_flags(wc) | vmm_nx_flag();
    MMIO.with(|next| {
        let base = *next;
        let Some(limit) = base
            .checked_add(end - start)
            .and_then(|p| p.checked_add(2 * LARGE))
        else {
            return 0;
        };
        if limit >= 0xffffa00000000000 {
            return 0;
        }
        for off in (0..end - start).step_by(PAGE) {
            if vmm_map_phys(kernel(), base + off, start + off, flags) == 0 {
                for prior in (0..off).step_by(PAGE) {
                    vmm_unmap_phys(kernel(), base + prior)
                }
                return 0;
            }
        }
        *next = limit & !(LARGE - 1);
        base + (phys - start)
    })
}

#[unsafe(no_mangle)]
extern "C" fn auren_user_page_ok(root: usize, v: usize, writable: i32) -> i32 {
    if !user(root, v) {
        return 0;
    }
    let need = PRESENT | USER | if writable != 0 { RW } else { 0 };
    let mut table = root;
    for shift in [39, 30, 21, 12] {
        let e = read(slot(table, index(v, shift)));
        if e & need != need {
            return 0;
        }
        if shift == 12 {
            return 1;
        }
        let Some(next) = child(e) else { return 0 };
        table = next;
    }
    0
}
