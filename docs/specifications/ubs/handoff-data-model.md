# UBS Handoff Data Model

**Status:** Normative semantic model for CHP-referenced concepts; binary ABI deferred
**Scope:** Logical model of information transferred from a boot environment to a kernel  
**Parent specification:** [Unified Boot Specification](../ubs.md)  
**Normative status:** Not yet frozen; this document defines proposed semantics, not a binary ABI

## 1. Purpose

This document defines the logical data model of a UBS handoff. It answers what kinds of information exist, how that information is organized, how records relate to one another, and how a consumer determines whether the information is complete and safe to interpret.

It deliberately does not define byte offsets, field widths, structure packing, endianness, register assignments, or a serialized binary representation. Those belong to a later ABI specification and the applicable architecture bindings.

The central proposal is that a UBS handoff is a **typed, versioned, immutable snapshot composed of independently identifiable records and explicitly typed references**. A consumer interprets records according to their defined semantics rather than relying on their physical order or on producer-specific conventions.

## 2. Design principles

The model follows these principles:

1. **One logical root.** Every handoff has one root descriptor that identifies the handoff and describes the record set.
2. **Typed records.** Every record has a defined type and schema revision. Its meaning must not be inferred from its location or producer.
3. **Explicit references.** Relationships between records are represented by typed references, not by implicit adjacency or undocumented address conventions.
4. **Stable identity within a handoff.** Every record instance can be unambiguously referenced for the lifetime of that handoff.
5. **No ordering assumptions.** Unless a record type explicitly defines an order, consumers must not derive meaning from record order.
6. **Explicit criticality.** The model distinguishes information required to interpret the handoff from optional information that can safely be ignored.
7. **Explicit address spaces.** A location is meaningful only together with the address-space and access semantics that define it.
8. **Separation of description and authority.** Describing a resource does not itself grant permission to access, modify, or reclaim it.
9. **Snapshot consistency.** Records describe one coherent handoff state and do not change while the consumer validates or reads them.
10. **Extensibility without reinterpretation.** Extensions may add information but must not silently change the meaning of existing record types or fields.

## 3. Conceptual structure

A handoff consists of:

- a **Handoff Root**, which identifies the contract and the logical contents;
- a set of **Records**, each describing one defined subject or object;
- zero or more **References**, which connect records or identify external data ranges;
- optional **Extension Records**, which add explicitly namespaced information.

Conceptually:

```text
Handoff
└── Root
    ├── Contract identity and revision
    ├── Handoff-wide properties
    ├── Record inventory
    │   ├── System record
    │   ├── Memory records
    │   ├── Processor records
    │   ├── Device records
    │   ├── Resource records
    │   ├── Artifact records
    │   ├── Firmware-data records
    │   ├── Security-evidence records
    │   └── Extension records
    └── Cross-record references
```

This diagram describes logical relationships only. It does not require a contiguous table, a linked list, a tree-shaped serialization, or any particular in-memory layout.

### 3.1. Handoff Root

The root is the unique entry point known to the consumer at transfer of control. It must provide enough information to establish:

- that the data claims to be a UBS handoff;
- which core contract revision governs interpretation;
- the total logical extent or otherwise bounded inventory of the handoff;
- how the consumer can locate and enumerate records;
- which mandatory handoff-wide properties apply;
- which extensions or profiles are declared applicable.

The root must be independently bounds-checkable before the consumer follows any reference. A malformed root invalidates the handoff.

There must not be multiple competing roots or an implicit fallback root. An architecture binding defines how the root is made available at kernel entry.

### 3.2. Records

A record is a logical unit of information with a defined type and schema revision. Examples include a system description, a physical memory region, a processor, a device, a boot artifact, or a security measurement.

Each record has the following conceptual metadata:

