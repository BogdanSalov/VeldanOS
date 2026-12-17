# UBS Implementer Guide

**Status:** Non-normative implementation guide  
**Applies to:** Producers, consumers, and compatibility adapters implementing the Unified Boot Specification (UBS)  
**Authority:** The referenced normative UBS documents and the exact ABI/architecture revisions selected by an implementation take precedence over this guide.

This guide is a compact, end-to-end implementation checklist. It does not define a second ABI, relax a MUST/SHOULD requirement, or make optional information mandatory.

## 1. Establish the implementation contract first

Before writing code:

1. Select the role: **producer** (native loader, second-stage loader, firmware application, hypervisor, previous-kernel loader, or early source-protocol shim), **consumer** (kernel entry/parser), or both.
2. Select the exact UBS Core Handoff Profile (CHP), common ABI, architecture binding, entry-profile, and applicable security/profile revisions. Record those revisions in the project and reject unsupported revisions; never silently substitute a nearby revision.
3. Read the normative baseline as one contract:
   - [Core Handoff Profile](core-handoff-profile.md) and [CHP Mandatory Semantic Schema](chp-mandatory-semantic-schema.md) for mandatory content, cardinalities, producer/consumer duties, and failure behavior;
   - [Handoff Data Model](handoff-data-model.md), [Memory and Resource Model](memory-and-resource-model.md), [Processor and Execution Model](processor-and-execution-model.md), [Device and Platform Model](device-and-platform-model.md), [Artifacts and Boot Modules Model](artifacts-and-boot-modules-model.md), and [Security and Trust Model](security-and-trust-model.md) for the meaning of reported data;
   - [UBS Binary ABI Design](abi-design.md) for wire layouts and cross-record validation, plus the selected [Architecture Binding](architecture-bindings.md) and any architecture entry supplement for machine state and transfer mechanics.
4. Check the [ABI Closure Review](abi-closure-review.md) and architecture-specific reviews for unresolved freeze blockers. A design draft or implementation baseline is not automatically a frozen, independently interoperable ABI. Do not claim conformance beyond the exact revisions and profiles actually implemented and verified.

When documents disagree, do not invent a compromise: follow the specification's stated authority/precedence rules, record the conflict, and resolve it before claiming conformance.

## 2. Implement the producer

The producer's job is to construct a truthful, bounded snapshot of the machine state and resources at the handoff boundary, then establish the selected architecture entry contract.

### 2.1 Collect and normalize the required facts

Implement collection behind platform-specific code, then normalize into UBS semantic objects. At minimum, account for:

- **Boot context and provenance:** selected profile/revisions, boot mode, source and completeness of observations, and the scope of every claim.
- **Memory and resources:** complete required memory coverage; address-space identity and units; non-overflowing extents; resource identity, classification, ownership, access rights, sharing/relationships, cache attributes where required, and lifetime/reclamation conditions.
- **Processors and execution:** identify the boot processor unambiguously; report the required processor inventory/topology and capabilities; establish all initial execution guarantees required by the selected entry profile.
- **Devices and platform:** report required discovery/completeness and known device/resource relationships without claiming that an unenumerated device does not exist unless the relevant completeness contract supports that conclusion.
- **Artifacts:** describe the loaded kernel and every required artifact with the correct role, representation, memory segments, dependencies, integrity/provenance evidence, and resource/lifetime links.
- **Security and trust:** state the actual trust domain, verification result and scope, policy outcome, and evidence available. Do not label an artifact verified, measured, or authenticated without the required evidence.

Use the normative models for exact semantics and the CHP schema for what is mandatory. Optional records and facilities remain optional unless the selected profile explicitly requires them. In particular, a framebuffer or other display facility is not a universal prerequisite merely because a platform can provide one.

### 2.2 Preserve truth and authority

- Report only facts the producer can establish. Unknown, unavailable, incomplete, and not-applicable are not interchangeable; encode them exactly as the schema specifies.
- Never fabricate identifiers, topology, memory coverage, device discovery, security evidence, or firmware guarantees.
- Preserve source-protocol and platform ownership boundaries. A downstream shim may normalize only information it can actually obtain and retain.
- Do not expose host-private addresses or authority in a guest-scoped handoff. Use the address-space and trust-domain rules applicable to the selected environment.
- Keep every referenced object alive and accessible for the entire specified lifetime. Do not reclaim, overwrite, or repurpose handoff storage, kernel segments, stacks, page tables, modules, or other resources while they remain live.

### 2.3 Build and validate the handoff

1. Allocate a bounded metadata region and all payloads/resources with the required alignment, addressability, and lifetime.
2. Populate exactly the required root identity and mandatory CHP records with valid unique identities and correctly typed references.
3. Serialize using the ABI's explicit field widths, byte order, offsets, sizes, alignment, reserved-byte values, and padding rules. Never serialize native structs or native pointers as the wire format.
4. Check every addition, multiplication, range end, alignment, count, and reference for overflow and bounds before publishing the handoff.
5. Validate all cross-record invariants: cardinality, identity uniqueness, reference targets, memory coverage, resource overlap/alias relationships, ownership/access/lifetime compatibility, artifact dependencies and resource references, and entry-profile consistency.
6. Ensure the declared root extent and record inventory exactly match the serialized bytes. Zero reserved fields and required padding.
7. Establish the selected architecture entry state only after the handoff and all referenced resources are ready. Follow the architecture binding and supplement exactly; do not assume that setting a register alone establishes the required machine state.
8. Transfer control using the specified entry mechanism. After transfer, do not rely on firmware/source-protocol services unless the selected contract explicitly preserves them.

