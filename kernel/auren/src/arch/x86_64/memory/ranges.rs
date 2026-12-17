//! Range operations are called under the process mapping lock.
use super::*;

fn valid(root: usize, start: usize, end: usize) -> bool {
    user(root, start)
        && start < end
        && end <= USER_END
        && start.is_multiple_of(PAGE)
        && end.is_multiple_of(PAGE)
}

#[unsafe(no_mangle)]
extern "C" fn vmm_unmap_range(root: usize, start: usize, end: usize) {
    if !valid(root, start, end) {
        return;
    }
    let mut batch = [0; 32];
    let mut count = 0;
    let mut begin = start;
    let mut v = start;
    while v < end {
        let Some(addr) = leaf(root, v, false) else {
            v = (v + LARGE) & !(LARGE - 1);
            continue;
        };
        let e = unsafe { AtomicUsize::from_ptr(addr as *mut usize).swap(0, SeqCst) };
        if e & PRESENT != 0 {
            local_flush(root, v);
            if e & DEVICE == 0 {
                batch[count] = e & FRAME;
                count += 1;
            }
        }
        v += PAGE;
        if count == batch.len() {
            unsafe { tlb_flush_user(root, begin, v) }
            for p in batch {
                pmm::free(p)
            }
            begin = v;
            count = 0;
        }
    }
    if begin < end {
        unsafe { tlb_flush_user(root, begin, end) }
    }
    for &p in &batch[..count] {
        pmm::free(p)
    }
}

/// Detach empty tables under mmap_lock. The caller performs the cross-CPU
/// shootdown before actually freeing the returned direct-map pointers.
#[unsafe(no_mangle)]
extern "C" fn vmm_take_empty_tables(
    root: usize,
    start: usize,
    end: usize,
    out: *mut usize,
    max: i32,
) -> i32 {
    if !valid(root, start, end) || out.is_null() || max < 3 {
        return 0;
    }
    let mut n = 0;
    for v in (start & !(LARGE - 1)..end).step_by(LARGE) {
        if max - n < 3 {
            break;
        }
        let a = slot(root, index(v, 39));
        let Some(pdpt) = child(read(a)) else { continue };
        let b = slot(pdpt, index(v, 30));
        let Some(pd) = child(read(b)) else { continue };
        let c = slot(pd, index(v, 21));
        for parent in [c, b, a] {
            if parent == root {
                break;
            }
            let e = read(parent);
            let Some(table) = child(e) else { break };
            if (0..512).any(|i| read(slot(table, i)) != 0) || replace(parent, e, 0).is_err() {
                break;
            }
            unsafe { out.add(n as usize).write(table) }
            n += 1;
        }
    }
    n
}

#[unsafe(no_mangle)]
extern "C" fn vmm_protect_range(root: usize, start: usize, end: usize, prot: i32) {
    if !valid(root, start, end) {
        return;
    }
    process::COW_LOCK.with(|_| {
        for v in (start..end).step_by(PAGE) {
            let Some(addr) = leaf(root, v, false) else {
                continue;
            };
            let old = read(addr);
            if old & PRESENT == 0 {
                continue;
            }
            let mut e = old & !(RW | COW | USER | NX);
            if prot & 4 == 0 {
                e |= vmm_nx_flag()
            }
            if prot & 7 != 0 {
                e |= USER
            }
            let shared = e & (DEVICE | SHARED) != 0;
            let owners = !shared && prot & 2 != 0 && pmm::pmm_shared(e & FRAME) != 0;
            e |= match write_mode(prot & 2 != 0, shared, owners) {
                WriteMode::ReadOnly => 0,
                WriteMode::Writable => RW,
                WriteMode::CopyOnWrite => COW,
            };
            write(addr, e);
            local_flush(root, v);
        }
        unsafe { tlb_flush_user(root, start, end) }
    })
}