- **Record type:** identifies the semantic category.
- **Schema revision:** identifies the version of that record's definition.
- **Instance identity:** uniquely identifies this record within the handoff.
- **Criticality:** states whether the record is required for correct interpretation or may be ignored when unknown.
- **Extent:** establishes the bounded amount of data belonging to the record.
- **References:** identifies any other records or external data on which interpretation depends.

This is a semantic checklist, not a prescribed field layout. The later ABI may encode some properties in a shared record header or in the root's inventory.

A record type definition must state its multiplicity, required fields, optional fields, valid references, validation rules, and behavior when unsupported.

### 3.3. References

A reference expresses a relationship that is meaningful to the record type. A reference must identify its target unambiguously and must state or imply a defined target category.

The model distinguishes at least:

- **Record reference:** points to another record in the same handoff.
- **Data reference:** identifies a bounded external data object or byte range.
- **Relationship reference:** expresses a semantic relationship, such as parent device, assigned resource, dependency, or associated artifact.

A reference is not automatically a permission. A reference to memory does not grant read or write access; the target's address-space, ownership, access, and lifetime rules remain authoritative.

A consumer must reject references that are out of bounds, unresolved when required, or incompatible with the reference type. A producer must not rely on record adjacency, record ordering, or undocumented numeric conventions to communicate relationships.

### 3.4. External data

Some information is naturally represented as a separately located byte range rather than embedded in a record. Examples include an initial filesystem image, firmware table, diagnostic payload, or a large configuration object.

Every such object must be represented by a record that describes at least its identity, content type, bounded extent, address-space meaning, ownership, access constraints, and lifetime. Integrity metadata may be associated where available.

The model does not assume that external data is physically contiguous unless its object definition explicitly guarantees contiguity. If an object is fragmented, the record type must define how its segments are represented and validated.

## 4. Record identity and multiplicity

Record identities are unique within one handoff and remain stable for the lifetime of that handoff. They are not required to remain stable across boots, firmware revisions, or different producers.

Identity must not be derived from record order, physical address, device enumeration order, or a human-readable name unless a record type explicitly defines such a value as its identity.

A record type definition must specify its multiplicity:

- **Singleton:** at most one instance is permitted.
- **Required singleton:** exactly one instance is required.
- **Repeatable:** zero or more instances may exist.
- **Conditionally required:** required when a defined condition applies.

For example, the system description is expected to be a required singleton. Memory-region, processor, device, artifact, and security-evidence records are naturally repeatable.

Duplicate singleton records are a structural or semantic error. Duplicate identities are always invalid. Where a type permits repeated records, the specification must define how consumers distinguish them and whether ordering has any meaning.

## 5. Record categories

The following categories form the proposed common UBS record taxonomy. They are semantic categories, not final numeric type identifiers. A category may eventually contain several distinct record types.

| Category | Purpose | Typical multiplicity |
|---|---|---|
| Handoff | Root identity and record inventory | Required singleton |
| System | Platform and selected boot context | Required singleton |
| Memory | Physical memory regions and memory properties | Repeatable |
| Processor | Processor identity, topology, and readiness | Repeatable |
| Device | Device identity, hierarchy, and state | Repeatable |
| Resource | Assigned or described platform resources | Repeatable |
| Artifact | Kernel-adjacent boot objects and supplied data | Repeatable |
| Firmware data | Native platform description payloads | Repeatable |
| Facility | Interrupt, timer, and other early platform facilities | Repeatable |
| Security | Verification and measurement evidence | Repeatable |
| Extension | Namespaced supplemental information | Repeatable |

The taxonomy must remain extensible. A future record type may be added without requiring every consumer to understand it, provided its criticality and compatibility rules permit safe skipping.

### 5.1. Handoff records

The handoff root is not an ordinary optional record. It defines the boundary and interpretation of the entire record set.

The root must declare the contract identity and revision and provide a bounded way to enumerate the records. The exact representation of the inventory is deferred to the ABI design.

### 5.2. System record

The system record describes the environment as presented to the kernel. It may include platform identity, boot mode or context, relevant platform characteristics, and the provenance or completeness of selected information.

