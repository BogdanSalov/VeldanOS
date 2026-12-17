# Kernel architecture boundaries

Auren's shared code lives in `kernel/auren/src/boot.rs`, `memory/`,
`graphics/`, `events.rs` and `runtime/`. The algorithms for frame
accounting accept a frame size as a parameter. A 4096-byte default remains
for existing callers. The boot context takes the actual size from its entry
backend when selecting allocatable RAM.

`arch/x86_64/` owns processor entry, exception tables, interrupt control,
the direct-map layout, address conversion and four-level page tables.
`arch/mod.rs` selects the platform implementation used by the shared
runtime. The selected backend supplies `PAGE`, `DIRECT_SIZE`, low memory
reservation, physical-to-virtual translation, interrupt state save and
restore, and polling while waiting for a lock. Runtime users must call these
operations only after the backend has established the required mappings and
per-CPU state.

The current x86_64 entry consumes UBS through the existing loader crate.
Its C compatibility bridge still calls MyOS for per-CPU state and TLB
shootdown. A new backend needs its own entry and validation binding, page
tables, interrupt and TLB operations, memory map layout, linker script and
scheduler integration. The workspace does not yet provide a second backend
or a platform-independent UBS crate. The MyOS runtime remains x86_64.

The bootstrap framebuffer currently accepts the selected platform binding
used by the QEMU UEFI profile. It should be generalized when another platform
provides an independently validated mapping and display resource.
