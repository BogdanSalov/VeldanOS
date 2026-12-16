# VeldanOS UEFI x86_64 loader

This crate is the native UEFI application and initial UBS producer for x86_64.

## Current milestone

- Rust no_std UEFI application entry point.
- Bounded kernel-file loading from the filesystem hosting BOOTX64.EFI (64 MiB maximum, regular files only, short-read detection).\n- Bounds-checked ELF64 little-endian / x86_64 program-header parser.
- Exact 128-byte x86_64 EPD architecture-state wire type with compile-time size, alignment, and field-offset assertions.
- Versioned x86_64 entry ABI baseline documented in `docs/specifications/ubs/x86_64-entry-abi.md`.
- Explicit rejection of malformed and unsupported executable images.

The firmware entry point now locates and reads `\\EFI\\VeldanOS\\AUREN.ELF` from the same filesystem as BOOTX64.EFI and validates its ELF64 headers and program headers. It still returns EFI_UNSUPPORTED after successful validation: segment placement, relocations, mappings, CHP handoff construction, ExitBootServices, and the final x86_64 transition are not implemented. A bootloader must not report success until all of those steps are complete.

## Implementation sequence

1. Complete independent review and conformance evidence for the versioned x86_64 entry ABI supplement.
2. ~~Add UEFI filesystem discovery and bounded kernel-file loading.~~
3. Add ELF segment placement, zero-fill, relocation policy, and W^X mappings.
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
