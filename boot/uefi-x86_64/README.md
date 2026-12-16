# VeldanOS UEFI x86_64 loader

This crate is the native UEFI application and initial UBS producer for x86_64.

## Current milestone

- Rust no_std UEFI application entry point.
- Bounded kernel-file loading from the filesystem hosting BOOTX64.EFI (64 MiB maximum, regular files only, short-read detection).
- Bounds-checked ELF64 little-endian / x86_64 program-header parser.\n- Strict relocation-free ELF load planner: bounded PT_LOAD count/span, identity-linked segments, page alignment, no overlapping pages, and W^X enforcement.
- Exact 128-byte x86_64 EPD architecture-state wire type with compile-time size, alignment, and field-offset assertions.
- Versioned x86_64 entry ABI baseline documented in `docs/specifications/ubs/x86_64-entry-abi.md`.
- Explicit rejection of malformed and unsupported executable images.

The firmware entry point now locates and reads `\EFI\VeldanOS\AUREN.ELF` from the same filesystem as BOOTX64.EFI and validates its ELF64 headers and program headers, then builds a strict load plan. The first policy accepts only ET_EXEC with identity-linked PT_LOAD segments; ET_DYN, PT_INTERP, PT_DYNAMIC, writable-executable segments, unaligned segments, and overlapping page ranges are rejected. It still returns EFI_UNSUPPORTED after planning: physical page placement, page-table construction, CHP handoff construction, ExitBootServices, and the final x86_64 transition are not implemented. A bootloader must not report success until all of those steps are complete.

## Implementation sequence

1. Complete independent review and conformance evidence for the versioned x86_64 entry ABI supplement.
2. ~~Add UEFI filesystem discovery and bounded kernel-file loading.~~
3. ~~Add bounded ELF load planning and W^X validation.~~\n4. Add physical segment placement, zero-fill into allocated pages, page-table mappings, and an explicit relocation policy.
4. Discover UEFI memory and GOP state; preserve loader allocations.
5. Build and validate all seven mandatory CHP record types and root framing.
6. Obtain the final UEFI memory map and call ExitBootServices.
7. Establish exact x86_64 entry state and transfer control to Auren.
8. Add QEMU/OVMF integration and malformed-input tests.

## Build

Install the x86_64-unknown-uefi Rust target, then run:

```sh
cargo build -p veldan-uefi-x86_64 --target x86_64-unknown-uefi
```

The generated EFI application is BOOTX64.EFI under the target build
directory. This milestone is not yet a bootable VeldanOS image.
