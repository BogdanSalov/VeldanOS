# VeldanOS UEFI x86_64 loader

This crate is the native UEFI application and initial UBS producer for x86_64.

## Current milestone

- Rust no_std UEFI application entry point.
- Bounded kernel-file loading from the filesystem hosting BOOTX64.EFI (64 MiB maximum, regular files only, short-read detection).\n- Bounds-checked ELF64 little-endian / x86_64 program-header parser.
- Exact 128-byte x86_64 EPD architecture-state wire type with compile-time size, alignment, and field-offset assertions.
- Versioned x86_64 entry ABI baseline documented in `docs/specifications/ubs/x86_64-entry-abi.md`.
- Explicit rejection of malformed and unsupported executable images.

The firmware entry point currently returns EFI_UNSUPPORTED. This is
intentional: it does not yet load a kernel or transfer control. A bootloader
must not report success until it can construct and validate a complete CHP
handoff and establish the selected x86_64 entry profile.

## Implementation sequence

1. Complete independent review and conformance evidence for the versioned x86_64 entry ABI supplement.
2. Add UEFI filesystem discovery and bounded kernel-file loading.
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
