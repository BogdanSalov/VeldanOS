# Auren Kernel

Auren is the kernel of Veldan OS. The implementation is primarily Rust and is intended to operate without the host operating system's standard library.

The freestanding x86_64 executable enters through `_start`, checks the initial UBS handoff and CPU state, reports the result on COM1, and halts. Run `make smoke` from the repository root to verify this path in QEMU with OVMF.
