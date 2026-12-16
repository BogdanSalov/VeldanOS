# Unified Boot Specification (UBS)

UBS defines the loader-independent contract between a boot environment and an operating-system kernel.

The specification is an architectural draft. It describes the intended responsibilities, guarantees, information model, lifecycle, compatibility expectations, and boundaries of the handoff. It deliberately does not define a binary layout, language bindings, numeric identifiers, or implementation procedures.

## Documentation

The architectural and normative direction of UBS is documented in [the UBS specification](../../docs/specifications/ubs.md).

## Scope

UBS is responsible for describing the initial system state and the resources made available to the kernel. Its scope includes the common handoff contract, architecture-specific entry requirements, memory and resource ownership, processor inventory, device and platform descriptions, boot artifacts, optional firmware-native data, security evidence, validation, and compatibility.

UBS is not a bootloader implementation, a kernel image format, a runtime driver API, or a replacement for the kernel's platform and device subsystems.

## Design boundary

The common UBS contract must remain independent of the bootloader, firmware environment, and processor architecture. Architecture-specific entry conditions belong to architecture bindings; platform-specific information may supplement the common model but must not redefine it.

Auren is an intended consumer of UBS. The specification is designed so that other kernels and boot environments can implement it independently.
