# CHP Mandatory Semantic Schema

**Status:** Normative semantic supplement to the UBS Core Handoff Profile  
**CHP revision:** 1.0 (candidate semantic revision; must match the Core Handoff Profile revision)  
**Scope:** Exact logical content, cardinality, field semantics, and validation obligations for a conforming Core Handoff Profile (CHP) handoff  
**ABI status:** This document does not define serialization, numeric record tags, field widths, offsets, or register assignments.

## 1. Conformance language and precedence

The key words **MUST**, **MUST NOT**, **REQUIRED**, **SHOULD**, and **MAY** are normative.

This document closes the semantic requirements left open by the general UBS models. It is normative for CHP. The general model documents define the broader vocabulary and optional capabilities; this document selects the mandatory CHP subset. If a general model permits alternatives, this supplement selects one where necessary for CHP. It does not freeze a binary ABI.

A producer conforms only when the complete producer-to-consumer path satisfies these requirements at the instant control enters the CHP consumer. A compatibility adapter is part of that producer path. A consumer MUST reject a handoff that cannot be interpreted safely; it MUST NOT repair missing mandatory facts by guessing.

## 2. Mandatory logical objects

A CHP handoff MUST contain the following logical objects. A logical object may be encoded as a record, root field, or ABI-defined composite, but it MUST have the stated semantics and cardinality.

| ID | Logical object | Cardinality | Normative purpose |
|---|---|---:|---|
| CHP-SCH-001 | Handoff root | Exactly 1 | Identifies UBS and CHP revisions, architecture binding, entry profile, bounded handoff extent, and record inventory/framing. |
| CHP-SCH-002 | Boot context | Exactly 1 | Describes the execution environment and source/boot context. |
| CHP-SCH-003 | Entry profile descriptor | Exactly 1 | Identifies the architecture-specific entry contract actually satisfied. |
| CHP-SCH-004 | Boot processor identity | Exactly 1 | Identifies the processor executing the CHP consumer entry. |
| CHP-SCH-005 | Memory/resource inventory descriptor | Exactly 1 | Declares inventory address-space scope and completeness. |
| CHP-SCH-006 | Required resource descriptions | One or more | Accounts for every resource necessary to preserve the kernel, handoff, entry stack, active translation state, and required artifacts; also every range offered as allocatable. |
| CHP-SCH-007 | Kernel artifact descriptor | Exactly 1 | Describes the loaded kernel image and correlates its occupied extents to resource descriptions. |
| CHP-SCH-008 | Required artifact descriptors | Zero or more | Describes each additional artifact required by the selected boot contract or declared necessary for initial kernel operation. |

The root MUST identify the selected CHP revision and the exact architecture binding and entry profile. The entry profile MUST NOT be inferred from the loader name, firmware type, or architecture alone.

The required set does **not** include a complete processor inventory, device inventory, ACPI/DT inventory, security-evidence inventory, secondary-processor startup facility, timer, console, or firmware runtime service. Those are optional or separately profiled capabilities.

## 3. CHP-SCH-002 — Boot context

The boot-context object MUST provide these semantic fields:

1. **Execution architecture:** one of the architecture bindings supported by the selected CHP revision.
2. **Execution environment:** bare-metal, guest/virtual-machine, or another explicitly defined environment class. If the producer cannot determine the class, it MUST use the permitted unknown state; a profile that requires the distinction may then reject it.
3. **Boot path class:** direct/native, firmware-mediated, chainloaded, hypervisor-mediated, kernel-to-kernel, fixed-layout/embedded, or a defined extension value.
4. **Source protocol identity:** protocol and revision when known; otherwise explicitly unknown or not applicable. This is provenance, not a trust assertion.
5. **Producer identity/provenance:** the producer class and source from which reported facts were obtained, to the extent known. This field does not authenticate the producer.
6. **Inventory and observation scope:** references to completeness declarations for inventories supplied by this handoff.

The boot context MUST NOT require a globally unique machine identifier, serial number, or privacy-sensitive hardware identity. Omission of optional platform identity MUST NOT invalidate CHP.

