//! Physical frame C ABI. The boot registry is the sole source of RAM grants.
use super::{DIRECT_SIZE, IrqLock, PAGE, platform};
use auren::{boot, memory::physical::Frames};
use core::ffi::c_void;
static PMM: IrqLock<Frames<{ DIRECT_SIZE / PAGE / 64 }, { PAGE as u64 }>> =
    IrqLock::new(Frames::new());

#[unsafe(no_mangle)]
extern "C" fn pmm_init() {
    let ctx = boot::current().unwrap();
    PMM.with(|p| {
        assert_eq!(p.limit, 0);
        for r in ctx.registry().ram() {
            p.grant(r.base as usize / PAGE, (r.base + r.length) as usize / PAGE);
        }
        p.reserve(0, platform::reserved_low_end() / PAGE);
        if let Some((fb, base, _)) = ctx.display() {
            let length = u64::from(fb.geometry.stride) * u64::from(fb.geometry.height);
            p.reserve(
                base as usize / PAGE,
                (base.saturating_add(length) as usize).div_ceil(PAGE),
            );
        }
        p.initial = p.available;
        let pages = p.limit.div_ceil(PAGE);
        if let Some(start) = p.allocate(pages, u64::MAX) {
            // The platform established this mapping before PMM initialization.
            let counts = unsafe {
                core::slice::from_raw_parts_mut(
                    platform::physical_to_virtual(start * PAGE) as *mut u8,
                    p.limit,
                )
            };
            p.attach_counts(start, counts);
        }
    });
}
pub(crate) fn alloc(n: usize, ceiling: u64) -> Option<usize> {
    PMM.with(|p| p.allocate(n, ceiling).map(|i| i * PAGE))
}
pub(crate) fn free(addr: usize) {
    if addr.is_multiple_of(PAGE) {
        PMM.with(|p| p.release(addr / PAGE))
    }
}
#[unsafe(no_mangle)]
extern "C" fn pmm_malloc() -> *mut c_void {
    pmm_malloc_contiguous(1)
}
#[unsafe(no_mangle)]
extern "C" fn pmm_malloc_contiguous(n: u32) -> *mut c_void {
    pmm_malloc_contiguous_below(n, u64::MAX)
}
#[unsafe(no_mangle)]
extern "C" fn pmm_malloc_contiguous_below(n: u32, max: u64) -> *mut c_void {
    alloc(n as usize, max).unwrap_or(0) as *mut c_void
}
#[unsafe(no_mangle)]
extern "C" fn pmm_free(ptr: *mut c_void) {
    free(ptr as usize)
}
#[unsafe(no_mangle)]
pub(crate) extern "C" fn pmm_ref(addr: usize) -> i32 {
    (addr.is_multiple_of(PAGE) && PMM.with(|p| p.retain(addr / PAGE))) as i32
}
#[unsafe(no_mangle)]
pub(crate) extern "C" fn pmm_shared(addr: usize) -> i32 {
    PMM.with(|p| p.shared(addr / PAGE)) as i32
}
#[unsafe(no_mangle)]
extern "C" fn get_mem_size() -> u32 {
    PMM.with(|p| (p.initial.saturating_mul(PAGE) / 1024).min(u32::MAX as usize) as u32)
}
#[unsafe(no_mangle)]
extern "C" fn get_used_blocks() -> u32 {
    PMM.with(|p| (p.limit - p.available) as u32)
}
#[unsafe(no_mangle)]
extern "C" fn get_max_blocks() -> u32 {
    PMM.with(|p| p.limit as u32)
}
