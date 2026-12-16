# UBS Binary ABI Design

**Status:** Initial ABI design proposal; not yet frozen  
**Version:** Design draft 0.1  
**Scope:** Common wire format and first CHP entry ABI layer  
**Parent:** [UBS Core Handoff Profile](core-handoff-profile.md)

## 1. Purpose and status

This document begins the binary ABI design that turns the normative UBS semantic model into an interoperable producer/consumer contract. It is a design proposal, not a frozen public ABI. Numeric values and layouts introduced here are candidates that must be checked against the complete semantic specification, architecture manuals, and independent implementations.

The ABI has two parts:

1. **Common wire ABI:** root framing, byte order, record framing, identity, offsets, references, limits, and core record schemas.
2. **Architecture entry ABI:** machine state at transfer, register carrying the root pointer, stack requirements, address-translation assumptions, and architecture-specific entry profiles.

A producer constructs the handoff and establishes the entry state. A consumer validates and consumes it. A compatibility adapter is part of the producer side, whether it is a separate loader, firmware application, hypervisor, previous kernel, or kernel-linked early shim.

## 2. Design goals

The initial ABI MUST preserve CHP semantics; permit bounded parsing before trusting references; use fixed-width explicitly aligned fields; make record order irrelevant; permit unknown non-critical records to be skipped; reject unknown critical records; distinguish metadata offsets from machine addresses and address spaces; keep large payloads outside the metadata blob; and make ownership, access, and lifetime explicit.

The ABI MUST NOT use native C/Rust layout, compiler packing, pointer size, or host endianness as implicit wire-format rules.

## 3. Wire-format conventions

### 3.1. Byte order and primitive types

All multi-byte integers in the common wire format are little-endian, independent of executing architecture. The initial schemas use unsigned fixed-width integers only. Boolean values are encoded as enumerations, not language-native booleans.

| Wire type | Width | Meaning |
|---|---:|---|
| u8 | 1 byte | Unsigned integer |
| u16 | 2 bytes | Unsigned integer |
| u32 | 4 bytes | Unsigned integer |
| u64 | 8 bytes | Unsigned integer |
| byte[n] | n bytes | Opaque byte sequence |

No field is a native pointer. Every offset, length, count, and address has a defined width and interpretation.

### 3.2. Alignment and reserved bytes

The root MUST be 8-byte aligned. Every record MUST begin at an 8-byte-aligned offset from the root. There is no implicit compiler padding. Bytes between a record's declared end and the next aligned record are padding and MUST be zero.

A producer MUST zero reserved fields and padding. A consumer MUST reject non-zero reserved fields and MUST NOT assign them meaning.

### 3.3. Address and offset distinction

The ABI distinguishes:

- **Root-relative offset:** byte offset from the first byte of the handoff root; valid only within the root's declared extent.
- **CPU address:** address in a named CPU-visible address space, such as host-physical, guest-physical, or virtual.
- **Device address:** address in a device/DMA or I/O address space.

Every external address MUST be paired with an address-space identifier. A root-relative offset MUST NOT be treated as an absolute address. All ranges use half-open semantics [base, base + length). Addition, multiplication, alignment, and range-end calculations MUST be checked for overflow.

## 4. Handoff root

### 4.1. Candidate 64-byte root header

Offsets are from the first byte of the root.

| Offset | Size | Field | Definition |
|---:|---:|---|---|
| 0 | 8 | magic | Bytes: 55 42 53 00 0D 0A 1A 0A (hexadecimal) |
| 8 | 2 | abi_major | Common ABI major version |
| 10 | 2 | abi_minor | Common ABI minor version |
| 12 | 2 | header_size | 64 for ABI 1.0 |
| 14 | 2 | root_flags | Zero for ABI 1.0 |
| 16 | 8 | total_size | Total metadata extent, including root and records |
| 24 | 8 | records_offset | Root-relative offset of first record |
| 32 | 8 | records_size | Extent from first record byte through the final record byte; includes inter-record padding but excludes trailing padding |
| 40 | 4 | record_count | Exact number of records |
| 44 | 4 | profile_id | Selected conformance profile identifier |
| 48 | 2 | profile_major | Selected profile major revision |
| 50 | 2 | profile_minor | Selected profile minor revision |
| 52 | 2 | architecture_id | Architecture identifier |
| 54 | 2 | architecture_revision | Architecture binding revision |
| 56 | 4 | entry_profile_id | Exact architecture entry-profile identifier |
| 60 | 4 | reserved | Must be zero |