## 4. CHP-SCH-003 — Entry profile descriptor

The entry-profile object MUST identify one exact architecture-binding profile and revision. It MUST declare that the producer has established, at the consumer entry boundary:

- current privilege/exception level and required execution mode;
- entry address and instruction-state requirements;
- stack validity, alignment, ownership, and lifetime;
- address-translation regime, active address-space context, and required mappings;
- physical-address interpretation and applicable address-width constraints;
- cache state, data/instruction coherency, and required synchronization;
- interrupt and exception mask/state guarantees, including event classes that remain possible;
- required handoff-root passing mechanism;
- validity or permitted state of architecturally relevant control and extension state;
- any architecture-specific requirements needed before the consumer can safely execute its first instruction sequence.

The entry descriptor MUST refer to a profile defined by the applicable architecture binding. A producer MUST NOT claim a generic “interrupts disabled” or “MMU enabled/disabled” guarantee without satisfying the exact architecture-specific definition.

The actual machine state at entry MUST satisfy the descriptor. A descriptive record cannot compensate for an unsatisfied entry precondition. Exact registers and encodings belong to the architecture ABI supplement.

## 5. CHP-SCH-004 — Boot processor identity

The boot-processor identity MUST contain:

- the hardware or virtual processor identifier in a namespace defined by the architecture binding;
- the identifier namespace and its scope;
- sufficient information to distinguish the executing processor from any other processor identity in the same handoff.

The identifier MUST NOT be treated as a dense zero-based index unless the architecture binding explicitly guarantees that property.

If a processor inventory is supplied, exactly one processor entry MUST match the boot-processor identity. If no inventory is supplied, the identity remains mandatory and MUST be independently interpretable using the architecture binding. A boot-processor identity does not assert that any secondary processor exists or is startable.

## 6. CHP-SCH-005 — Memory/resource inventory descriptor

The inventory descriptor MUST define:

1. **Address-space scope:** the address space to which each inventory range belongs. Host-physical, guest-physical, CPU-virtual, device/DMA, I/O, and handoff-relative spaces MUST remain distinct.
2. **Coverage/completeness:** complete for a precisely stated scope, partial for a stated scope, or unknown. “Complete” MUST name the domain for which it is complete; it MUST NOT mean complete machine inventory unless that is actually guaranteed.
3. **Classification policy:** the semantic classification vocabulary used for memory and non-memory resources.
4. **Unreported-range policy:** unreported or unclassified physical ranges are unavailable for general allocation unless another explicitly identified trusted contract establishes their status.
5. **Provenance:** the source or derivation of the inventory to the extent known.

A partial inventory is conforming. It MUST fully describe every range it offers as generally allocatable and every resource needed to preserve the handoff and continue initial kernel execution. It MUST NOT imply that omitted ranges are free, RAM, accessible, or owned by the kernel.

## 7. CHP-SCH-006 — Resource descriptions

At least one resource description MUST be present in every conforming CHP handoff. A single resource description MAY cover one bounded resource containing multiple logical objects, and multiple metadata records MAY refer to the same backing resource by identity. The minimum cardinality MUST NOT be satisfied by a synthetic or empty resource: each description MUST identify a real resource or a valid typed non-range resource locator. The producer MUST describe every resource required by the mandatory guarantees and every range it offers as generally allocatable.

Every resource extent needed to satisfy a mandatory CHP guarantee MUST be described. This includes, when present or used:

- all occupied extents of the loaded kernel image;
- the active entry stack and any stack whose use continues after transfer;
- the handoff root, record storage, and referenced handoff data;
- active translation tables and other entry-state structures required to remain valid;
- producer-provided exception vector tables and early handler code required until the kernel installs and activates its own exception handling;
- all required artifact payloads and their backing storage;
- reservations and non-RAM ranges whose omission could make a range offered as allocatable unsafe.

A resource description satisfying a mandatory requirement MUST include all of the following:

