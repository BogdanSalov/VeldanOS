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
2. Rust validates the original handoff and publishes an immutable boot
   context. It exposes a read-only slice of approved RAM ranges, compatible
   framebuffer fields and an optional RSDP to the C adapter.
3. The adapter switches stacks and loads the root prepared by Auren. Auren identity
   maps the first 4 GiB and builds a 64 GiB supervisor direct map. Kernel
   pages have separate text, read-only data and writable data permissions.
   The kernel starts at 32 MiB. The runtime reserves the first 48 MiB and
   user executables start at virtual address 48 MiB.
4. The C entry calls the Auren PMM, VMM and heap initialization functions.
   The MyOS runtime initializes interrupts,
   SMP, timers, devices, VFS and scheduling. It launches init and user
   services including seatd, consoled, netd, appd and fontd.

## Auren ownership of boot resources

The first three responsibilities migrated to Auren are implemented in
[`boot.rs`](../../kernel/auren/src/boot.rs).

1. `BootContext` retains the optional ACPI snapshot, display descriptor
   and resource inventory in kernel storage. The x86_64 entry validates
   the original address bound by UBS before copying metadata. No slices
   into loader storage survive the page-table switch.
2. `ResourceRegistry` indexes resources by ID with a bounded linear lookup
   over at most 1024 entries. Access through `boot::current()` becomes
   available after a single successful publication. Secondary CPUs use
   acquire loads. Duplicate IDs, overlapping RAM grants, missing usable RAM
   or invalid display bindings prevent publication.
3. Each resource retains the RDR identity, ownership, rights, sharing,
   lifetime, release event, attributes and relationships. Range resources
   carry their matching MRID scope, provenance and completeness. The boot
   snapshot records initial authority. Resources pending a release event
   stay excluded from the RAM grant. No runtime reclamation is implied.

The C ABI for RAM is a pointer to immutable pairs of 64-bit base and length
plus a 32-bit count. The AP trampoline check, system information and
`/proc/memmap` consume this view. The procfs text format keeps type 1 for
usable ranges. Auren reads the original registry directly for PMM setup.

## Memory management in the system profile

The system links one implementation of the physical allocator, page table
manager and kernel heap. Existing callers include the MyOS C headers.
The implementation lives under [Auren](../../kernel/auren/src/).

| Area | Auren implementation | C entry points |
| --- | --- | --- |
| Physical frames | `memory/physical.rs`, `runtime/pmm.rs` | `pmm_malloc`, `pmm_malloc_contiguous_below`, `pmm_ref`, `pmm_free` |
| Kernel heap | `memory/heap.rs`, `runtime/heap.rs` | `kmalloc`, `kfree`, heap statistics |
| Virtual memory | `memory/virtual_memory.rs`, `arch/x86_64/memory/` | `vmm_map_phys`, `vmm_unmap_range`, `vmm_protect_range`, `vmm_cow_fault`, address-space creation, cloning and deletion |

The PMM distinguishes live allocations from reserved frames using two
bitmaps. It excludes the low 48 MiB and display aperture, clips grants to
the 64 GiB direct map and treats DMA ceilings as inclusive byte addresses.
Reference counts occupy pinned RAM. If count storage cannot be allocated
or a count saturates, fork copies private pages and fails when a shared
mapping cannot be retained. The heap aligns payloads to 16 bytes, starts
in a 1 MiB static arena and can add up to 128 contiguous areas. It retains
one empty dynamic area and returns other empty areas to the PMM.

The x86_64 implementation prepares the permanent kernel root, configures
paging controls, shares supervisor mappings and manages private page tables.
Device mappings never release a physical frame. Range unmaps invalidate
translations on other CPUs before reusing RAM. Spin loops with interrupts
disabled poll pending TLB requests to avoid blocking a remote shootdown.

MyOS still owns process lifetimes, file-backed and anonymous mapping policy
in `mm/mmap.c`, stack growth, syscall buffer fault handling, per-CPU scheduler
state and interprocessor interrupts. The x86_64 profile requires NX. SMAP
remains disabled while legacy handlers directly access user buffers.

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
