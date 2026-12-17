# Auren Kernel

The freestanding x86_64 Rust entry validates the CPU state and UBS handoff,
installs early descriptor tables, initializes a frame allocator and reports
progress over COM1. When a supported framebuffer is available it draws a
boot console. The minimal profile halts here. Run `make smoke` to check it.

The `system` feature links the [MyOS runtime](../../docs/development/myos-integration.md)
into the same ELF. After validation the kernel transfers control to
`ubs_start` in `myos/ubs.c`. Build from the repository root with `make system`
to include services and applications on the boot disk.