| Property | Required meaning |
|---|---|
| Identity | Unique within the handoff; never inferred from record order or address. |
| Resource kind | Memory, MMIO/device memory, I/O space, interrupt resource, DMA constraint/window, or a defined platform-specific kind. |
| Extent/locator | Bounded extent in a named address space, or a typed non-range locator where a range is inapplicable. |
| Ownership disposition | Producer-retained, transferred, shared, platform-managed, or unassigned, with any transition condition made explicit. |
| Access rights | Explicit rights applicable to the consumer, independently of ownership. |
| Lifetime/reclamation | A defined event or permanent/external management rule. |
| Classification and attributes | Required to decide whether the resource may be used for the stated purpose; unknown values remain explicit. |

For memory extents, the semantic range convention MUST be half-open: [base, end). The ABI MUST encode this convention unambiguously. Length/end calculations MUST be checked for overflow.

A range MAY be offered as generally allocatable only when its address space, memory classification, full extent, ownership transfer, access rights, and lifetime jointly guarantee that the kernel may allocate it. “Usable RAM” alone is insufficient.

The producer MUST account for every byte range it allocated, occupies, references, or retains for mandatory handoff objects. One resource extent MAY back multiple metadata records; one metadata record MUST NOT be mistaken for a separate physical allocation unless its resource description says so.

Overlaps MUST be explicitly compatible through defined aliasing, containment, or sharing semantics. Otherwise the producer MUST reject the handoff or correct the inventory. Record order and “last record wins” MUST NOT resolve overlaps.

## 8. CHP-SCH-007 — Kernel artifact descriptor

The kernel artifact descriptor MUST contain:

- role = kernel image;
- content format or an explicit opaque-format designation;
- loaded representation: contiguous, segmented, or another defined representation;
- the complete set of loaded/occupied extents, correlated to resource identities;
- entry-point identity or an unambiguous correlation to the actual CHP consumer entry;
- ownership and lifetime of any source/staging copy that remains present;
- integrity metadata status: evidence supplied, no evidence supplied, or unavailable. A digest, if present, MUST identify its algorithm and exact covered bytes.

The descriptor MUST distinguish the executable image's loaded extents from a retained source file or compressed staging buffer. It MUST NOT infer physical contiguity from a logical image or a single base address unless the representation guarantees contiguity.

A kernel name, path, version string, digest, or producer assertion MUST NOT by itself be treated as proof of authenticity. Authenticity is governed by the security model and an applicable security profile.

## 9. CHP-SCH-008 — Required artifact descriptors

Each additional artifact required for initial kernel operation MUST have exactly one logical descriptor. The descriptor MUST identify:

- artifact role and whether it is required;
- content format or opaque status;
- payload representation and bounded payload extent(s), or an explicit non-memory locator;
- associated resource identities;
- ownership, access, and lifetime;
- dependencies or ordering constraints that affect consumption;
- integrity/authenticity evidence status without converting absence into success.

If no additional artifact is required, the set is explicitly empty. An absent artifact descriptor MUST NOT be interpreted as an empty artifact.

Optional artifacts MAY be omitted. If present, they MUST be well-framed and follow the applicable artifact schema. Unknown optional artifacts may be ignored only when their criticality and framing permit safe skipping.

## 10. Cross-object invariants

The following invariants are mandatory:

- **CHP-SCH-010:** Every mandatory reference resolves to an object of the permitted type and within its declared bounds and address space.
- **CHP-SCH-011:** The kernel artifact's occupied extents and all mandatory artifact payload extents resolve to resource descriptions.
- **CHP-SCH-012:** The active stack, handoff storage, and active translation structures remain accessible for every interval required by the entry contract and declared lifetime.
- **CHP-SCH-013:** No range offered as allocatable overlaps an incompatible occupied, reserved, producer-retained, platform-managed, or otherwise unavailable resource.
- **CHP-SCH-014:** The boot-processor identity matches the actual executing processor at consumer entry.
- **CHP-SCH-015:** The selected entry profile matches the actual architecture state at consumer entry.
- **CHP-SCH-016:** The root, mandatory records, and mandatory referenced data remain immutable/readable for their declared lifetime.
- **CHP-SCH-017:** Unknown, unavailable, not-applicable, and partial states are never encoded as plausible known values.
- **CHP-SCH-018:** No claim of authenticity, measurement, or trust is inferred from the presence or absence of ordinary boot-context or artifact metadata.

