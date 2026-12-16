# Veldan OS

Veldan OS is an open-source operating system project focused on building a complete, modern computing environment. Developed from the ground up, it brings together system software, core infrastructure, and essential components into a single, cohesive platform.

> **Status:** Early development. Interfaces, architecture, and repository layout are subject to change.

## Project structure

- `boot/ubs` — Unified Boot Specification and boot handoff interfaces.
- `kernel/auren` — Auren, the Veldan OS kernel.
- `drivers` — Hardware drivers and device support.
- `services` — User-space system services.
- `fabric` — System discovery, naming, communication, and coordination.
- `runtime` — Application and execution runtimes.
- `platforms` — Architecture- and platform-specific implementations.
- `docs` — Architecture documents, specifications, and design decisions.
- `tests` — Unit, integration, and boot tests.

## Development

The project is primarily written in Rust. Low-level architecture-specific code may also use assembly where required.

Build the x86_64 UEFI loader and check the freestanding kernel crate:

```sh
make build
```

Build automation, GPT/FAT32 image creation, QEMU/OVMF invocation, dependencies, and current boot limitations are documented in [Build and run](docs/development/build-and-run.md).

## License

Unless stated otherwise in a component or file, Veldan OS is licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE).
