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
    let plan = match ElfLoadPlan::build(&image) {
        Ok(plan) => plan,
        Err(_) => return Status::LOAD_ERROR,
    };

    // Allocate each PT_LOAD at its specified identity-mapped physical address,
    // copy its file bytes, and zero the remainder of its memory extent.
    // The allocations are released on return until the complete handoff path
    // is implemented; therefore this is a load test, not a bootable handoff.
    match plan.allocate_and_load(kernel.as_bytes()) {
        Ok(_loaded_image) => Status::UNSUPPORTED,
        Err(status) => status,
    }
}
