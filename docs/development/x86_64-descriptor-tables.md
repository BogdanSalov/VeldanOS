# x86_64 early descriptor tables

## Implemented construction primitive

`boot/uefi-x86_64/src/descriptor_tables.rs` provides an allocation-free builder for the initial bare-metal profile's normalized descriptor data:

- four-entry (32-byte) GDT: null, fixed 64-bit code descriptor, and a 16-byte available TSS descriptor;
- exactly 104 bytes of TSS with RSP0, IST1..IST4, reserved zeros, and I/O-map base 0x68;
- all 32 16-byte IDT interrupt gates, selector 0x08, attributes 0x8E, reserved zeros;
- fixed IST mapping: #DF vector 8 -> IST1, NMI vector 2 -> IST2, #MC vector 18 -> IST3, #PF vector 14 -> IST4.

The builder checks four-level canonical addresses, TSS alignment and extent, stack alignment/size/canonicality, arithmetic overflow, pairwise stack overlap, and canonical handler addresses. The TSS descriptor starts as available (access byte 0x89). The explicit `mark_tss_busy_after_ltr` method changes it to busy (0x8B) and must only be called after a successful hardware LTR.

## Deliberately not performed

This module does not allocate backing pages, discover handler addresses, establish mappings, issue LGDT/LTR/LIDT, mask interrupts, or transfer control. It is a pure data-construction primitive. The caller must reserve and map the complete GDT, TSS, IDT, handlers, entry stack, and four IST stacks with the permissions and lifetimes required by the UBS x86_64 supplement.

`exception_stubs.S` now defines 32 distinct assembly entry symbols. Each handler executes CLI followed by a local HLT loop; it does not inspect the hardware frame, touch the stack, call another routine, execute port I/O, or return. `exception_handlers.rs` exposes their addresses in vector order. These symbols currently reside in the EFI image, so that image's code pages must remain mapped executable for as long as the early IDT references them.

The descriptor storage now uses 16-byte-aligned TSS storage, ensuring that GDT, TSS, and IDT bases can all satisfy the ABI alignment requirements. Compile-time offset assertions guard the TSS and IDT placement.

The UEFI entry point still does not allocate or activate these structures. No handoff or bootability claim follows from this milestone. Integration must allocate stable backing resources, build the TSS descriptor using the final TSS address, populate the reservation ledger, and validate final mappings before privileged descriptor activation.


## UEFI backing allocation integration

The UEFI entry point now allocates the following resources with
`AllocatePages(AnyPages, LoaderData)`:

- a four-page kernel entry stack;
- four independent one-page IST stacks;
- one page for the combined GDT/TSS/IDT object.

The TSS descriptor is constructed using the actual TSS field address inside
the allocated descriptor page. The object is then written into that page.
After taking a fresh observational UEFI memory-map snapshot, `main.rs`
registers each page-rounded kernel PT_LOAD allocation, the kernel entry stack,
all four IST stacks, and the descriptor page in `TransitionMemoryPlan`.

The new `transition_resources::PageAllocation` owns each allocation and
returns it to Boot Services on ordinary error/return paths. A future successful
ExitBootServices path must deliberately retain these allocations and must not
run their Drop implementations after Boot Services become unavailable.

This is still preparation, not activation. The allocated kernel entry stack
is not yet the CPU's active RSP. The current firmware stack and EFI image
(including the exception stubs) are not yet explicitly inventoried. The
descriptor tables are not loaded, no final page-table mapping is installed,
and the loader still returns `EFI_UNSUPPORTED`. In particular, the new
reservations must not be mistaken for proof that a complete transition memory
map or a bootable handoff exists.