Unknown values must remain distinguishable from valid zero or empty values. A record definition must not use a plausible default to represent information that the producer does not know.

### 5.3. Memory records

Memory records describe physical ranges and their classification, attributes, ownership, access constraints, and lifetime. Those properties are independent dimensions and must not be collapsed into one mutually exclusive type value.

The memory model will be specified separately. This document only establishes that memory regions are first-class records and that other records may refer to them where required.

### 5.4. Processor records

Processor records describe processing units, their topology, identity, availability, and known startup state. The processor that receives control is identified by the architecture binding and must be correlatable with the common processor inventory where the architecture supports that relationship.

The processor model will define the exact state vocabulary and topology semantics.

### 5.5. Device and resource records

Device records describe devices and their relationships. Resource records describe separately identifiable resources and their assignments, sharing, constraints, and ownership.

A device record may refer to multiple resource records. A resource may be shared by multiple devices only where the relevant resource and platform rules explicitly allow it.

A device's presence, discoverability, initialization, operational readiness, and permission to access it are distinct properties.

### 5.6. Artifact records

Artifact records describe supplied objects such as initial filesystem images, modules, configuration, firmware payloads, and diagnostics. They identify the content without treating a name or declared purpose as proof of authenticity.

Artifact content may be embedded in the handoff storage or located externally. Its location, ownership, and lifetime must be explicit.

### 5.7. Firmware-data records

Firmware-data records identify supplemental native data such as ACPI tables or Device Tree blobs. They must identify the format and bounded extent of the data.

Native data supplements the common model. It must not silently override normalized common records. If the two representations conflict, the applicable specification must define whether the handoff is invalid or which representation is authoritative for the affected property.

### 5.8. Facility records

Facility records describe early platform facilities such as interrupt controllers, timer sources, or other facilities relevant to kernel startup. They describe existence, configuration state, resources, and constraints, not a universal runtime programming API.

### 5.9. Security records

Security records carry claims and evidence about image verification, measurements, authorities, and the chain of boot components. They must distinguish an assertion from evidence that can be independently evaluated.

Absence of a security record must never imply successful verification.

### 5.10. Extension records

Extension records provide information outside the common taxonomy. Every extension must have a globally unambiguous namespace or authority, a defined schema revision, applicability rules, criticality, and compatibility behavior.

An extension must not redefine a core record or attach new meaning to an existing core field.

## 6. Required, optional, and conditional information

The model distinguishes three levels of presence:

- **Required:** must be present for every handoff conforming to the selected core requirements.
- **Conditional:** must be present when a documented condition applies.
- **Optional:** may be present and may be absent without invalidating the handoff.

Criticality is distinct from presence. A record can be optional but critical if present: a consumer that encounters it must understand it to interpret the handoff safely, even though the record itself is not required to exist.

Unknown records may be skipped only when they are explicitly non-critical and their presence cannot alter the interpretation of known records. Unknown critical records require rejection of the handoff.

A producer must not mark information optional merely because it is difficult to obtain when another part of the contract depends on it.

The core specification and each conformance profile must define which record types are required or conditionally required. Individual record definitions must specify their own field-level requirements.

## 7. Address and location semantics

The handoff model must not use an unqualified integer or opaque location value where an address-space distinction matters.

A data location must be interpretable as one of the address-space kinds defined by the ABI and applicable binding. At minimum, the design must distinguish:

- physical CPU address;
- virtual CPU address;
- offset relative to the handoff root or a defined data object;
- device-visible or DMA address;
- opaque platform-defined location.

Not every address-space kind is valid for every record type. A record definition must specify which kinds it permits.

A consumer must never assume that a CPU physical address is also a DMA address, that a virtual address is mapped in the consumer's current address space, or that an offset is an absolute address.

The later ABI must define address width, overflow handling, alignment, and the exact interpretation of every location-bearing field.

## 8. Provenance and information quality

