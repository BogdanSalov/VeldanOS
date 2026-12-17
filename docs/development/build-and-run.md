# Build, disk image, and QEMU

For a shell, services and desktop, follow the [integrated system guide](myos-integration.md). The commands below cover the minimal boot profile.

## Requirements

- Rust toolchain pinned in `rust-toolchain.toml` and managed by rustup
- QEMU x86_64
- OVMF UEFI firmware (CODE and VARS images)
- For disk-image creation: `sgdisk` (gdisk), `mtools`, and `readelf` (binutils)

## Rust targets

The build script installs the required targets into the active rustup toolchain automatically:

- `x86_64-unknown-uefi` for the UEFI loader;
- `x86_64-unknown-none` for the freestanding Auren crate.

No separate Fedora `rust-std-static-*` packages are needed. Ensure the active compiler is managed by rustup and that the rustup toolchain is selected in the shell running the build.

## Incremental build

From the repository root:

```sh
bash scripts/veldan.sh build
# or: make build
```

Cargo builds `build/uefi/BOOTX64.EFI` and `build/kernel/AUREN.ELF` incrementally.

## Create a UEFI disk image

Run `make image` after `make build`, or use `make all` to build both artifacts and create the image. Set `AUREN_ELF` to override the kernel.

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

## Verify the kernel handoff

```sh
make smoke
```

This builds the two artifacts with the QEMU framebuffer binding, boots a temporary GPT image with QEMU/OVMF, and requires `AUREN: UBS accepted` and `AUREN: framebuffer drawn` on COM1. It also captures the QEMU display via QMP and verifies the yellow rectangle drawn by Auren. The test checks a machine without a graphics device and rejects a kernel with an invalid ELF signature.

The tested configuration is QEMU Q35 with TCG, the `qemu64` CPU model, 512 MiB RAM, OVMF, four-level paging, and a fixed-address ELF64 image. The loader constructs UBS before and after `ExitBootServices`, activates its own tables, and jumps to the kernel. The memory inventory conservatively offers conventional RAM and retains boot allocations. Auren builds the boot resource registry and checks allocatable RAM ranges. Boot modules, relocations and firmware runtime services are outside this initial path. Hardware conformance and independent UBS interoperability require additional validation.

## UEFI graphics discovery

The default loader observes the current GOP mode and emits an optional partial inventory without granting framebuffer access. UEFI alone does not guarantee post-ExitBootServices framebuffer validity.

For the test configuration, `VELDAN_QEMU_FRAMEBUFFER=1 make all` selects a QEMU Q35/TCG, OVMF and standard VGA binding. It retains the unmodified display and its GOP linear aperture until Auren halts, describes the framebuffer and its resource in UBS, and maps it for kernel read/write. This is an explicit test-platform assumption that must not be enabled on arbitrary hardware or other virtual-machine configurations. Blt-only, unsupported or unaligned modes remain observation-only. Auren validates the handoff and draws a yellow rectangle; it does not initialize a graphics driver or change modes.
