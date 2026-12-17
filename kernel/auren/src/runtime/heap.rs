//! Kernel heap ABI. Arena zero is permanent and one spare may stay warm.
use super::{IrqLock, PAGE, platform, pmm};
use auren::memory::heap::Arena;
use core::ffi::c_void;
const MIN: usize = 1 << 20;
#[repr(align(16))]
struct Storage([u8; MIN]);
static mut INITIAL: Storage = Storage([0; MIN]);
static HEAP: IrqLock<[Arena; 129]> = IrqLock::new([const { Arena::EMPTY }; 129]);

#[unsafe(no_mangle)]
extern "C" fn kheap_init() {
    HEAP.with(|areas| {
        assert_eq!(areas[0].size(), 0);
        // BSS belongs to the kernel and is excluded from PMM grants.
        areas[0] = unsafe { Arena::new(core::ptr::addr_of_mut!(INITIAL.0) as usize, MIN) };
    });
}

fn allocate(len: usize) -> Option<usize> {
    let size = Arena::required(len)?
        .max(MIN)
        .checked_next_multiple_of(PAGE)?;
    HEAP.with(|areas| {
        if let Some(addr) = areas.iter_mut().find_map(|a| a.allocate(len)) {
            return Some(addr);
        }
        let slot = areas[1..].iter_mut().find(|a| a.size() == 0)?;
        let base = pmm::alloc(size / PAGE, u64::MAX)?;
        // The complete contiguous allocation is now owned by this arena.
        *slot = unsafe { Arena::new(platform::physical_to_virtual(base), size) };
        slot.allocate(len)
    })
}
#[unsafe(no_mangle)]
extern "C" fn kmalloc(len: usize) -> *mut c_void {
    allocate(len).unwrap_or(0) as *mut c_void
}
#[unsafe(no_mangle)]
extern "C" fn kfree(ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    HEAP.with(|areas| {
        let Some(i) = areas.iter_mut().position(|a| a.release(ptr as usize)) else {
            return;
        };
        if i == 0 || areas[i].used() != 0 {
            return;
        }
        if areas[1..]
            .iter()
            .filter(|a| a.size() != 0 && a.used() == 0)
            .count()
            > 1
        {
            let old = core::mem::replace(&mut areas[i], Arena::EMPTY);
            for off in (0..old.size()).step_by(PAGE) {
                pmm::free(platform::virtual_to_physical(old.base() + off))
            }
        }
    })
}
#[unsafe(no_mangle)]
extern "C" fn get_heap_size() -> i32 {
    HEAP.with(|a| {
        a.iter()
            .map(Arena::size)
            .sum::<usize>()
            .min(i32::MAX as usize) as i32
    })
}
#[unsafe(no_mangle)]
extern "C" fn get_used_heap() -> i32 {
    HEAP.with(|a| {
        a.iter()
            .map(Arena::used)
            .sum::<usize>()
            .min(i32::MAX as usize) as i32
    })
}
#[unsafe(no_mangle)]
extern "C" fn kheap_areas() -> i32 {
    HEAP.with(|a| a.iter().filter(|x| x.size() != 0).count() as i32)
}
