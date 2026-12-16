#![no_main]
#![no_std]

use uefi::{prelude::*, Status};
use veldan_uefi_x86_64::{
    elf::ElfImage,
    elf_loader::ElfLoadPlan,
    kernel_file::{load_kernel, KERNEL_PATH},
    memory_map::{MemoryMapSnapshot, ReservationKind, TransitionMemoryPlan},
    descriptor_tables::{EarlyDescriptorTables, StackRange},
    exception_handlers,
    transition_resources::PageAllocation,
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

    // Allocate stable backing pages for the initial stack and descriptor state.
    // The descriptor table object is placed in its own page; its TSS descriptor
    // is built against the actual TSS field address inside that allocation.
    let mut entry_stack_allocation = match PageAllocation::allocate(4) {
        Ok(allocation) => allocation,
        Err(_) => return Status::OUT_OF_RESOURCES,
    };
    let entry_stack = StackRange {
        base: entry_stack_allocation.physical_start(),
        length: entry_stack_allocation.length(),
    };

    let mut ist_allocations = [
        match PageAllocation::allocate(1) { Ok(a) => a, Err(_) => return Status::OUT_OF_RESOURCES },
        match PageAllocation::allocate(1) { Ok(a) => a, Err(_) => return Status::OUT_OF_RESOURCES },
        match PageAllocation::allocate(1) { Ok(a) => a, Err(_) => return Status::OUT_OF_RESOURCES },
        match PageAllocation::allocate(1) { Ok(a) => a, Err(_) => return Status::OUT_OF_RESOURCES },
    ];
    let ist_stacks = [
        StackRange { base: ist_allocations[0].physical_start(), length: ist_allocations[0].length() },
        StackRange { base: ist_allocations[1].physical_start(), length: ist_allocations[1].length() },
        StackRange { base: ist_allocations[2].physical_start(), length: ist_allocations[2].length() },
        StackRange { base: ist_allocations[3].physical_start(), length: ist_allocations[3].length() },
    ];

    let mut descriptor_allocation = match PageAllocation::allocate(1) {
        Ok(allocation) => allocation,
        Err(_) => return Status::OUT_OF_RESOURCES,
    };
    let descriptor_base = descriptor_allocation.physical_start();
    let tss_address = descriptor_base
        + core::mem::offset_of!(EarlyDescriptorTables, tss) as u64;
    let descriptors = match EarlyDescriptorTables::build(
        tss_address,
        entry_stack,
        ist_stacks,
        exception_handlers::handler_addresses(),
    ) {
        Ok(tables) => tables,
        Err(_) => return Status::LOAD_ERROR,
    };
    unsafe { descriptor_allocation.as_mut_ptr::<EarlyDescriptorTables>().write(descriptors); }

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

    // Record every live resource that must survive the transition.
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

    for (kind, allocation) in [
        (ReservationKind::ActiveStack, &entry_stack_allocation),
        (ReservationKind::DescriptorTables, &descriptor_allocation),
    ] {
        if transition_plan.reserve(
            &memory_snapshot, kind,
            allocation.physical_start(), allocation.length(),
        ).is_err() { return Status::LOAD_ERROR; }
    }
    for allocation in &ist_allocations {
        if transition_plan.reserve(
            &memory_snapshot, ReservationKind::ExceptionStack,
            allocation.physical_start(), allocation.length(),
        ).is_err() { return Status::LOAD_ERROR; }
    }

    // This validates the kernel image, entry/IST stacks, and descriptor storage.
    // EFI image code (including handlers), active firmware stack, handoff records,
    // page-table arena, and final memory-map buffer remain to be accounted for.

    // current stack, handoff records, descriptor tables, handlers, IST stacks,
    // page-table arena, and final memory-map buffer still need explicit
    // allocation and reservation before ExitBootServices can be attempted.
    Status::UNSUPPORTED
}
