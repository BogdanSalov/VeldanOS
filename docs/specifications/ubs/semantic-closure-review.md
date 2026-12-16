# CHP Semantic Closure Review

**Status:** completed semantic consistency review  
**Scope:** normative semantic baseline for the Core Handoff Profile (CHP)  
**Non-goal:** this review does not define or freeze the binary ABI.

## 1. Result

The UBS semantic document set now defines a closed baseline suitable for deriving a binary ABI. The closure applies to logical meaning, mandatory objects, cardinalities, resource semantics, validation obligations, and architecture-entry contract boundaries. It does not claim that independent binary producers and consumers can interoperate yet.

The normative semantic sources are:

1. [Core Handoff Profile](core-handoff-profile.md) — baseline producer/consumer obligations and mandatory semantic content.
2. [CHP Mandatory Semantic Schema](chp-mandatory-semantic-schema.md) — mandatory logical objects, cardinalities, cross-object invariants, and failure outcomes.
3. [Handoff Data Model](handoff-data-model.md) — root, records, identity, references, criticality, snapshot, and validation semantics.
4. [Memory and Resource Model](memory-and-resource-model.md) — typed locations, ranges, inventory, ownership, access, lifetime, and reclamation.
5. [Processor and Execution Model](processor-and-execution-model.md) — boot processor identity, processor state dimensions, topology, and startup boundary.
6. [Device and Platform Model](device-and-platform-model.md) — device identity, topology, discovery, state, resources, facilities, and native descriptions.
7. [Artifacts and Boot Modules Model](artifacts-and-boot-modules-model.md) — artifact identity, representation, requiredness, dependencies, integrity, and lifetime.
8. [Security and Trust Model](security-and-trust-model.md) — scoped assertions, evidence, verification, trust, and security-profile semantics.
9. [Architecture Bindings](architecture-bindings.md) — architecture-specific entry-state semantics for x86_64, AArch64, and RISC-V64.

The implementation and quality reviews remain non-normative.

## 2. Findings resolved

### 2.1 Mandatory resource-description cardinality

The Core Handoff Profile and Mandatory Semantic Schema now agree: every conforming CHP handoff contains **one or more resource descriptions**. These descriptions account for resources required to preserve the kernel image, entry stack, handoff storage, active translation state, required artifacts, and every range offered as generally allocatable.

A description is not required for every metadata record. Multiple logical records may be backed by one resource. The minimum cardinality cannot be satisfied by a synthetic empty resource; every description identifies a real resource or a valid typed non-range locator.

### 2.2 Resource identity, addressing, and extent

The semantic rules distinguish resource identity from record identity and record multiplicity. Resource extents use typed locators and explicit address-space kinds. Physical, guest-physical, CPU-virtual, DMA/device, I/O-space, and handoff-relative locations are not interchangeable.

Memory and range-based extents use half-open intervals [base, end). Consumers use checked arithmetic. No implicit address conversion, allocation permission, or authority follows from a locator.

### 2.3 Inventory and overlapping ranges

Inventory scope and completeness are explicit. Partial inventories are valid, but omitted or unclassified physical ranges are unavailable for general allocation unless another identified trusted contract establishes their status. Conflicting overlaps are invalid; aliasing, containment, overlays, and sharing require explicit compatible relationships. Record order never resolves conflicts.

### 2.4 Ownership, access, and lifetime

Ownership, access rights, and lifetime are independent. The common ownership dispositions are producer-retained, transferred, shared, platform-managed, and unassigned. A producer cannot promise transfer or reclamation beyond its authority. Reclamation waits until every live object backed by an extent satisfies its release condition.

### 2.5 Processor semantics

Exactly one boot processor identity is mandatory and refers to the processor executing the canonical CHP consumer entry. Processor presence, discovery, online/running state, availability, capability, and startup readiness are independent. A complete processor inventory and secondary-processor startup facility are not baseline requirements.

### 2.6 Device and platform semantics

Device identity is namespaced and is not inferred from names or enumeration order. Topology is a typed graph with relationship-specific direction, cardinality, cycle, and missing-target semantics. Device description does not grant resource authority. Platform facilities are guaranteed only when their preconditions, authority, access, and lifetime are explicit. Native ACPI, Device Tree, and equivalent descriptions remain bounded, typed payloads with explicit resource semantics.

### 2.7 Artifact semantics

Exactly one kernel artifact descriptor is mandatory. Additional required artifacts are represented individually. Artifact identity, role, representation, requiredness, availability, backing resources, ownership, and lifetime are distinct. Integrity, authenticity, measurement, and policy acceptance are not interchangeable.

### 2.8 Security semantics

Security evidence is optional in baseline CHP unless a separately selected profile requires it. Absence of evidence is not success. Verification is scoped to an exact subject and byte/representation coverage. Digest, authenticity, trust-anchor selection, policy acceptance, Secure Boot, Measured Boot, attestation, and runtime enforcement remain distinct.

### 2.9 Architecture-entry semantics

The selected entry profile is mandatory and exact. It describes the state actually established at canonical consumer entry; the kernel must not infer it from loader identity, firmware type, or architecture alone. The architecture bindings define semantic obligations but defer exact register assignments, encodings, and machine-level ABI details to architecture ABI supplements.

### 2.10 Document status and cross-references

The normative semantic documents now state which decisions are closed and which details are intentionally deferred to ABI work. The obsolete recommendation to create a Memory and Resource Model has been removed. Reviews and indexes distinguish a normative semantic baseline from a not-yet-frozen binary interoperability standard.

## 3. Decisions intentionally deferred to ABI work

The following are not open semantic questions; they are concrete encoding or conformance tasks:

- root and record-header byte layouts, primitive widths, byte order, alignment, padding, and canonical serialization;
- numeric record, profile, architecture-entry, state, and extension identifiers;
- canonical binary reference, address-space, and typed-locator encodings;
- exact field layouts and variable-length payload framing;
- finite limits for handoff size, records, counts, strings, references, and nesting;
- canonical numeric error codes and version-compatibility algorithms;
- exact architecture register assignments, clobbers, stack conventions, machine-state encodings, and root-passing registers;
- extension namespace governance and optional capability-profile wire definitions;
- positive/negative conformance vectors and independent producer/consumer tests.

ABI design MUST preserve the semantic distinctions and invariants above. An encoding choice MUST NOT silently change ownership, permission, address-space meaning, resource lifetime, requiredness, or failure behavior.

## 4. Baseline non-requirements

The baseline does not require Secure Boot, Measured Boot, complete device or processor inventories, ACPI/DTB presence, firmware runtime services, a console or framebuffer, timers, SMP startup, or full platform enumeration. Such facilities may be described when available or required by a separately selected profile.

## 5. Readiness decision

**Decision: proceed to binary ABI design. Do not yet declare ABI frozen or binary interoperability achieved.**

The semantic baseline is sufficiently closed to define a common wire format and architecture-specific entry ABI supplements. Any newly discovered semantic defect during ABI design must be recorded as an explicit change to the normative semantic documents and reviewed for compatibility; it must not be hidden as an encoding detail.