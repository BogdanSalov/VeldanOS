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

The UEFI entry point does not use this builder yet. No handoff or bootability claim follows from this milestone. Next integration work must allocate the backing resources, provide real assembly exception entry symbols, populate the reservation ledger, and validate the final mappings before privileged descriptor activation.
