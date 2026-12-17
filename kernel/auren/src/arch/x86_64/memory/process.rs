//! User roots own only the lower half, excluding shared supervisor mappings.
use super::*;

#[unsafe(no_mangle)]
extern "C" fn create_address_space() -> usize {
    let root = page_table_malloc();
    if root == 0 {
        return 0;
    }
    let pdpt = page_table_malloc();
    let pd = page_table_malloc();
    if pdpt == 0 || pd == 0 {
        for p in [root, pdpt, pd] {
            page_table_free(p)
        }
        return 0;
    }
    let kern = kernel();
    for i in 256..512 {
        write(slot(root, i), read(slot(kern, i)))
    }
    for i in 0..LOW_END / LARGE {
        write(slot(pd, i), bootstrap::kernel_pde(i))
    }
    write(pdpt, physical(pd) | PRESENT | RW | USER);
    write(root, physical(pdpt) | PRESENT | RW | USER);
    root
}

/// Walk only private subtrees. Teardown runs after the last user leaves CR3.
fn walk(
    table: usize,
    shift: usize,
    prefix: usize,
    remove: bool,
    visit: &mut impl FnMut(usize, usize, usize) -> bool,
) -> bool {
    let count = if shift == 39 { 256 } else { 512 };
    for i in 0..count {
        let addr = slot(table, i);
        let e = read(addr);
        if e & PRESENT == 0 {
            continue;
        }
        let v = prefix | (i << shift);
        if shift == 12 {
            if !visit(addr, e, v) {
                return false;
            }
        } else if !(shift == 21 && v < LOW_END)
            && let Some(next) = child(e)
            && !walk(next, shift - 9, v, remove, visit)
        {
            return false;
        }
    }
    if remove {
        page_table_free(table)
    }
    true
}

#[unsafe(no_mangle)]
extern "C" fn delete_address_space(root: usize) {
    if root == 0 || root == kernel() {
        return;
    }
    walk(root, 39, 0, true, &mut |_, e, _| {
        if e & DEVICE == 0 {
            pmm::free(e & FRAME)
        }
        true
    });
}

fn copy_frame(frame: usize) -> Option<usize> {
    let p = pmm::alloc(1, u64::MAX)?;
    // Both frames are owned RAM. Device mappings never pass through here.
    unsafe {
        core::ptr::copy_nonoverlapping((DIRECT + frame) as *const u8, (DIRECT + p) as *mut u8, PAGE)
    }
    Some(p)
}

#[unsafe(no_mangle)]
extern "C" fn vmm_fork_address_space(parent: usize) -> usize {
    if parent == 0 || parent == kernel() {
        return 0;
    }
    let root = create_address_space();
    if root == 0 {
        return 0;
    }
    let ok = walk(parent, 39, 0, false, &mut |addr, e, v| {
        let mut frame = e & FRAME;
        let mut flags = e & !(FRAME | 0x60); // child starts with accessed and dirty clear
        if flags & DEVICE != 0 {
            return vmm_map_phys(root, v, frame, flags) != 0;
        }
        if pmm::pmm_ref(frame) != 0 {
            if flags & SHARED == 0 && flags & (RW | COW) != 0 {
                flags = (flags & !RW) | COW;
                write(addr, frame | flags | (e & 0x60));
            }
        } else {
            // A private copy cannot preserve MAP_SHARED semantics.
            if flags & SHARED != 0 {
                return false;
            }
            let Some(copy) = copy_frame(frame) else {
                return false;
            };
            frame = copy;
            if flags & COW != 0 {
                flags = flags & !COW | RW
            }
        }
        if vmm_map_phys(root, v, frame, flags) == 0 {
            pmm::free(frame);
            return false;
        }
        true
    });
    // Parent permissions may already have changed even if cloning failed.
    if parent == current() {
        unsafe { load_pdbr(physical(parent)) }
    }
    unsafe { tlb_flush_user(parent, 0, USER_END) }
    if !ok {
        delete_address_space(root);
        return 0;
    }
    root
}

pub(super) static COW_LOCK: IrqLock<()> = IrqLock::new(());
#[unsafe(no_mangle)]
extern "C" fn vmm_cow_fault(root: usize, v: usize) -> i32 {
    if !user(root, v) {
        return 0;
    }
    let v = v & !(PAGE - 1);
    COW_LOCK.with(|_| {
        let Some(addr) = leaf(root, v, false) else {
            return 0;
        };
        let e = read(addr);
        if e & (PRESENT | USER) != (PRESENT | USER) {
            return 0;
        }
        if e & COW == 0 {
            if e & RW == 0 {
                return 0;
            }
            local_flush(root, v);
            return 1;
        }
        if e & (DEVICE | SHARED) != 0 {
            return 0;
        }
        let p = e & FRAME;
        let flags = (e & !(FRAME | COW)) | RW;
        if pmm::pmm_shared(p) != 0 {
            let Some(copy) = copy_frame(p) else { return 0 };
            write(addr, copy | flags);
            local_flush(root, v);
            unsafe { tlb_flush_user(root, v, v + PAGE) }
            pmm::free(p);
        } else {
            write(addr, p | flags);
            local_flush(root, v);
        }
        1
    })
}