The magic is an identification aid, not authentication. ABI 1.0 requires header_size = 64, records_offset = 64, and records_offset + records_size = total_size. The record stream MUST be fully contained in the root extent; no unaccounted trailing metadata bytes are permitted.

A consumer MUST first establish safe access to at least 64 bytes, then validate magic, supported ABI revision, header size, total size, record offset/size arithmetic, alignment, and limits. It MUST NOT read a record before these checks succeed.

### 4.2. Version compatibility

A change that alters the meaning or layout of an existing field, record header, or validation rule requires an ABI major-version increment. A minor revision may add record types or optional fields only where old parsers can safely skip or ignore them under existing framing and criticality rules.

A consumer MUST reject an unsupported major version. Minor compatibility MUST be defined explicitly; it MUST NOT be inferred from the major version alone. Profile and architecture-binding revisions are checked independently.

## 5. Record stream

### 5.1. Candidate 24-byte record header

| Offset | Size | Field | Definition |
|---:|---:|---|---|
| 0 | 4 | type_id | Record type identifier |
| 4 | 2 | schema_major | Record schema major revision |
| 6 | 2 | schema_minor | Record schema minor revision |
| 8 | 2 | header_size | 24 for ABI 1.0 |
| 10 | 2 | record_flags | Criticality and defined record properties |
| 12 | 4 | record_size | Total record size, including header, excluding alignment padding |
| 16 | 4 | instance_id | Unique non-zero identity within this handoff |
| 20 | 4 | reserved | Must be zero |

The record begins on an 8-byte boundary. record_size MUST be at least 24. The next record begins at align_up(record_start + record_size, 8). The addition and alignment MUST be checked and remain within the record stream. Padding MUST be zero.

The stream MUST contain exactly record_count records. For every non-final record, the next start is its checked 8-byte-aligned end; the final record's unpadded end MUST equal records_offset + records_size. There is no trailing padding after the final record. A consumer MUST reject count/extent disagreement, truncated headers, invalid sizes, duplicate instance IDs, invalid alignment, or non-zero reserved fields.

### 5.2. Record flags

| Bit | Name | Meaning |
|---:|---|---|
| 0 | CRITICAL | Consumer MUST understand the record type and schema to accept the handoff |
| 1-15 | Reserved | MUST be zero |

An unknown record with CRITICAL clear MAY be skipped after framing validation. An unknown record with CRITICAL set MUST cause rejection. A known record with an unsupported schema revision follows that record type's compatibility rule; absent such a rule, it MUST be rejected when critical and MUST NOT be parsed using a guessed layout.

Criticality is distinct from required presence. CHP requiredness is determined by profile cardinality rules.

### 5.3. Identity and ordering

Instance ID zero is invalid. IDs are unique across the entire handoff, regardless of type. Record order has no semantic meaning. Consumers locate records by type and identity, not ordinal position.

The ABI does not use pointers between records. Relationships use instance IDs with an explicitly defined target type. Every required reference MUST resolve to exactly one record of the required type.

### 5.4. Candidate core type identifiers

| Type ID | Record | CHP cardinality |
|---:|---|---:|
| 0x00000001 | Boot Context | Exactly 1 |
| 0x00000002 | Entry Profile Descriptor | Exactly 1 |
| 0x00000003 | Boot Processor Identity | Exactly 1 |
| 0x00000004 | Memory/Resource Inventory Descriptor | Exactly 1 |
| 0x00000005 | Resource Description | One or more |
| 0x00000006 | Kernel Artifact Descriptor | Exactly 1 |
| 0x00000007 | Required Artifact Descriptor | Zero or more |

