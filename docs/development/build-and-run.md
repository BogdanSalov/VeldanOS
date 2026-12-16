# Build, disk image, and QEMU

## Requirements

- Rust stable toolchain with `rustc`, `cargo`, and target `core` libraries for `x86_64-unknown-uefi` and `x86_64-unknown-none` (`rustup` is optional)
- QEMU x86_64
- OVMF UEFI firmware (CODE and VARS images)
- For disk-image creation: `sgdisk` (gdisk), `mtools`, and `readelf` (binutils)

## Rust target libraries (Fedora)

The host Rust compiler package does not necessarily include libraries for freestanding/cross targets. On Fedora, install the matching target packages for the exact installed Rust version:

```sh
sudo dnf install rust-std-static-x86_64-unknown-uefi rust-std-static-x86_64-unknown-none
```

These distribution packages provide the target libraries without requiring rustup. Keep the Fedora `rust` and `rust-std-static-*` package versions aligned. The build script checks for each target's `libcore` before invoking Cargo and prints the corresponding Fedora package command if one is missing.

## Incremental build

From the repository root:

```sh
bash scripts/veldan.sh build
# or: make build
```

Cargo's normal fingerprinting is enabled: only changed crates and dependent artifacts are rebuilt. This builds the UEFI application for `x86_64-unknown-uefi` and checks Auren for `x86_64-unknown-none`. Outputs are placed in `build/uefi/BOOTX64.EFI`.

**Kernel status:** `kernel/auren` is currently a `no_std` library scaffold. It has no executable entry point or linker script, so this build does not produce `AUREN.ELF`. The tooling deliberately refuses to manufacture a fake kernel image.

## Create a UEFI disk image

Once a real x86_64 ELF kernel has been linked:

```sh
AUREN_ELF=path/to/AUREN.ELF bash scripts/veldan.sh image
```

The script creates a 512 MiB raw disk image with:
- GPT partition table;
- one 1 MiB-aligned EFI System Partition (GPT type GUID code `EF00`);
- FAT32 filesystem;
- fallback boot path `/EFI/BOOT/BOOTX64.EFI`;
- kernel at `/EFI/VeldanOS/AUREN.ELF`.

The image is created without mounting a loop device and does not require root privileges. Override the output with `DISK_IMAGE=/path/to/disk.img`.

## Run with QEMU and OVMF

```sh
bash scripts/veldan.sh run
```

The script copies the OVMF variable store to a writable per-run file, uses OVMF CODE as read-only pflash, attaches the GPT disk through virtio-blk, and starts a Q35 machine. If firmware is not in a standard distribution path, set:

```sh
OVMF_CODE=/path/to/OVMF_CODE.fd \
OVMF_VARS=/path/to/OVMF_VARS.fd \
bash scripts/veldan.sh run
```

The default accelerator is TCG for reproducibility; set `QEMU_ACCEL=kvm` where supported.

## Current boot limitation

The current UEFI loader validates and places ELF segments but still returns `EFI_UNSUPPORTED`. It does not yet build the final page tables, emit the complete mandatory UBS handoff, call `ExitBootServices`, establish the final x86_64 entry state, or jump to Auren. Consequently, the image and QEMU commands are development infrastructure, not a claim that the OS boots yet. The next boot milestone is the page-table and transition implementation.
