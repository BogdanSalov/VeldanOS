#![no_main]
#![no_std]

use uefi::{prelude::*, Status};
use veldan_uefi_x86_64::{
    elf::ElfImage,
    kernel_file::{load_kernel, KERNEL_PATH},
};

#[entry]
fn main() -> Status {
    let kernel = match load_kernel(KERNEL_PATH) {
        Ok(kernel) => kernel,
        Err(status) => return status,
    };

    // Validate the complete ELF container before any placement or handoff.
    // Control transfer remains disabled until segment placement, UBS records,
    // ExitBootServices, and the exact x86_64 entry state are implemented.
    match ElfImage::parse(kernel.as_bytes()) {
        Ok(_image) => Status::UNSUPPORTED,
        Err(_) => Status::LOAD_ERROR,
    }
}
