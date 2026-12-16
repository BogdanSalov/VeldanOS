# UEFI memory-map discovery and transition planning

## Implemented snapshot stage

The module `boot/uefi-x86_64/src/memory_map.rs` copies UEFI descriptors into a bounded, allocation-free snapshot (maximum 256 descriptors). It validates descriptor revision 1 and firmware-reported descriptor stride; non-zero page counts and page-aligned physical starts; checked page-count conversion and physical ends; non-overlapping physical ranges; and sorts descriptors without assuming firmware supplied sorted entries.

Unknown memory types are classified as reserved. The snapshot distinguishes conventional, loader, boot-services, runtime-services, ACPI, MMIO, persistent, unaccepted, and other reserved regions.

Only a range wholly contained in one `CONVENTIONAL` descriptor is reported by `is_conventional_range`. This is deliberately not an allocator: the caller must subtract all live loader-owned resources before allocating from a conventional range. Boot-services code/data are not treated as conventional before successful `ExitBootServices`.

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

## Not implemented yet

- reservation ledger and transition-memory plan;
- final memory-map buffer sizing/retry strategy;
- `ExitBootServices` and stale-key retry handling;
- final GDT/TSS/IDT construction and validation;
- CR3 transition and final UBS records;
- non-returning jump to Auren.

No bootability claim is made until those stages are implemented and tested.
