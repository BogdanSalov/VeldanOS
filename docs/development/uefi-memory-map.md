# UEFI memory-map discovery and transition planning

## Implemented snapshot stage

The module `boot/uefi-x86_64/src/memory_map.rs` copies UEFI descriptors into a bounded, allocation-free snapshot (maximum 256 descriptors). It validates descriptor revision 1 and firmware-reported descriptor stride; non-zero page counts and page-aligned physical starts; checked page-count conversion and physical ends; non-overlapping physical ranges; and sorts descriptors without assuming firmware supplied sorted entries.

Unknown memory types are classified as reserved. The snapshot distinguishes conventional, loader, boot-services, runtime-services, ACPI, MMIO, persistent, unaccepted, and other reserved regions.

Only a range wholly contained in one `CONVENTIONAL` descriptor is reported by `is_conventional_range`. This is deliberately not an allocator: the caller must subtract all live loader-owned resources before allocating from a conventional range. Boot-services code/data are kept distinct from conventional memory and are not general allocation candidates before successful `ExitBootServices`. Boot-services code/data are not treated as conventional before successful `ExitBootServices`.

The UEFI application now obtains this snapshot after loading the ELF image. It still returns `EFI_UNSUPPORTED`; it does not transfer control.

## Memory-map lifetime

The map returned by `boot::memory_map` is an observation of the map at that call. Its map key becomes stale after any allocation or other operation that changes the map. This snapshot is therefore not the final map/key for `ExitBootServices`. The final map must be acquired only after all allocations, protocol operations, handoff records, stacks, page tables, descriptor tables, and other transition resources have been finalized. No allocation may occur between final map acquisition and the corresponding `ExitBootServices` attempt.

## Required next transition planner

Before any CR3 switch or handoff, the producer still needs an explicit checked reservation ledger covering:

- the running EFI image, its code/data, active stack, and live firmware execution dependencies;
- loaded Auren PT_LOAD extents;
- kernel file buffer and all handoff/UBS record buffers;
- GDT, IDT, TSS, exception handlers, entry stack, and four IST stacks;
- page-table arena and every page-table page reachable from the final root;
- final memory-map buffer itself.

The planner must produce non-overlapping physical reservations, validate every reservation against the observed map, and generate mapping requirements from resource purpose and lifetime. It must not map all physical memory by default. Final page tables need explicit identity mappings for code and stack executing during the CR3 transition, plus final kernel mappings with W^X permissions. MMIO/framebuffer mappings require a separate cache-policy contract; they must not inherit ordinary RAM cache attributes by assumption.

## Transition reservation ledger

`TransitionMemoryPlan` provides a bounded ledger for up to 64 explicitly supplied live-resource ranges. Each reservation must be page-aligned, non-empty, fully contained in one descriptor, and non-overlapping with every prior reservation. It accepts explicitly identified loader and boot-services code/data extents; it rejects runtime, MMIO, unaccepted, conventional, and reserved ranges. The caller must provide actual addresses and lengths for every live resource—the ledger does not infer the running image, stack, or other allocations from descriptor types alone.

The ledger is now populated by `main.rs` for each page-rounded loaded kernel PT_LOAD allocation. It does not yet register the running EFI image, active stack, handoff records, descriptor tables, handlers, IST stacks, page-table arena, or final memory-map buffer. It does not select free pages or generate page-table mappings. A complete planner still needs to reconcile the full live reservation set against the final post-allocation memory map and generate resource-specific mapping requirements.

## Not implemented yet

- complete reservation coverage for EFI image, active stack, metadata, descriptor tables, handlers, IST stacks, page tables, and final memory-map buffer;
- final memory-map buffer sizing/retry strategy;
- `ExitBootServices` and stale-key retry handling;
- final GDT/TSS/IDT construction and validation;
- CR3 transition and final UBS records;
- non-returning jump to Auren.

No bootability claim is made until those stages are implemented and tested.
