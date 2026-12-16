#![no_main]
#![no_std]

use uefi::{prelude::*, Status};
use veldan_uefi_x86_64::{
    elf::ElfImage,
    elf_loader::ElfLoadPlan,
    kernel_file::{load_kernel, KERNEL_PATH},
};

#[entry]
fn main() -> Status {
    let kernel = match load_kernel(KERNEL_PATH) {
        Ok(kernel) => kernel,
        Err(status) => return status,
    };

    let image = match ElfImage::parse(kernel.as_bytes()) {
        Ok(image) => image,
        Err(_) => return Status::LOAD_ERROR,
    };

    // Enforce the initial relocation-free, identity-linked, W^X load policy.
    // This produces a bounded plan but does not yet allocate physical pages
    // or establish virtual mappings, so control transfer remains disabled.
    match ElfLoadPlan::build(&image) {
        Ok(_plan) => Status::UNSUPPORTED,
        Err(_) => Status::LOAD_ERROR,
    }
}
