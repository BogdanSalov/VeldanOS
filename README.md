# Veldan OS

Veldan OS is an open-source operating system project focused on building a complete, modern computing environment. Developed from the ground up, it brings together system software, core infrastructure, and essential components into a single, cohesive platform.

> **Status:** Early development. Interfaces, architecture, and repository layout are subject to change.

## Project structure

- `boot/ubs` — Unified Boot Specification and boot handoff interfaces.
- `kernel/auren` — Auren, the Veldan OS kernel.
- `myos` — Integrated x86_64 C and assembly runtime, services, drivers and applications.
- `drivers` — Hardware drivers and device support.
- `services` — User-space system services.
- `fabric` — System discovery, naming, communication, and coordination.
- `runtime` — Application and execution runtimes.
- `platforms` — Architecture- and platform-specific implementations.
- `docs` — Architecture documents, specifications, and design decisions.
- `tests` — Unit, integration, and boot tests.

## Development

The UEFI loader, Auren entry, physical and virtual memory managers and kernel heap are written in Rust. The [integrated system](docs/development/myos-integration.md) links the MyOS runtime into Auren and includes a shell and graphical desktop.

```sh
make system
QEMU_CPUS=4 make run-system
```

Enter `compositor` in the guest console to open the desktop. Rebuilding with `make system` replaces the disk image.

Build the x86_64 UEFI loader and freestanding Auren kernel:

```sh
make build
```

Build automation, GPT/FAT32 image creation, QEMU/OVMF invocation, dependencies, and current boot limitations are documented in [Build and run](docs/development/build-and-run.md).

## License

Unless stated otherwise in a component or file, Veldan OS is licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE).
