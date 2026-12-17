# Unified Boot Specification (UBS)

UBS defines the loader-independent contract between a boot environment and an operating-system kernel.

The specification defines a normative semantic contract for the Core Handoff Profile (CHP), together with a candidate common wire ABI and architecture entry contracts. The semantic baseline is closed for CHP; the binary ABI design is draft 0.6 and is not frozen. Independent interoperability still requires registry governance, exhaustive architecture review, machine-readable schemas, conformance fixtures, parser validation, and independent producer/consumer testing. See the [ABI Closure Review](../../docs/specifications/ubs/abi-closure-review.md) for the exact status and remaining blockers.

## Documentation

Implementers should start with the [UBS Implementer Guide](../../docs/specifications/ubs/implementation-guide.md), then follow its normative references. The guide is non-normative and does not replace the specification.

The architectural and normative direction of UBS is documented in [the UBS specification](../../docs/specifications/ubs.md), with the semantic closure decision in the [CHP Semantic Closure Review](../../docs/specifications/ubs/semantic-closure-review.md).

## Scope

UBS is responsible for describing the initial system state and the resources made available to the kernel. Its scope includes the common handoff contract, architecture-specific entry requirements, memory and resource ownership, processor inventory, device and platform descriptions, boot artifacts, optional firmware-native data, security evidence, validation, and compatibility.

UBS is not a bootloader implementation, a kernel image format, a runtime driver API, or a replacement for the kernel's platform and device subsystems.

A UBS producer may be implemented in a native loader, a second-stage loader, a UEFI application/kernel stub, or a kernel-linked early entry shim. A kernel-linked shim must execute under the source protocol before the canonical CHP consumer; it is part of the producer side of the handoff, not a post-entry parser. Upstream loader changes are required only when the shim cannot obtain mandatory inputs or establish the required entry state. See the [adapter compatibility review](../../docs/specifications/ubs/implementation-and-compatibility-review.md) and [specification quality review](../../docs/specifications/ubs/specification-quality-review.md).

## Design boundary

The common UBS contract must remain independent of the bootloader, firmware environment, and processor architecture. Architecture-specific entry conditions belong to architecture bindings; platform-specific information may supplement the common model but must not redefine it.

Auren is an intended consumer of UBS. The specification is designed so that other kernels and boot environments can implement it independently.


The exact mandatory semantic objects expected by the kernel are specified in [CHP Mandatory Semantic Schema](../../docs/specifications/ubs/chp-mandatory-semantic-schema.md).