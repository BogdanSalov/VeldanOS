#![no_main]
#![no_std]

use uefi::{prelude::*, Status};
use veldan_uefi_x86_64::{
    elf::ElfImage,
    elf_loader::ElfLoadPlan,
    kernel_file::{load_kernel, KERNEL_PATH},
    memory_map::{MemoryMapSnapshot, ReservationKind, TransitionMemoryPlan},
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

    // The ELF bytes are no longer needed after all PT_LOAD segments have
    // been copied into their final allocations. Free this pool before taking
    // the observational memory-map snapshot.
    drop(image);
    drop(kernel);

    // Capture and structurally validate the firmware memory map after all
    // current loader allocations. This is only a snapshot: any later
    // allocation/protocol call can invalidate it, so it is not an EBS map key.
    let firmware_map = match uefi::boot::memory_map(uefi::boot::MemoryType::LOADER_DATA) {
        Ok(map) => map,
        Err(_) => return Status::OUT_OF_RESOURCES,
    };
    let memory_snapshot = match MemoryMapSnapshot::capture(&firmware_map) {
        Ok(snapshot) => snapshot,
        Err(_) => return Status::LOAD_ERROR,
    };

    // Record every page-rounded PT_LOAD allocation in the transition ledger.
    // This verifies that the complete live kernel image is represented by
    // loader-owned memory-map descriptors and that no allocations overlap.
    let mut transition_plan = TransitionMemoryPlan::new();
    for index in 0.._loaded_image.segment_count() {
        let Some((physical_start, length)) = _loaded_image.allocation_range(index) else {
            return Status::LOAD_ERROR;
        };
        if transition_plan.reserve(
            &memory_snapshot,
            ReservationKind::KernelImage,
            physical_start,
            length,
        ).is_err() {
            return Status::LOAD_ERROR;
        }
    }

    // This validates kernel-image reservations only. The running EFI image,
    // current stack, handoff records, descriptor tables, handlers, IST stacks,
    // page-table arena, and final memory-map buffer still need explicit
    // allocation and reservation before ExitBootServices can be attempted.
    Status::UNSUPPORTED
}