These assignments are provisional. A registry MUST define allocation, deprecation, and vendor-extension rules before they are frozen.

## 6. References and variable-length data

### 6.1. Record references

A record reference is a u32 instance ID. Its schema defines the permitted target type and whether the reference is required, optional, or repeatable. The consumer MUST resolve it against the validated record inventory before using the target. Zero MUST NOT mean "first", "none", or "unknown"; optional references require an explicit state/presence field.

### 6.2. Root-relative data references

Variable-length metadata stored inside a record is referenced using offset:u64 and length:u64, with the offset measured from the beginning of that containing record. The schema defines zero-length validity and alignment. The consumer MUST validate the complete range against record_size and MUST ensure that the referenced bytes lie within that record's payload, not its header. This prevents one record from reaching into another record or the root. External payloads use typed address-space/extent fields, not offsets into the metadata blob.

### 6.3. Strings

Strings are length-delimited UTF-8 byte sequences without an implicit NUL terminator. A schema states whether empty strings are valid. Invalid UTF-8 MUST be rejected for fields defined as UTF-8. Human-readable strings are descriptive and MUST NOT be used as identities, authority, or proof of authenticity.

## 7. Core record schema design

The first ABI increment MUST define the seven CHP record types above.

- **Boot Context (1):** execution architecture/environment, boot-path class, source-protocol identity and revision (or explicit unknown/not-applicable state), producer class/provenance, and inventory observation scope. Source identity is provenance, not trust and not entry-ABI selection.
- **Entry Profile Descriptor (2):** exact architecture binding and entry profile actually established at transfer. It carries the architecture-specific state summary. Its identity MUST agree with the root. Exact machine-state fields belong to architecture supplements.
- **Boot Processor Identity (3):** architecture/platform processor identifier, namespace, and scope. The value is opaque and MUST NOT be interpreted as a dense logical CPU index.
- **Memory/Resource Inventory Descriptor (4):** address-space coverage, completeness (complete only for a named scope, partial, or unknown), classification vocabulary, unreported-range policy, and provenance. Unreported ranges MUST NOT become allocatable by inference.
- **Resource Description (5):** unique resource identity, resource kind, address-space kind, bounded extent or typed non-range locator, classification/attributes, ownership, consumer access rights, sharing/alias semantics, lifetime/reclamation rule, and provenance where known. Resource identity is distinct from record instance identity.
- **Kernel Artifact Descriptor (6):** exactly one loaded kernel artifact, role, format or explicit opaque status, loaded representation, entry-point correlation, all occupied extents and resource references, retained source/staging copies, and integrity-evidence status. Physical contiguity MUST NOT be inferred.
- **Required Artifact Descriptor (7):** one descriptor for each additional artifact required for initial kernel operation. It identifies role, format/opaque status, availability, representation, payload extents, resource references, dependencies, integrity status, ownership/access/lifetime correlation, and requiredness. Empty set and present-but-empty artifact are distinct.

These are semantic payload requirements, not yet complete byte layouts. Full field-by-field layouts and enumerations are the next design deliverable.

## 8. Parser/resource limits

Proposed ABI 1.0 hard maxima for the metadata blob:

| Limit | Proposed maximum |
|---|---:|
| Total root extent | 16 MiB |
| Record count | 4,096 |
| Individual record size | 1 MiB |
| String length | 64 KiB |
| Record alignment | 8 bytes |

A profile MAY impose lower limits but MUST NOT silently raise common hard maxima. Large kernel, initramfs, firmware, and other payload bytes MUST be outside the metadata blob and described by bounded resource/artifact records.

The consumer MUST reject values exceeding limits before allocating memory or iterating over producer-controlled counts. Parser work MUST be bounded by validated extent and count.

## 9. Common entry-register proposal

The root pointer is passed in the architecture's first integer argument register:

| Architecture | Proposed register |
|---|---|
| x86_64 | RDI |
| AArch64 | X0 |
| RISC-V64 | a0 (x10) |

The register contains a pointer to the root in the address space active at entry. The pointer MUST be readable under the selected entry profile and refer to the root's first byte. If translation is disabled, the architecture binding defines its physical interpretation. Boot processor identity is carried in its mandatory record, not duplicated in another register.