## 3. Implement the consumer

The consumer must treat all producer-supplied bytes and references as untrusted until validated.

### 3.1 Parse in bounded stages

1. Establish safe access to the minimum root header before reading it.
2. Validate magic/identity, supported ABI and profile/CHP/architecture/entry revisions, declared extent, alignment, and implementation limits.
3. Walk the record stream using checked arithmetic. Validate each header, size, alignment, padding, reserved field, count, and unique instance identity before accessing its payload.
4. Apply the exact unknown-type and unsupported-schema rules. Skip only what the ABI explicitly permits; reject unknown critical semantics and never guess a layout.
5. Decode fields explicitly according to the wire schema. Do not cast untrusted bytes to compiler-native structs or follow a reference before validating its target and bounds.
6. Resolve and validate all mandatory typed references and cross-record invariants before exposing the handoff to ordinary kernel subsystems.
7. Validate address spaces, resource extents, ownership, access rights, sharing, cache properties, and lifetimes before using, mapping, modifying, or reclaiming a resource.
8. Validate the selected entry-profile guarantees against the actual entry state and the contract's stated producer/platform authority. A reported observation alone is not proof of a continuing guarantee.
9. Fail closed on malformed mandatory data, unsupported critical features, contradictory claims, arithmetic overflow, or violated security/profile requirements. Do not continue with a partially trusted mandatory handoff.

### 3.2 Keep UBS at the boundary

After successful validation, translate UBS objects into the kernel's internal memory, processor, device, artifact, and security representations. Kernel subsystems should consume normalized kernel-owned structures, not depend on loader-specific protocols or repeatedly parse the raw handoff.

The kernel must honor the ownership and lifetime contract: retain resources that remain live, release only when the specified conditions are met, and never infer reclamation rights from an address or memory type alone.

## 4. Build compatibility adapters correctly

An adapter is a UBS **producer**. It converts an existing source boot contract into the canonical CHP contract; it is not permission to weaken CHP.

- Prefer a separate second-stage loader or an early kernel-linked shim when it can access all mandatory source information and establish the required entry state.
- Modify the upstream loader, firmware, hypervisor, or board port only when no downstream stage can obtain a mandatory fact, preserve its lifetime/authority, or establish the required machine state.
- Keep source-protocol parsing isolated from common UBS serialization and validation.
- Preserve distinctions between unavailable data and a negative observation. Never manufacture completeness to satisfy a mandatory field.
- If the source cannot meet a mandatory CHP guarantee, report the limitation honestly and do not claim that the resulting handoff conforms to that profile. Choose a supported alternative profile only when the specification defines one and its requirements are actually met.

## 5. Test and prove conformance

A successful build or one successful boot is not sufficient evidence of full conformance. Maintain a traceable matrix from each normative requirement to implementation code and tests. The repository's [UBS Conformance Traceability](conformance/README.md) provides the current machine-readable requirement-to-test index; validate its internal consistency with `python3 tools/ubs/validate_traceability.py`. This validator checks the index only and does not run producer/consumer conformance tests.

At minimum, test:

- exact layout, size, alignment, endianness, reserved bytes, and compile-time layout assertions;
- valid handoffs for every claimed profile and architecture;
- truncated headers/payloads, invalid sizes/offsets, overflow, misalignment, non-zero padding/reserved fields, count/extent mismatch, and duplicate IDs;
- missing/duplicate mandatory records, wrong-type or unresolved references, unsupported revisions, unknown critical and non-critical records;
- incomplete memory coverage, invalid address spaces, unexplained overlaps, illegal ownership/access/lifetime combinations, and premature reclamation;
- malformed artifact segments, dependencies, integrity claims, and resource-release references;
- processor identity/topology errors and entry-state violations;
- guest/host isolation, security-policy failures, and provenance/completeness edge cases;
- firmware exit/transition behavior and post-handoff independence from services not guaranteed by the selected profile.

Use language-neutral positive and negative golden fixtures. Run the same fixtures against producer and consumer implementations; where interoperability is claimed, verify independent implementations rather than only shared code. Test on real hardware or a faithful emulator for each claimed platform/profile and retain reproducible logs.

## 6. Release checklist

An implementation may claim only the scope it can demonstrate. Before release, confirm all applicable items:

- [ ] Exact normative document, ABI, CHP, architecture-binding, entry-profile, and security/profile revisions are pinned.
- [ ] Every mandatory producer input is sourced, represented, and validated; no mandatory fact is fabricated.
- [ ] The complete required record set, layouts, references, and cross-record invariants are implemented.
- [ ] Root/record parsing or serialization is bounded, overflow-safe, and independent of native compiler layout.
- [ ] Architecture entry state and transfer sequence meet the selected binding on the claimed target.
- [ ] Resource ownership, access, sharing, and lifetime are enforced through and after handoff.
- [ ] Unknown/unsupported data and all malformed mandatory inputs follow the specified deterministic failure rules.
- [ ] Positive and negative conformance fixtures pass; claimed interoperability is demonstrated independently.
- [ ] Supported source loaders, firmware, hypervisors, boards, architectures, and profiles are explicitly listed.
- [ ] Known limitations and unimplemented optional capabilities are documented without overstating conformance.

## 7. Normative references

This guide is non-normative. The authoritative implementation requirements are in the [UBS specification index](README.md), especially the Core Handoff Profile, CHP Mandatory Semantic Schema, all applicable semantic models, ABI design, architecture bindings, architecture entry supplements, and their current reviews. Implementers must consult those documents for exact field definitions, enumerations, cardinalities, algorithms, and failure semantics; this guide intentionally does not duplicate them.