## 11. Optional model families

The following model families are not required by baseline CHP:

- full processor inventory, topology, cache/locality data, and secondary-processor startup contracts;
- device inventory, device graph, bus topology, and operational state;
- platform facilities such as timers, interrupt controllers, consoles, DMA/IOMMU, power/reset, and storage/network discovery;
- native firmware data such as ACPI tables and Device Tree blobs;
- security evidence, Secure Boot state, measured-boot event logs, signatures, certificates, and attestation;
- debug symbols, diagnostics, recovery images, and optional boot modules.

When any optional model is included, it MUST obey its model-specific semantics, reference and resource rules, provenance, completeness, and criticality. A producer MUST NOT advertise a facility as guaranteed merely because it was discovered or described.

## 12. Validation order and required failure outcomes

A consumer MUST preserve this dependency order:

1. establish safe access to the root under the architecture entry ABI;
2. validate root identity, revision, alignment, extent, and framing;
3. validate mandatory profile identities and compatibility;
4. validate record framing, count/size bounds, and criticality;
5. validate references and address-space interpretation before dereferencing targets;
6. validate mandatory object cardinality and required fields;
7. validate resource extents, arithmetic, overlaps, ownership, access, and lifetime;
8. validate the actual processor entry state against the selected architecture profile;
9. only then adopt memory, map devices, reclaim resources, or rely on optional facilities.

The ABI supplement MUST define finite parser/resource limits and canonical encodings. Until it does, no implementation can claim binary interoperability solely from this semantic document.

| Failure | Required outcome |
|---|---|
| Invalid/inaccessible root or unsupported mandatory revision/profile | Reject handoff. |
| Missing/duplicate mandatory logical object | Reject handoff. |
| Missing mandatory field or invalid state for a required field | Reject handoff. |
| Invalid reference, overflow, out-of-bounds extent, or address-space mismatch | Reject handoff. |
| Contradictory mandatory ownership/access/lifetime or unsafe overlap | Reject handoff. |
| Actual entry state does not satisfy selected entry profile | Reject handoff. |
| Unknown critical record/profile requirement | Reject handoff. |
| Malformed optional non-critical record safely isolated from mandatory invariants | Discard that record; continue. |
| Unknown optional non-critical record with valid framing | Ignore it. |
| Partial inventory with every allocatable range fully classified | Accept as partial; unreported ranges remain unavailable. |
| Optional capability absent | Producer may conform; kernel may independently decline boot if it requires that capability. |

A consumer MAY reject a semantically conforming CHP handoff because its own kernel build requires an optional capability. Such rejection MUST NOT be reported as producer non-conformance unless a mandatory CHP requirement was violated.

## 13. Requirement traceability

| Requirement family | Governing model |
|---|---|
| CHP-SCH-001, 010, 016, 017 | Handoff Data Model |
| CHP-SCH-005, 006, 011–013 | Memory and Resource Model |
| CHP-SCH-003, 014, 015 | Architecture Bindings; Processor and Execution Model |
| CHP-SCH-007, 008, 011 | Artifacts and Boot Modules Model |
| Optional processor/device/facility semantics | Processor and Execution; Device and Platform Models |
| Optional trust and evidence semantics | Security and Trust Model |

## 14. Explicitly deferred ABI decisions

The semantic requirements above do not define:
- numeric record tags, root magic, or profile numeric identifiers;
- byte order, integer widths, packing, alignment, offsets, or padding;
- exact record header and root layouts;
- pointer/reference wire representation;
- string encoding and variable-length encoding;
- finite maximum sizes/counts and canonical error codes;
- exact architecture register assignments and machine encodings;
- signatures, digest wire formats, certificate containers, or measured-boot log encoding.

These are ABI tasks. They MUST preserve the semantics and invariants in this document; they MUST NOT weaken them silently.
