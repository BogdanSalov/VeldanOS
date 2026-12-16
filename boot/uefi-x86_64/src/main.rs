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
    paging::PagePermissions,
    transition_mapping::{MappingKind, TransitionMappingPlan},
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
    let entry_stack_allocation = match PageAllocation::allocate(4) {
        Ok(allocation) => allocation,
        Err(_) => return Status::OUT_OF_RESOURCES,
    };
    let entry_stack = StackRange {
        base: entry_stack_allocation.physical_start(),
        length: entry_stack_allocation.length(),
    };

    let ist_allocations = [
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

    // Capture the live firmware RSP before any further calls can obscure
    // which descriptor backs the active UEFI stack. UEFI does not expose an
    // exact stack extent, so the entire containing BootServicesData descriptor
    // is the conservative mapping and reservation unit.
    let active_rsp: u64;
    unsafe { core::arch::asm!("mov {}, rsp", out(reg) active_rsp, options(nomem, nostack, preserves_flags)); }
    let active_stack_region = match memory_snapshot.region_containing(active_rsp) {
        Some(region) if region.kind == veldan_uefi_x86_64::memory_map::MemoryRegionKind::BootServicesData => region,
        _ => return Status::LOAD_ERROR,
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
        (ReservationKind::KernelEntryStack, &entry_stack_allocation),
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

    // Preserve the complete firmware stack descriptor. The exact stack
    // bounds are not published by UEFI; retaining the whole descriptor avoids
    // an unsafe guessed lower bound and keeps the memory allocator from
    // reclaiming adjacent pages that may be used by firmware stack growth.
    if transition_plan.reserve(
        &memory_snapshot, ReservationKind::ActiveStack,
        active_stack_region.physical_start, active_stack_region.length,
    ).is_err() {
        return Status::LOAD_ERROR;
    }

    // Discover the currently executing PE/COFF image through the standard
    // EFI_LOADED_IMAGE_PROTOCOL. The image must remain mapped after the CR3
    // transition because this code contains the final transition and fault stubs.
    let loaded_image_protocol = match uefi::boot::open_protocol_exclusive::<uefi::proto::loaded_image::LoadedImage>(
        uefi::boot::image_handle(),
    ) {
        Ok(protocol) => protocol,
        Err(_) => return Status::LOAD_ERROR,
    };
    let (loader_image_base, loader_image_size) = loaded_image_protocol.info();
    drop(loaded_image_protocol);
    let loader_image = match unsafe {
        veldan_uefi_x86_64::loader_image::LoaderImageLayout::parse(
            loader_image_base.cast::<u8>(), loader_image_size,
        )
    } {
        Ok(layout) => layout,
        Err(_) => return Status::LOAD_ERROR,
    };

    // Build the currently-known identity mapping inventory. This remains
    // deliberately separate from PageTableBuilder until every live firmware
    // dependency and the final handoff buffers have explicit extents.
    let mut transition_mappings = TransitionMappingPlan::new();
    for index in 0..plan.segment_count() {
        let Some(segment) = plan.segment(index) else { return Status::LOAD_ERROR; };
        let rounded = match (segment.memory_size as u64).checked_add(4095) {
            Some(value) => value & !4095,
            None => return Status::LOAD_ERROR,
        };
        let permissions = if segment.flags & 1 != 0 {
            PagePermissions::READ_EXECUTE
        } else if segment.flags & 2 != 0 {
            PagePermissions::READ_WRITE
        } else {
            PagePermissions::READ_ONLY
        };
        let kind = if segment.flags & 1 != 0 {
            MappingKind::KernelText
        } else if segment.flags & 2 != 0 {
            MappingKind::KernelData
        } else {
            MappingKind::KernelReadOnly
        };
        if transition_mappings.add_identity(
            segment.virtual_address, rounded, permissions, kind,
        ).is_err() {
            return Status::LOAD_ERROR;
        }
    }

    if transition_mappings.add_identity(
        entry_stack.base, entry_stack.length, PagePermissions::READ_WRITE,
        MappingKind::KernelEntryStack,
    ).is_err() {
        return Status::LOAD_ERROR;
    }
    if transition_mappings.add_identity(
        descriptor_allocation.physical_start(), descriptor_allocation.length(),
        PagePermissions::READ_WRITE, MappingKind::DescriptorTables,
    ).is_err() {
        return Status::LOAD_ERROR;
    }
    for allocation in &ist_allocations {
        if transition_mappings.add_identity(
            allocation.physical_start(), allocation.length(),
            PagePermissions::READ_WRITE, MappingKind::ExceptionStack,
        ).is_err() {
            return Status::LOAD_ERROR;
        }
    }

    // The active UEFI stack is firmware-owned writable data. Map the full
    // containing descriptor because its exact stack extent is not discoverable.
    if transition_mappings.add_identity(
        active_stack_region.physical_start, active_stack_region.length,
        PagePermissions::READ_WRITE, MappingKind::ActiveStack,
    ).is_err() {
        return Status::LOAD_ERROR;
    }

    // Map every page of the executing UEFI image using permissions derived
    // from its in-memory PE section table. The parser rejects shared-page
    // ambiguity and writable-executable sections rather than weakening W^X.
    if loader_image.add_to_transition_plan(&mut transition_mappings).is_err() {
        return Status::LOAD_ERROR;
    }
    for index in 0..loader_image.len() {
        let Some(section) = loader_image.section(index) else { return Status::LOAD_ERROR; };
        if transition_plan.reserve(
            &memory_snapshot, ReservationKind::LoaderImage,
            section.virtual_start, section.length,
        ).is_err() {
            return Status::LOAD_ERROR;
        }
    }

    // The inventory above is intentionally partial. The active firmware
    // stack, firmware/system-table dependencies, page-table arena, handoff
    // records, and final memory-map buffer are not yet represented. Consequently
    // no page tables are built and CR3 is not changed.

    Status::UNSUPPORTED
}
