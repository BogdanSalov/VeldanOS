# Auren Kernel

The freestanding x86_64 Rust entry validates the CPU state and UBS handoff,
installs early descriptor tables, publishes the boot resource registry and reports
progress over COM1. When a supported framebuffer is available it draws a
boot console. The minimal profile halts here. Run `make smoke` to check it.

The `system` feature links the [MyOS runtime](../../docs/development/myos-integration.md)
into the same ELF. After validation the kernel transfers control to
`ubs_start` in `myos/ubs.c`. Build from the repository root with `make system`
to include services and applications on the boot disk.

In the system profile Auren provides physical frames, kernel heap allocation
and x86_64 address spaces through the existing C ABI. The allocator cores
and permission policy are under `src/memory`. The shared kernel state,
hardware-specific paging implementation and entry code are under
`src/arch/x86_64`. Shared runtime code uses the selected architecture backend
for interrupt control and address translation. Run `cargo test --locked --workspace --lib` for host tests
and `make test-system` for four-CPU guest tests.

See [Architecture boundaries](../../docs/development/architecture-boundaries.md) for the backend contract and remaining portability work.
