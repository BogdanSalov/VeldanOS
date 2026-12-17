# Integrated x86_64 system

The system profile includes C and assembly sources adapted from
[BogdanSalov/myos](https://github.com/BogdanSalov/myos/tree/ae520690551132227a8ffd68f1b05c6e715387af)
under [Apache 2.0](../../myos/LICENSE). The Veldan UEFI loader boots one
`AUREN.ELF`. The disk includes the applications, services, configuration and
assets alongside the EFI files on a writable FAT32 partition.

## Build and boot

Install the [boot tools](build-and-run.md), GNU Make, GCC for x86_64,
GNU binutils, Python 3 and NASM. Run from the repository root on Linux.

```sh
make system
QEMU_CPUS=4 make run-system
```

Type `compositor` in the guest console to open the graphical desktop.
Use `make run-system` again to keep disk changes. Back up
`build/system/VeldanOS-x86_64-uefi.img` before running `make system`
again or cleaning the build. The raw GPT image is 512 MiB.

The tested machine uses OVMF, Q35, TCG, qemu64, 512 MiB RAM, standard VGA,
AHCI and e1000. The system profile enables the QEMU framebuffer binding.
Its assumptions about display ownership after ExitBootServices are specific
to this configuration. BIOS boot and physical machines are untested.

## Boot boundary

1. The UEFI producer loads Auren and constructs the UBS handoff. An optional
   Veldan record carries an inline ACPI RSDP snapshot for platform discovery.
   Type `0x80005641`, schema 1.0, is noncritical and contains a 24-byte
   header and 36-byte payload. The consumer ignores duplicate snapshots,
   unknown versions and invalid payloads. It checks the signature, revision
   of at least 2, exact length and both checksums.
2. Rust validates the handoff and selects transferred RAM with allocation
   rights. It supplies these ranges, the supported framebuffer and the
   optional RSDP to the C adapter. The memory map is bounded. Unspecified
   memory is never offered to the allocator.
3. The adapter replaces the boot stack and paging structures. It identity
   maps the first 4 GiB and builds a 64 GiB supervisor direct map. Kernel
   pages have separate text, read-only data and writable data permissions.
   The kernel starts at 32 MiB. The runtime reserves the first 48 MiB and
   user executables start at virtual address 48 MiB.
4. The C runtime takes over physical and virtual memory management. The
   early Rust allocator is retired. The runtime initializes interrupts,
   SMP, timers, devices, VFS and scheduling. It launches init and user
   services including seatd, consoled, netd, appd and fontd.

## Verification

Run these targets sequentially. They share intermediate build output.
Python 3 is needed for the test harnesses and dosfstools for USB storage.

| Command | Coverage |
| --- | --- |
| `make smoke` | Minimal UBS boot, framebuffer, headless and invalid ELF cases |
| `make test-system` | Four-CPU boot, guest system tests and shutdown |
| `make test-gui` | Surface replacement, composition and window operations |
| `make test-desktop` | Desktop interaction |
| `make test-net` | e1000, ARP, ICMP, routes and interface state |
| `make test-usb` | USB storage, host filesystem checks and HID |

The integrated runtime still uses MyOS system calls and object APIs. Some
programs retain upstream names. The port omits the old boot chain, Wi-Fi
driver and utility, and other CPU architectures. The default build uses
bitmap fallback without external fonts and excludes optional musl software.
The system build uses `scripts/kernel-symbols.py` to populate the panic
symbol table from the final ELF. The linker reserves 128 KiB of read-only
storage. The build fails if names and addresses exceed this capacity.
