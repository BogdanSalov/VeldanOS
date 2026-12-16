# UBS Specifications

This directory contains the design documents that elaborate the [Unified Boot Specification](../ubs.md).

## Documents

- [CHP Mandatory Semantic Schema](chp-mandatory-semantic-schema.md) — exact mandatory CHP logical schemas, cardinalities, invariants, and failure behavior.
- [Core Handoff Profile](core-handoff-profile.md) — minimum mandatory loader-to-kernel handoff semantics, producer/consumer obligations, validation, resource accounting, and baseline conformance.
- [Architecture Bindings](architecture-bindings.md) — architecture-specific entry contracts for x86_64, AArch64, and RISC-V64, including privilege state, translation, interrupts, coherency, and processor startup boundaries.
- [Handoff Data Model](handoff-data-model.md) — logical organization of the handoff root, typed records, references, criticality, provenance, snapshot consistency, and validation.
- [Memory and Resource Model](memory-and-resource-model.md) — physical memory inventory, resource identity and extent, ownership, access rights, sharing, lifetime, reclamation, boot allocations, and non-memory resources.
- [Processor and Execution Model](processor-and-execution-model.md) — processor identity and inventory, topology, boot-processor correlation, initial execution guarantees, secondary-processor readiness and startup contracts, and per-processor capabilities.
- [Device and Platform Model](device-and-platform-model.md) — device identity and topology, discovery completeness, configuration and operational state, resource associations, platform facilities, native descriptions, and boot-model independence.
- [Security and Trust Model](security-and-trust-model.md) — trust domains, producer authority, artifact verification, Secure Boot and Measured Boot semantics, handoff integrity, policy outcomes, and platform security evidence.
- [Artifacts and Boot Modules Model](artifacts-and-boot-modules-model.md) — artifact identity and roles, payload representations, kernel images, modules, initial filesystems, configuration, dependencies, integrity, ownership, lifetime, and compatibility.

- [Specification Quality and Feasibility Review](specification-quality-review.md) — cross-document consistency findings, adapter-only compatibility boundaries, loader-change criteria, and normative-publication requirements.
- [Implementation and Compatibility Review](implementation-and-compatibility-review.md) — feasibility assessment, compatibility paths for existing boot protocols, minimal conformance structure, implementation roadmap, and unresolved ABI blockers.

## Design status

These documents are design proposals until explicitly promoted to a normative specification. They do not define a frozen binary ABI unless stated otherwise.
