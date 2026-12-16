# x86_64 page-table builder

## Implemented primitive

`boot/uefi-x86_64/src/paging.rs` provides a standalone four-level x86_64 page-table builder.

- 4 KiB leaf mappings only; no 2 MiB/1 GiB huge pages.
- PML4 / PDPT / PD / PT hierarchy allocated from a caller-supplied contiguous arena.
- Explicit read-only, read-write, and read-execute permission presets.
- Explicit IA32_PAT index selection per 4 KiB leaf (PWT/PCD/PAT bits); the caller must ensure PAT index 0 is write-back and that each selected PAT entry matches the UBS resource CACHE_POLICY.
- Writable+executable leaf mappings are rejected.
- Non-executable mappings use the x86 NX bit; construction requires NXE already enabled.
- Canonical 48-bit virtual-address validation, including rejection of ranges crossing the canonical hole.
- Physical address width is conservatively limited to 52 bits.
- Duplicate leaf mappings are rejected rather than overwritten.
- The builder reports the root physical address and number of allocated table pages.
- It never writes CR3 or executes privileged instructions.

## Caller obligations

The arena must be:
1. physically contiguous and page aligned;
2. backed by the exact physical range passed as `arena_physical_base`;
3. writable and identity-mapped while the builder is running;
4. reserved from every other allocator and retained through the kernel handoff;
5. included in the eventual UBS memory/resource inventory as active translation memory.

The caller must establish NXE before using NX leaf entries and CR0.WP before relying on supervisor write-protection. The caller must also ensure four-level paging is selected (CR4.LA57=0), that the physical-address encoding is ordinary and unencrypted, and that the arena does not overlap kernel, firmware, or other live allocations.

The builder does not make mapping operations transactional: if a later page in a multi-page range conflicts or the arena runs out of table pages, earlier pages from that call may already have been installed. The caller must discard the incomplete hierarchy on any error.

## UEFI integration status

The UEFI entry path now constructs a bounded transition mapping inventory for
kernel PT_LOAD segments, the kernel entry/IST stacks, descriptor storage, the
active firmware stack descriptor, and the executing PE image sections.

The inventory computes a fixed-point arena size that includes the page-table
pages needed to map the arena itself. The entry path allocates that contiguous
arena as loader-owned memory, takes a fresh memory-map snapshot to validate and
reserve the allocation, and populates a four-level hierarchy using the
standalone builder. It checks that long-mode paging is active, CR4.LA57 is clear (the builder is
four-level only), NX is supported and EFER.NXE is already enabled, and every
mapped physical extent fits the CPUID-reported physical-address width. Active
AMD SME and Intel TME are rejected until a platform address/memory-type binding
exists. These checks are observational; the loader does not modify EFER, CR4, or CR3.

The hierarchy is still not activated. The loader intentionally returns
`EFI_UNSUPPORTED` until the final handoff buffers, complete resource records,
processor/entry-state contract, final memory-map capture, ExitBootServices
retry path, and non-returning transfer stub are implemented. In particular,
the current builder's four-level hierarchy requires CR4.LA57=0 at activation;
the final entry-state validator must establish that condition rather than
assuming firmware's paging mode.


## Transition mapping inventory

`transition_mapping.rs` now provides a bounded, fixed-capacity inventory for
identity mappings. Each entry records the virtual/physical start, page-rounded
length, W^X-safe permissions, and resource purpose. The initial profile rejects
unaligned ranges, non-canonical ranges, W+X permissions, and overlapping
virtual ranges. Physical aliases are not part of this identity-mapped profile.

The UEFI entry path currently records mappings for:
- ELF `PT_LOAD` segments, using ELF flags to choose RX, RW+NX, or RO+NX;
- the kernel entry stack and four exception/IST stacks as RW+NX;
- descriptor/TSS/IDT/GDT storage as RW+NX during early setup.

This inventory is not yet complete and is not passed to the page-table builder.
In particular, the EFI image extents (including exception stubs), active
firmware stack, page-table arena, handoff records, and final memory-map buffer
still need explicit discovery and reservations. The loader therefore continues
to return `UNSUPPORTED`; it does not switch CR3 or claim a working handoff.


### Arena sizing and population API

The transition inventory exposes `required_table_pages_upper_bound()`. It
computes a conservative four-level hierarchy bound from each mapping's touched
2 MiB, 1 GiB, and 512 GiB regions, plus the PML4 root. Ancestor tables shared
between mappings may be counted more than once; this is deliberate safe
over-allocation. The inventory also exposes `populate()` to pass its entries
to `PageTableBuilder` without duplicating mapping policy in the UEFI entry
point.

These APIs are not yet activated by `main.rs`: enabling NX, proving the arena
and all executing loader code/stack are mapped, and accounting for firmware
runtime dependencies must precede any CR3 change.
