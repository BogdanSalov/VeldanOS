# UBS Specifications

This directory contains the normative semantic documents, ABI design work, and engineering reviews for the [Unified Boot Specification](../ubs.md).

## Semantic specification

- [CHP Semantic Closure Review](semantic-closure-review.md) — final cross-document semantic reconciliation and readiness decision to proceed to ABI design.
- [CHP Mandatory Semantic Schema](chp-mandatory-semantic-schema.md) — exact mandatory CHP logical schemas, cardinalities, invariants, and failure behavior.
- [Core Handoff Profile](core-handoff-profile.md) — minimum mandatory loader-to-kernel handoff semantics, producer/consumer obligations, validation, resource accounting, and baseline conformance.
- [Architecture Bindings](architecture-bindings.md) — architecture-specific entry contracts for x86_64, AArch64, and RISC-V64.
- [Handoff Data Model](handoff-data-model.md) — logical organization of the handoff root, typed records, references, criticality, provenance, snapshot consistency, and validation.
- [Memory and Resource Model](memory-and-resource-model.md) — physical memory inventory, resource identity and extent, ownership, access rights, sharing, lifetime, reclamation, boot allocations, and non-memory resources.
- [Processor and Execution Model](processor-and-execution-model.md) — processor identity and inventory, topology, boot-processor correlation, initial execution guarantees, secondary-processor readiness and startup contracts, and per-processor capabilities.
- [Device and Platform Model](device-and-platform-model.md) — device identity and topology, discovery completeness, configuration and operational state, resource associations, platform facilities, native descriptions, and boot-model independence.
- [Security and Trust Model](security-and-trust-model.md) — trust domains, producer authority, artifact verification, Secure Boot and Measured Boot semantics, handoff integrity, policy outcomes, and platform security evidence.
- [Artifacts and Boot Modules Model](artifacts-and-boot-modules-model.md) — artifact identity and roles, payload representations, kernel images, modules, initial filesystems, configuration, dependencies, integrity, ownership, lifetime, and compatibility.

## ABI design

- [UBS Binary ABI Design](abi-design.md) — initial proposal for the common wire format, root and record framing, references, parser limits, core record taxonomy, architecture entry-register convention, and the candidate field-level Resource Description Record (RDR), Memory/Resource Inventory Descriptor (MRID), Kernel Artifact Descriptor (KAD), and Required Artifact Descriptor (RAD) schemas. This is a design draft, not a frozen ABI. Field-level wire schemas for Boot Context, Entry Profile Descriptor, and Boot Processor Identity are still outstanding; the ABI document records this closure gap explicitly.

## Reviews

- [Specification Quality and Feasibility Review](specification-quality-review.md) — cross-document consistency findings, adapter-only compatibility boundaries, loader-change criteria, and normative-publication requirements.
- [Implementation and Compatibility Review](implementation-and-compatibility-review.md) — feasibility assessment, compatibility paths for existing boot protocols, minimal conformance structure, implementation roadmap, and remaining ABI blockers.

## Design status

The Core Handoff Profile and CHP Mandatory Semantic Schema define the normative semantic baseline for CHP. The completed [CHP Semantic Closure Review](semantic-closure-review.md) records the final cross-document reconciliation and readiness decision. The referenced model documents define normative requirements for the concepts they govern, including optional data when present.

The binary ABI is being designed separately. The current ABI design draft proposes framing, encoding rules, and initial field-level core-record schemas for RDR, MRID, KAD, and RAD, but does not freeze the wire contract. Numeric identifiers, payload layouts, parser limits, and exact architecture register/state conventions remain subject to review and independent interoperability testing.
