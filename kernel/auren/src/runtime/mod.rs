//! Freestanding bindings for the system profile.
mod heap;
pub(crate) mod pmm;

use core::{
    cell::UnsafeCell,
    sync::atomic::{AtomicBool, Ordering},
};

use crate::arch::platform;
use platform::{DIRECT_SIZE, PAGE};

/// No sleeping or re-entry while holding the lock. Nested order: VM/heap -> PMM.
pub(crate) struct IrqLock<T> {
    held: AtomicBool,
    value: UnsafeCell<T>,
}
// SAFETY: the only mutable access is serialized, with local IRQs disabled.
unsafe impl<T: Send> Sync for IrqLock<T> {}
impl<T> IrqLock<T> {
    pub(crate) const fn new(value: T) -> Self {
        Self {
            held: AtomicBool::new(false),
            value: UnsafeCell::new(value),
        }
    }
    pub(crate) fn with<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let flags = platform::disable_interrupts();
        while self.held.swap(true, Ordering::Acquire) {
            while self.held.load(Ordering::Relaxed) {
                // The lock owner may be waiting for this CPU's shootdown.
                platform::poll_wait();
                core::hint::spin_loop()
            }
        }
        let result = f(unsafe { &mut *self.value.get() });
        self.held.store(false, Ordering::Release);
        platform::restore_interrupts(flags);
        result
    }
}
