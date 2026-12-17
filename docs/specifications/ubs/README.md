# UBS Specifications

This directory contains the normative semantic documents, ABI design work, and engineering reviews for the [Unified Boot Specification](../ubs.md).

## Implementer documentation

- [UBS Implementer Guide](implementation-guide.md) — concise end-to-end checklist for producers, consumers, compatibility adapters, validation, testing, and conformance claims. Non-normative; normative documents take precedence.
- [UBS Conformance Traceability](conformance/README.md) — machine-readable mapping of stable normative requirements to verification cases, JSON Schema, and a traceability-integrity validator. Test mappings are not claims that tests have passed.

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

- [UBS Binary ABI Design](abi-design.md) — candidate common wire format, root/CHP revision identity, record framing, parser limits, all seven CHP core-record wire schemas (BCR, EPD, BPIR, MRID, RDR, KAD, RAD), resource ownership transitions, and x86_64/AArch64/RISC-V64 entry-state layouts. Design draft 0.6; not a frozen ABI.
- [x86_64 Entry ABI Supplement](x86_64-entry-abi.md) — exact x86_64 EPD block layout, entry-register contract, UEFI producer transition, and implementation conformance checklist (revision 0.5; mandatory TSS/LTR, normalized GDT, exact IDT gates, IST stacks, and FRED exclusion added).
- [x86_64 Entry ABI Review](x86_64-entry-abi-review.md) — Intel/AMD cross-review findings, CR4.MCE/#MC correction, PAT/MTRR and memory-encryption findings, mandatory TSS/LTR, exact GDT/IDT/IST rules, FRED exclusion, and remaining manual-verification work.
- [ABI Closure Review](abi-closure-review.md) — normative closure decisions, resolved ambiguities, remaining freeze blockers, and implementation/conformance exit criteria.

## Reviews

- [Specification Quality and Feasibility Review](specification-quality-review.md) — cross-document consistency findings, adapter-only compatibility boundaries, loader-change criteria, and normative-publication requirements.
- [Implementation and Compatibility Review](implementation-and-compatibility-review.md) — feasibility assessment, compatibility paths for existing boot protocols, minimal conformance structure, implementation roadmap, and remaining ABI blockers.

## Design status

The Core Handoff Profile and CHP Mandatory Semantic Schema define the normative semantic baseline for CHP. The completed [CHP Semantic Closure Review](semantic-closure-review.md) records the final cross-document reconciliation and readiness decision. The referenced model documents define normative requirements for the concepts they govern, including optional data when present.

The binary ABI is being designed separately. ABI design draft 0.6 contains candidate field-level layouts for all seven CHP core records, including architecture-specific entry-state blocks, early exception-vector requirements, resource ownership transitions, and root/CHP revision identity. The [ABI Closure Review](abi-closure-review.md) records additional normative closure rules and the remaining blockers. The wire contract is not frozen. Registry governance, architecture-manual review, machine-readable schemas, conformance fixtures, parser validation, and independent interoperability testing remain outstanding.