Where provenance affects interpretation, records should identify how information was obtained. Relevant sources may include firmware, hardware discovery, a preceding loader, a hypervisor, a platform description, or a producer-derived normalization.

The model should distinguish at least these information conditions where applicable:

- known and reported;
- unknown to the producer;
- unsupported by the producer;
- unavailable or inaccessible;
- intentionally omitted;
- derived or normalized from another source.

These conditions must not be encoded through guessed values.

Provenance describes the origin of information; it does not establish that the information is trustworthy. Trust and integrity are handled by the security model.

A producer should also indicate completeness where a record describes an inventory that may be partial. For example, a device list must not be interpreted as exhaustive unless its completeness is explicitly guaranteed.

## 9. Snapshot consistency and mutability

All records in a handoff describe one logical snapshot at the transfer boundary. The producer must finish constructing the snapshot before transferring control and must not mutate it while the consumer validates or reads it.

The consumer must treat handoff metadata as immutable. If the consumer needs to normalize or modify the information, it should create its own representation rather than modifying producer-owned data in place.

The snapshot guarantee does not imply that hardware stops changing. It means only that the handoff data itself is stable and describes the producer's observations and guarantees at the defined boundary. Dynamic hardware state may change immediately after transfer and must be described accordingly.

The producer must ensure that all records and referenced data remain readable for their declared lifetime. The lifetime and reclamation model is specified separately and applies to both record storage and external data.

## 10. Validation model

Validation is staged so that a consumer never has to trust an unvalidated reference in order to validate the handoff.

### 10.1. Stage 1: Root validation

The consumer validates the root's identity, revision, bounded extent, and minimum structural properties. It must not follow references before their containing structures are known to be in bounds.

### 10.2. Stage 2: Inventory validation

The consumer validates the record inventory, including record boundaries, record identities, schema revisions, multiplicity constraints, and criticality metadata.

### 10.3. Stage 3: Reference validation

The consumer validates references for bounds, target existence, target type, and applicable relationship constraints. Required references must resolve.

### 10.4. Stage 4: Semantic validation

The consumer validates cross-record invariants, including consistency between memory descriptions and referenced data, device-resource assignments, processor topology, artifact extents, and any required platform relationships.

### 10.5. Stage 5: Capability and compatibility validation

The consumer determines whether it supports the core revision, encountered critical record types, required extensions, and selected conformance requirements.

A failure at any stage must prevent the consumer from relying on the invalid information. The kernel may report a diagnostic and halt or use a separately specified safe fallback, but it must not guess missing addresses, ownership, or processor state.

## 11. Unknown records and forward compatibility

A consumer must be able to skip an unknown non-critical record using only the common record framing rules. It must not need to understand the record's payload to find the next record.

An unknown critical record must cause rejection because the consumer cannot establish that ignoring it is safe.

A known record with an unsupported schema revision is handled according to that record type's compatibility declaration. The consumer must not assume that a newer schema is backward-compatible unless the specification explicitly guarantees it.

Producers must not use an existing type identifier with a different meaning. Private or experimental records must use an allocated extension namespace and must not collide with standardized identifiers.

## 12. Canonical representation and normalization

UBS defines semantics, not a requirement that the producer preserve the original firmware representation.

Where a producer can provide a normalized common record without losing information needed for portable kernel initialization, it should do so. Original firmware-native data may be supplied as supplemental evidence or for platform-specific functionality.

A consumer may normalize records into internal kernel structures after validation. That internal representation is outside UBS and may differ between kernels.

If multiple records describe the same underlying fact, the relevant record definitions must specify whether they are complementary, redundant, or mutually exclusive. The consumer must not resolve contradictory values by relying on record order.

## 13. Security considerations

The handoff is untrusted input from the consumer's perspective, even when the producer is part of a trusted boot chain. The consumer must validate all sizes, ranges, identifiers, references, and semantic relationships before using them.

