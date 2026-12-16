#![no_main]
#![no_std]

use uefi::{prelude::*, Status};
use veldan_uefi_x86_64::{
    elf::ElfImage,
    elf_loader::ElfLoadPlan,
    kernel_file::{load_kernel, KERNEL_PATH},
    memory_map::MemoryMapSnapshot,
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
    // The plan is bounded and rejects relocation, W^X, and page-overlap hazards.
    let plan = match ElfLoadPlan::build(&image) {
        Ok(plan) => plan,
        Err(_) => return Status::LOAD_ERROR,
    };

    // Allocate each PT_LOAD at its specified identity-mapped physical address,
    // copy its file bytes, and zero the remainder of its memory extent.
    // The allocations are released on return until the complete handoff path
    // is implemented; therefore this is a load test, not a bootable handoff.
    let _loaded_image = match plan.allocate_and_load(kernel.as_bytes()) {
        Ok(image) => image,
        Err(status) => return status,
    };

    // Capture and structurally validate the firmware memory map after all
    // current loader allocations. This is only a snapshot: any later
    // allocation/protocol call can invalidate it, so it is not an EBS map key.
    let firmware_map = match uefi::boot::memory_map(uefi::boot::MemoryType::LOADER_DATA) {
        Ok(map) => map,
        Err(_) => return Status::OUT_OF_RESOURCES,
    };
    let _memory_snapshot = match MemoryMapSnapshot::capture(&firmware_map) {
        Ok(snapshot) => snapshot,
        Err(_) => return Status::LOAD_ERROR,
    };

    // The snapshot stage is complete, but transition reservations, final
    // GetMemoryMap/ExitBootServices, and the UBS handoff are not implemented.
    Status::UNSUPPORTED
}