Transfer is a non-returning jump, not a language-level function call. No return address is present unless an architecture supplement explicitly defines one. All registers other than the root argument and explicitly enumerated architecture state are unspecified; the consumer MUST NOT rely on incidental loader register contents.

This register allocation is a proposal, not yet a frozen entry ABI. Each architecture supplement MUST define stack alignment, privilege state, translation, interrupt/exception state, cache synchronization, register clobbers, and exact profile identifiers.

## 10. Validation sequence

A conforming consumer MUST:

1. Establish safe access to the root pointer's minimum 64-byte extent under the architecture entry contract.
2. Validate magic, ABI revision, header size, total extent, alignment, record-stream bounds, and hard limits.
3. Validate record framing, count, sizes, alignment, reserved fields, and unique IDs without interpreting payloads.
4. Validate profile, architecture binding, and entry-profile compatibility.
5. Build a bounded record index and validate required cardinalities and schema revisions.
6. Validate references, target types, offsets, lengths, and address-space identifiers.
7. Validate CHP semantics, resource extents, ownership, access, lifetime, overlaps, and artifact correlations.
8. Validate actual machine state against the selected entry profile.
9. Only then adopt allocatable memory, map devices, reclaim resources, or rely on optional facilities.

No address may be dereferenced merely because it appears in a syntactically valid record.

## 11. Security and robustness

The handoff is untrusted input even when supplied by firmware or a familiar loader. Magic, checksum, source-protocol label, and producer identity are not authentication.

The consumer MUST reject arithmetic overflow, truncated records, duplicate IDs, invalid references, unsupported critical records, contradictory resource claims, invalid alignment, out-of-range payloads, and non-zero reserved fields. It MUST NOT perform reads outside validated extents.

A checksum is not included in the initial root: it is not authentication and does not replace bounded validation. A future integrity profile may define cryptographic coverage over an immutable canonical byte range.

## 12. Open decisions before ABI freeze

1. Freeze the seven core record payload layouts and all enumerations.
2. Define the address-space registry and permitted address-space kinds per record.
3. Define resource identity width/scope, ownership/access/lifetime enumerations, and overlap/alias rules at wire level.
4. Define artifact segment descriptors and the relationship between artifact and resource identities.
5. Define exact architecture entry profiles and register/stack/control-state requirements for all three architectures.
6. Verify little-endian-only operation against the supported platform scope and document unsupported big-endian environments.
7. Define vendor/extension type-ID allocation and schema evolution rules.
8. Produce language-neutral golden binary fixtures, a reference Rust parser, and malformed-input tests.
9. Test at least two independently implemented producer/consumer pairs before declaring interoperability.

## 13. Implementation staging

1. Review and freeze common framing (root, record header, offsets, alignment, versioning, limits).
2. Define exact CHP core record payload layouts.
3. Define x86_64, AArch64, and RISC-V64 entry ABI supplements.
4. Publish machine-readable constants and Rust repr(C) wire structs with compile-time size/offset assertions. Parsers MUST still decode little-endian fields explicitly rather than assume host layout.
5. Build golden fixtures and a strict parser/validator.
6. Implement a minimal producer/adapter and validate on x86_64, then AArch64 and RISC-V64.
7. Add optional record families only after the core ABI is independently interoperable.

## 14. Normative source alignment

The design is constrained by the CHP Mandatory Semantic Schema, Core Handoff Profile, Handoff Data Model, Memory and Resource Model, Artifacts and Boot Modules Model, and Architecture Bindings.

For UEFI producers, the adapter must capture the final memory map before successful ExitBootServices, use the matching current map key, preserve descriptor stride/size, and avoid post-transition dependencies on Boot Services. See the [UEFI 2.11 Boot Services specification](https://uefi.org/specs/UEFI/2.11/07_Services_Boot_Services.html).

---
**Design status:** This draft proposes a common framing architecture only. It is not a frozen ABI and MUST NOT be used as an interoperability guarantee until the open decisions in Section 12 are closed.
