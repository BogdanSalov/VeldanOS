//! UEFI page allocations retained for the x86_64 transition.
use core::{marker::PhantomData, ptr::NonNull};
use uefi::{boot::{self, AllocateType, MemoryType}, Status};

pub const PAGE_SIZE: u64 = 4096;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AllocationError { ZeroPages, SizeOverflow, Firmware(Status) }

pub struct PageAllocation {
    base: NonNull<u8>,
    pages: usize,
    _not_send: PhantomData<*mut ()>,
}

impl PageAllocation {
    pub fn allocate(pages: usize) -> Result<Self, AllocationError> {
        if pages == 0 { return Err(AllocationError::ZeroPages); }
        let base = boot::allocate_pages(AllocateType::AnyPages, MemoryType::LOADER_DATA, pages)
            .map_err(|error| AllocationError::Firmware(error.status()))?;
        Ok(Self { base, pages, _not_send: PhantomData })
    }

    pub fn physical_start(&self) -> u64 { self.base.as_ptr() as u64 }
    pub fn length(&self) -> u64 { (self.pages as u64) * PAGE_SIZE }
    pub fn pages(&self) -> usize { self.pages }
    pub fn as_mut_ptr<T>(&mut self) -> *mut T { self.base.as_ptr().cast() }
}

impl Drop for PageAllocation {
    fn drop(&mut self) {
        // The allocation must be intentionally leaked before a successful
        // ExitBootServices. Until then, Drop safely returns it to Boot Services.
        let _ = unsafe { boot::free_pages(self.base, self.pages) };
    }
}