The model must not permit a record to claim authority over memory or devices merely by describing them. Access and ownership are determined by the applicable resource model and architecture binding.

Security evidence must be kept distinct from ordinary descriptive metadata. A record's presence, type, or producer identity is not proof that its claims are authentic.

Sensitive values, including secret keys and credentials, must not be included unless a separate specification defines a compelling need and a protection mechanism.

## 14. Conformance requirements

A conforming producer:

- provides exactly one valid handoff root;
- emits only defined core records or properly namespaced extensions;
- supplies unique record identities;
- respects each record type's multiplicity and schema;
- accurately declares criticality, completeness, provenance, and references;
- provides a stable snapshot for the declared lifetime;
- does not rely on record order or undocumented conventions.

A conforming consumer:

- validates the root before traversing the handoff;
- validates record boundaries, identities, references, and semantic invariants;
- rejects unknown critical information and unsupported mandatory requirements;
- safely skips unknown non-critical records;
- does not infer permissions from descriptive references;
- does not assume address-space equivalence or undocumented ordering;
- does not rely on the handoff after its declared lifetime ends.

## 15. Decisions intentionally deferred

The following decisions are deliberately outside this document and must be resolved in their own design work:

- binary root and record-header layouts;
- numeric record type identifiers and extension namespace allocation;
- byte order, alignment, padding, and integer-width rules;
- exact address-space encoding and architecture-specific address constraints;
- the memory-region taxonomy, ownership transitions, and reclamation rules;
- processor topology and processor-state vocabulary;
- device graph relationship types and resource-sharing semantics;
- artifact content typing and integrity metadata;
- security evidence formats and trust semantics;
- exact core-version and schema-version compatibility rules;
- architecture-specific register and entry conventions.

No implementation should treat the examples or conceptual names in this document as a frozen ABI.

## 16. Recommended next design document

The next document should be **UBS Memory and Resource Model**. It should define the semantics of memory regions, resource identity, ownership, access permissions, sharing, address spaces, lifetime, and reclamation. These concepts are prerequisites for safely specifying data references and resource-bearing records in the handoff ABI.

## 17. Normative semantic requirements

The exact mandatory CHP object schemas are defined in [CHP Mandatory Semantic Schema](chp-mandatory-semantic-schema.md).

- **UBS-HO-001:** A handoff MUST have exactly one root identifying the contract/profile revisions, architecture binding, entry profile, bounded extent, and record inventory.
- **UBS-HO-002:** Every record MUST have an unambiguous type, schema revision, unique handoff-local identity, bounded extent, and criticality.
- **UBS-HO-003:** Identity MUST NOT be inferred from record order, address, or enumeration position.
- **UBS-HO-004:** Every reference MUST define its target category and address-space interpretation; required references MUST resolve to a compatible target within bounds.
- **UBS-HO-005:** A reference MUST NOT grant access, ownership, or reclamation rights.
- **UBS-HO-006:** Unknown non-critical records MAY be skipped only when framing permits safe traversal and no mandatory invariant depends on them. Unknown critical records MUST cause rejection.
- **UBS-HO-007:** Unsupported schema revisions MUST follow an explicit compatibility rule; forward compatibility MUST NOT be assumed.
- **UBS-HO-008:** The producer MUST stop mutating the snapshot before transfer and preserve referenced data for its declared lifetime.
- **UBS-HO-009:** Consumers MUST validate root bounds, framing, identity/cardinality, and references before semantic use or dereferencing.
- **UBS-HO-010:** Unknown, unavailable, not-applicable, and partial states MUST remain distinct wherever safety or interpretation depends on them.
- **UBS-HO-011:** External data MUST have bounded typed location and explicit address-space, ownership, access, and lifetime semantics.
- **UBS-HO-012:** Duplicate identities, duplicate required singletons, invalid critical references, and out-of-bounds records MUST invalidate the handoff.

These are logical semantics only; numeric tags, binary framing, primitive widths, and reference encoding remain ABI work.
