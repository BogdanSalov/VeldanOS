# UBS Binary ABI Design

**Status:** Initial ABI design proposal; not yet frozen  
**Version:** Design draft 0.6  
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

### 4.1. Candidate 72-byte root header

Offsets are from the first byte of the root.

| Offset | Size | Field | Definition |
|---:|---:|---|---|
| 0 | 8 | magic | Bytes: 55 42 53 00 0D 0A 1A 0A (hexadecimal) |
| 8 | 2 | abi_major | Common ABI major version |
| 10 | 2 | abi_minor | Common ABI minor version |
| 12 | 2 | header_size | 72 for ABI 1.0 |
| 14 | 2 | root_flags | Zero for ABI 1.0 |
| 16 | 8 | total_size | Total metadata extent, including root and records |
| 24 | 8 | records_offset | Root-relative offset of first record; MUST equal 72 |
| 32 | 8 | records_size | Extent from first record byte through the final record byte; includes inter-record padding but excludes trailing padding |
| 40 | 4 | record_count | Exact number of records |
| 44 | 4 | profile_id | Selected conformance profile identifier |
| 48 | 2 | profile_major | Selected profile major revision |
| 50 | 2 | profile_minor | Selected profile minor revision |
| 52 | 2 | architecture_id | Architecture identifier |
| 54 | 2 | architecture_revision | Architecture binding revision |
| 56 | 4 | entry_profile_id | Exact architecture entry-profile identifier |
| 60 | 2 | chp_major | Core Handoff Profile major revision |
| 62 | 2 | chp_minor | Core Handoff Profile minor revision |
| 64 | 4 | chp_id | CHP registry identifier; 1 is ubs.core |
| 68 | 2 | entry_profile_major | Exact entry-profile major revision; MUST match EPD |
| 70 | 2 | entry_profile_minor | Exact entry-profile minor revision; MUST match EPD |

The magic is an identification aid, not authentication. ABI 1.0 requires header_size = 72, records_offset = 72, and records_offset + records_size = total_size. The record stream MUST be fully contained in the root extent; no unaccounted trailing metadata bytes are permitted.

A consumer MUST first establish safe access to at least 72 bytes, then validate magic, supported ABI revision, header size, total size, record offset/size arithmetic, alignment, and limits. The root's entry-profile ID and revision MUST be validated as one indivisible identity; zero or unsupported profile revisions MUST be rejected. It MUST NOT read a record before these checks succeed.

### 4.2. Version compatibility

A change that alters the meaning or layout of an existing field, record header, or validation rule requires an ABI major-version increment. A minor revision may add record types or optional fields only where old parsers can safely skip or ignore them under existing framing and criticality rules. A consumer MUST validate chp_id against the CHP registry and independently validate chp_major/minor against the supported revision of that CHP. Candidate CHP registry value 1 identifies the symbolic profile ubs.core; other common values are reserved and 0x80000000-0xFFFFFFFF are extension values. The initial ubs.core semantic revision is 1.0. An ABI-compatible root with an unsupported CHP ID or revision MUST be rejected. profile_id identifies a conformance profile within the selected CHP; candidate profile_id 1 identifies CHP_BASELINE revision 1.0, which imposes the mandatory CHP contract without adding optional capability requirements. Other common values are reserved pending registry allocation.

A consumer MUST reject an unsupported major version. Minor compatibility MUST be defined explicitly; it MUST NOT be inferred from the major version alone. Until a record schema defines an explicit forward-compatible extension area, a consumer MUST accept only schema revisions it explicitly supports and MUST reject unaccounted trailing bytes. New fields MUST NOT be appended and silently ignored. Profile and architecture-binding revisions are checked independently. For the initial ABI 1.0 candidate, the supported common root and all seven core record schemas are exactly revision 1.0; a producer MUST emit those exact revisions. A consumer MUST NOT infer forward compatibility from an equal major number. A future minor revision is compatible only if a published compatibility rule explicitly states that an older consumer can safely process or skip it; otherwise an unsupported revision is rejected under Section 5.4.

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
| 0x00000008 | Device/Facility Inventory | Zero or more |
| 0x00000009 | Device/Facility Node | Zero or more |
| 0x0000000A | Linear Framebuffer | Zero or more |
| 0x0000000B | Namespaced Device Identifier | Zero or more |
| 0x0000000C | Native Platform Description | Zero or more |
| 0x0000000D | Platform Facility Contract | Zero or more |

The optional [Device and Platform ABI](device-platform-abi.md) defines records 8–13 and their validation.

Candidate common architecture registry: 0 INVALID; 1 X86_64; 2 AARCH64; 3 RISCV64; 4-0x7FFF reserved; 0x8000-0xFFFF extension. Candidate architecture_binding_revision 1 identifies revision 1 of the corresponding architecture binding; zero is invalid. The architecture registry and binding-revision policy MUST be frozen before interoperability claims. These assignments are provisional.

Candidate record schema revision 1.0 is defined for all seven core records (types 1 through 7). Record schema revisions are independent of the root ABI revision.


### 5.4. Schema revision and unsupported-record handling

The initial ABI 1.0 candidate defines schema revision 1.0 for each of the seven core record types. There is no implicit extension area in any core record schema 1.0. Consequently:

1. A producer MUST emit schema_major=1 and schema_minor=0 for each core record.
2. A consumer MUST parse a known core record only when its exact schema revision is supported.
3. A known core record with an unsupported schema revision MUST NOT be parsed using the nearest known layout. If CRITICAL is set, the handoff MUST be rejected. If CRITICAL is clear, the record MAY be discarded only after framing validation and only when no mandatory record, resource invariant, or selected profile depends on it. Otherwise the handoff MUST be rejected.
4. A future schema revision MUST NOT append fields to a fixed payload while retaining the same schema revision. A layout change requires a new schema revision and an explicit compatibility rule. Unknown trailing bytes are never an implicit extension area.
5. An unknown record type with CRITICAL clear MAY be skipped after framing validation. An unknown record type with CRITICAL set MUST be rejected.
6. A malformed known non-critical record may be discarded only when its full byte extent is safely isolated and discarding it cannot leave unresolved references, ambiguous resource authority/lifetime, or an unsatisfied mandatory guarantee.

The root ABI revision governs framing and common parsing rules; each record schema revision governs only that record's payload. CHP revision, conformance-profile revision, architecture-binding revision, and entry-profile revision remain independent compatibility checks. A consumer MUST validate all of them before relying on the corresponding semantics.

### 5.5. Enum and extension-value policy

An enum value in the extension range is not self-describing. In candidate ABI 1.0, extension-range values MUST be rejected unless the field's schema explicitly supplies a supported registry/namespace selector and that registry defines the exact enum domain and value. Where no such selector exists, only common values defined by the applicable schema are valid; the nominal extension range is reserved for future registry-backed use and MUST NOT be interpreted as vendor-local values. Producers MUST NOT reuse one numeric extension value with different meanings in different implementations. Unknown values in a field that has a supported registry selector may be retained only where that field's semantics explicitly permit opaque retention; otherwise the affected critical contract is rejected.

## 6. References and variable-length data

### 6.1. Record references

A record reference is a u32 instance ID. Its schema defines the permitted target type and whether the reference is required, optional, or repeatable. The consumer MUST resolve it against the validated record inventory before using the target. Zero MUST NOT mean "first", "none", or "unknown"; optional references require an explicit state/presence field.

### 6.2. Root-relative data references

Variable-length metadata stored inside a record is referenced using offset:u64 and length:u64, with the offset measured from the beginning of that containing record. The schema defines zero-length validity and alignment. The consumer MUST validate the complete range against record_size and MUST ensure that the referenced bytes lie within that record's payload, not its header. This prevents one record from reaching into another record or the root. External payloads use typed address-space/extent fields, not offsets into the metadata blob.

### 6.3. Strings

Strings are length-delimited UTF-8 byte sequences without an implicit NUL terminator. A schema states whether empty strings are valid. Invalid UTF-8 MUST be rejected for fields defined as UTF-8. Human-readable strings are descriptive and MUST NOT be used as identities, authority, or proof of authenticity.

## 7. Core record schema design

The initial ABI 1.0 candidate defines the seven CHP record types above.

- **Boot Context (1):** execution architecture/environment, boot-path class, source-protocol identity and revision (or explicit unknown/not-applicable state), producer class/provenance, and inventory observation scope. Source identity is provenance, not trust and not entry-ABI selection.
- **Entry Profile Descriptor (2):** exact architecture binding and entry profile actually established at transfer. It carries the common state summary and architecture-specific register block defined in Section 7.2. Its identity MUST agree with the root.
- **Boot Processor Identity (3):** architecture/platform processor identifier, namespace, and scope. The value is opaque and MUST NOT be interpreted as a dense logical CPU index.
- **Memory/Resource Inventory Descriptor (4):** address-space coverage, completeness (complete only for a named scope, partial, or unknown), classification vocabulary, unreported-range policy, and provenance. Unreported ranges MUST NOT become allocatable by inference.
- **Resource Description (5):** unique resource identity, resource kind, address-space kind, bounded extent or typed non-range locator, classification/attributes, ownership, consumer access rights, sharing/alias semantics, lifetime/reclamation rule, and provenance where known. Resource identity is distinct from record instance identity.
- **Kernel Artifact Descriptor (6):** exactly one loaded kernel artifact, role, format or explicit opaque status, loaded representation, entry-point correlation, all occupied extents and resource references, retained source/staging copies, and integrity-evidence status. Physical contiguity MUST NOT be inferred.
- **Required Artifact Descriptor (7):** one descriptor for each additional artifact required for initial kernel operation. It identifies role, format/opaque status, availability, representation, payload extents, resource references, dependencies, integrity status, ownership/access/lifetime correlation, and requiredness. Empty set and present-but-empty artifact are distinct.

The following subsections define candidate field-level layouts for all seven records. Numeric assignments remain provisional pending registry review and ABI freeze.


### 7.1. Boot Context Record (BCR) — candidate schema

The BCR is mandatory core type 1. Exactly one MUST exist and it MUST be critical. Schema revision: 1.0. The fixed payload is 64 bytes at record offsets [24,88); minimum record_size is 88 bytes.

| Offset | Size | Field | Meaning |
|---:|---:|---|---|
| 24 | 2 | architecture_id | MUST equal root architecture_id |
| 26 | 2 | execution_environment | Execution environment enum |
| 28 | 2 | boot_path_class | Boot path enum |
| 30 | 2 | source_protocol_state | KNOWN, UNKNOWN, or NOT_APPLICABLE |
| 32 | 4 | source_protocol_registry_id | Protocol registry; zero unless KNOWN |
| 36 | 4 | source_protocol_id | Protocol ID; zero unless KNOWN |
| 40 | 2 | source_protocol_major | Protocol major revision; zero unless KNOWN |
| 42 | 2 | source_protocol_minor | Protocol minor revision; zero unless KNOWN |
| 44 | 2 | producer_class | Immediate handoff producer class |
| 46 | 2 | producer_identity_state | KNOWN, UNKNOWN, or NOT_APPLICABLE |
| 48 | 4 | producer_registry_id | Producer namespace; zero unless identity KNOWN |
| 52 | 4 | producer_id | Producer ID; zero unless identity KNOWN |
| 56 | 4 | producer_revision | Producer revision; zero unless identity KNOWN |
| 60 | 2 | observation_provenance | Provenance of reported boot/inventory facts |
| 62 | 2 | inventory_scope_mode | ALL_DECLARED or SELECTED_COVERAGE |
| 64 | 4 | mrid_instance_id | instance_id of the unique type-4 MRID |
| 68 | 2 | coverage_index_count | Selected MRID coverage-entry indices |
| 70 | 2 | coverage_index_entry_size | 2 when count non-zero; otherwise zero |
| 72 | 8 | coverage_indices_offset | Record-relative u16 index array; zero when count zero |
| 80 | 4 | observation_flags | Zero in schema 1.0 |
| 84 | 4 | reserved | Zero |

execution_environment: 0 INVALID, 1 UNKNOWN, 2 BARE_METAL, 3 GUEST; 4-0x7FFF reserved, 0x8000-0xFFFF extension. boot_path_class: 0 INVALID, 1 UNKNOWN, 2 DIRECT_NATIVE, 3 FIRMWARE_MEDIATED, 4 CHAINLOADED, 5 HYPERVISOR_MEDIATED, 6 KERNEL_TO_KERNEL, 7 FIXED_LAYOUT_EMBEDDED; 8-0x7FFF reserved, 0x8000-0xFFFF extension. State values for source_protocol_state and producer_identity_state: 0 INVALID, 1 KNOWN, 2 UNKNOWN, 3 NOT_APPLICABLE; remaining common values reserved, extension range 0x8000-0xFFFF. For source_protocol_state KNOWN, registry_id and protocol_id MUST be non-zero. A zero source_protocol_major and zero source_protocol_minor explicitly mean that the protocol revision was not supplied; otherwise source_protocol_major MUST be non-zero and source_protocol_minor may be zero. For producer_identity_state KNOWN, producer_registry_id and producer_id MUST be non-zero; producer_revision zero means that the producer revision was not supplied. A non-zero producer_revision is an opaque registry-defined revision token; consumers MUST NOT assume semantic-version or chronological ordering unless that producer registry defines it. UNKNOWN and NOT_APPLICABLE require all associated identity fields zero.

producer_class: 0 INVALID, 1 FIRMWARE, 2 BOOTLOADER, 3 HYPERVISOR, 4 PREVIOUS_KERNEL, 5 KERNEL_EARLY_SHIM, 6 FIXED_PLATFORM, 7 OTHER, 8 UNKNOWN; 9-0x7FFF reserved, 0x8000-0xFFFF extension. observation_provenance: 0 UNKNOWN, 1 FIRMWARE_REPORTED, 2 LOADER_DISCOVERED, 3 INHERITED, 4 HYPERVISOR_PROVIDED, 5 PLATFORM_FIXED, 6 NORMALIZED, 7 MIXED; 8-0x7FFF reserved, 0x8000-0xFFFF extension. Provenance is descriptive and MUST NOT imply trust, correctness, or authority.

inventory_scope_mode: 1 ALL_DECLARED; 2 SELECTED_COVERAGE. mrid_instance_id MUST resolve to exactly one critical type-4 record. For ALL_DECLARED, count, entry_size, and offset MUST be zero; every MRID coverage entry is in the BCR observation scope, but each entry's own completeness value remains limited to its declared address-space scope. For SELECTED_COVERAGE, count MUST be 1..4096, entry_size MUST equal 2, offset MUST be at least 88 and 2-byte aligned, and the complete array MUST fit in record_size. Indices are zero-based positions in the MRID coverage array; they MUST be unique, strictly ascending, and less than coverage_entry_count. The MRID coverage array MUST be canonically sorted by address_space_id, then scope_base, with FULL_ADDRESS_SPACE before BOUNDED_RANGE. Gaps and padding MUST be zero. A selected subset is not a claim of complete inventory outside those exact scopes.

Cross-record rules: architecture_id MUST equal the root, EPD, and BPIR architecture IDs. The MRID reference is a record instance_id, never resource_id. observation_provenance describes the overall BCR observation context and MUST NOT override per-entry provenance in MRID. BCR coverage selection applies to the mandatory memory/resource inventory; optional inventory families MUST define their own typed completeness references and MUST NOT be implied by BCR. Source protocol and producer identity are provenance only and MUST NOT select an entry ABI, establish trust, or grant resource authority.

### 7.2. Entry Profile Descriptor (EPD) — candidate schema

The EPD is mandatory core type 2. Exactly one MUST exist and it MUST be critical. Schema revision: 1.0. Its profile identity MUST exactly match the root. It is a bounded entry-state contract, not a general-purpose register dump.

#### 7.2.1. Common fixed payload

The common payload occupies [24,160), followed by a mandatory 128-byte architecture-state block at [160,288). Minimum record_size is 288 bytes. The translation-resource ID array is mandatory when translation is enabled and absent when disabled.

| Offset | Size | Field | Meaning |
|---:|---:|---|---|
| 24 | 2 | architecture_id | Root architecture |
| 26 | 2 | architecture_binding_revision | Root architecture revision |
| 28 | 4 | entry_profile_id | Root entry_profile_id |
| 32 | 2 | entry_profile_major | Entry profile major revision |
| 34 | 2 | entry_profile_minor | Entry profile minor revision |
| 36 | 2 | execution_mode | Architecture-defined mode |
| 38 | 2 | privilege_level | Actual CPL, EL, or RISC-V privilege mode |
| 40 | 2 | security_state | Explicit security-state enum |
| 42 | 2 | endianness | 1 LITTLE_ENDIAN; 2 BIG_ENDIAN |
| 44 | 2 | address_width_bits | Effective CPU address width (virtual/linear when translation enabled; physical when disabled) |
| 46 | 2 | translation_state | 1 DISABLED; 2 ENABLED |
| 48 | 2 | translation_regime_id | Registered architecture regime; zero if disabled |
| 50 | 2 | interrupt_state | 1 PROFILE_MASKED_SOURCES; 2 PROFILE_DEFINED_MIXED |
| 52 | 2 | exception_state | 1 PROFILE_DEFINED_EARLY_EXCEPTION_STATE |
| 54 | 2 | cache_state | 1 PRODUCER_SYNCHRONIZED_FOR_ENTRY |
| 56 | 2 | coherency_state | 1 ENTRY_DATA_VISIBLE_TO_BOOT_CPU; 2 ARCHITECTURALLY_COHERENT |
| 58 | 2 | fp_state | 1 NOT_READY_KERNEL_MUST_INITIALIZE; 2 PROFILE_DEFINED_READY |
| 60 | 2 | vector_state | 1 NOT_READY_KERNEL_MUST_INITIALIZE; 2 PROFILE_DEFINED_READY |
| 62 | 2 | root_address_space_id | Address space of root argument |
| 64 | 8 | root_pointer | Exact pointer passed in entry register |
| 72 | 2 | entry_address_space_id | Address space of kernel entry |
| 74 | 2 | reserved0 | Zero |
| 76 | 8 | entry_address | Actual kernel entry; MUST match KAD |
| 84 | 2 | stack_address_space_id | Address space of stack fields |
| 86 | 2 | stack_usage_policy | 1 MAY_CONTINUE; 2 SWITCH_IMMEDIATELY; 3 PROFILE_DEFINED |
| 88 | 8 | stack_pointer | Actual SP at entry |
| 96 | 8 | stack_base | Inclusive stack lower bound |
| 104 | 8 | stack_length | Non-zero stack extent length |
| 112 | 8 | stack_resource_id | RDR backing the active stack |
| 120 | 2 | translation_root_address_space_id | Address space of active translation root |
| 122 | 2 | translation_granule_id | Registered page/granule size |
| 124 | 8 | translation_root_address | Active translation root address |
| 132 | 8 | translation_root_resource_id | RDR backing root table |
| 140 | 2 | translation_resource_count | Active translation-structure RDR IDs |
| 142 | 2 | translation_resource_entry_size | 8 when count non-zero; otherwise zero |
| 144 | 8 | translation_resources_offset | Record-relative u64 resource_id array |
| 152 | 2 | architecture_state_kind | 1 X86_64; 2 AARCH64; 3 RISCV64 |
| 154 | 2 | architecture_state_size | MUST equal 128 |
| 156 | 4 | entry_flags | Zero in schema 1.0 |

security_state: 1 NON_SECURE_OR_NORMAL_WORLD, 2 SECURE, 3 REALM, 4 UNKNOWN, 5 NOT_APPLICABLE; zero invalid and other common values reserved. UNKNOWN is allowed only if the selected profile explicitly permits it. execution_mode uses this candidate registry: x86_64 1 IA32E_LONG_MODE; AArch64 1 EL1, 2 EL2; RISC-V64 1 S_MODE, 2 M_MODE. translation_regime_id uses the architecture-specific registry below; unsupported values MUST be rejected. Candidate translation_regime_id values: x86_64 1 IA32E_4_LEVEL, 2 IA32E_5_LEVEL; AArch64 1 EL1_STAGE1, 2 EL2_STAGE1, 3 EL1_GUEST_STAGE1_WITH_HYPERVISOR_STAGE2; RISC-V64 8 Sv39, 9 Sv48, 10 Sv57. For translation disabled, regime ID is zero. Candidate translation_granule_id values: 1 4_KIB, 2 16_KIB, 3 64_KIB; x86_64 and RISC-V64 initial profiles use 4_KIB. AArch64 TTBR0 and TTBR1, when both active, MUST use the same granule in candidate ABI 1.0. All mandatory state categories MUST be known; no zero sentinel silently means a default.

When translation_state is DISABLED, all translation fields, count, entry size, and offset MUST be zero. When ENABLED, root address space, granule, root address, root resource ID, and a non-empty count are mandatory; count MUST be at most 4096, entry size 8, offset at least 288 and 8-byte aligned. The array MUST contain unique non-zero resource IDs in ascending order; translation_root_resource_id MUST be present in it. Each ID MUST resolve to a critical MEMORY RDR with ADDRESS_RANGE in SYSTEM_PHYSICAL or GUEST_PHYSICAL, READ access, and sufficient extent for the active translation structures. The RDR identified by translation_root_resource_id MUST contain the decoded translation_root_address and the complete root-table extent. translation_root_address_space_id MUST be SYSTEM_PHYSICAL or GUEST_PHYSICAL. For a bare-metal stage-1 root it MUST be SYSTEM_PHYSICAL; for a guest-visible stage-1 root it MUST be GUEST_PHYSICAL. Hypervisor-private stage-2 roots are outside the guest-visible RDR set. For AArch64 with both TTBR0 and TTBR1 active, the array MUST cover both root tables and every reachable table; translation_root_address/translation_root_resource_id identify the TTBR0 root when TTBR0 is active, otherwise the TTBR1 root. For any future RISC-V guest profile, all active stage-1 and stage-2 tables MUST be represented. The producer MUST enumerate every table required to interpret the active mappings; a root address alone does not describe the complete structure. For AArch64, translation_regime_id MUST reflect the entry-visible regime: EL1 stage-1 only = 1, EL2 stage-1 only = 2, and EL1 guest stage-1 with hypervisor-managed stage-2 = 3. translation_root_address MUST equal the architecture-decoded BADDR from TTBR0_ELx when TTBR0 is active, otherwise TTBR1_ELx; the root RDR MUST contain the decoded root-table extent. For regime 3, only guest-visible stage-1 tables are listed; stage-2 tables remain hypervisor-private and MUST NOT be included in the guest handoff. If TTBR0 and TTBR1 are both active, T0SZ and T1SZ MUST describe the same virtual address width because the common EPD has one address_width_bits field.

The stack interval is [stack_base, stack_base + stack_length), checked for overflow. stack_pointer MUST satisfy stack_base < stack_pointer <= stack_base + stack_length and MUST be 16-byte aligned for every initial profile. The exclusive endpoint stack_base + stack_length is a range boundary, not an address to dereference: canonicality/representability checks MUST be applied to stack_base and the last occupied byte (stack_base + stack_length - 1), while checked arithmetic MUST independently validate the exclusive endpoint. A range MUST NOT be rejected solely because its exclusive endpoint is the first non-canonical address immediately beyond an otherwise valid canonical range. stack_resource_id MUST resolve to a critical MEMORY RDR ADDRESS_RANGE in stack_address_space_id, covering the complete interval and granting READ|WRITE. The stack MUST be mapped and writable at entry. All initial profiles MUST use stack_usage_policy=MAY_CONTINUE (1): the kernel may continue using the supplied stack after entry. The stack RDR MUST have ownership_state TRANSFERRED_TO_KERNEL, sharing_policy EXCLUSIVE, and lifetime KERNEL_LIFETIME or PERMANENT; it MUST NOT grant ALLOCATE or RECLAIM in the baseline profile. A kernel MAY switch to its own stack, but the baseline ABI does not promise that the supplied stack can then be reclaimed. SWITCH_IMMEDIATELY and PROFILE_DEFINED are reserved for profiles that define an exact switch-completion boundary.

root_pointer MUST equal the architecture-defined argument register and be readable in root_address_space_id. With translation enabled, root_pointer, entry_address, and stack fields MUST all use KERNEL_VIRTUAL; with translation disabled, they MUST all use the profile's defined SYSTEM_PHYSICAL or GUEST_PHYSICAL address space. x86_64 initial entry always uses KERNEL_VIRTUAL for these fields. stack_address_space_id, root_address_space_id, and entry_address_space_id MUST be identical. entry_address and entry_address_space_id MUST equal KAD. The actual program counter MUST equal entry_address at transfer. The metadata root's complete extent MUST be covered by the unique root-storage RDR under Section 7.12.

#### 7.2.2. x86_64 architecture-state block

The exact byte layout, register invariants, first-instruction convention, and UEFI producer requirements are specified in the [x86_64 Entry ABI Supplement](x86_64-entry-abi.md). The following candidate block remains 128 bytes and is encoded at EPD record offsets [160,288). architecture_state_kind = 1. Values are actual entry-state register values.

| Block offset | Size | Field |
|---:|---:|---|
| 0 | 8 | CR0 |
| 8 | 8 | CR3 |
| 16 | 8 | CR4 |
| 24 | 8 | EFER |
| 32 | 8 | RFLAGS |
| 40 | 8 | GDTR_BASE |
| 48 | 8 | IDTR_BASE |
| 56 | 2 | GDTR_LIMIT |
| 58 | 2 | IDTR_LIMIT |
| 60 | 2 | CS_SELECTOR |
| 62 | 2 | SS_SELECTOR |
| 64 | 2 | DS_SELECTOR |
| 66 | 2 | ES_SELECTOR |
| 68 | 2 | FS_SELECTOR |
| 70 | 2 | GS_SELECTOR |
| 72 | 2 | TR_SELECTOR |
| 74 | 2 | PAGING_MODE (1 FOUR_LEVEL; 2 FIVE_LEVEL) |
| 76 | 1 | PHYSICAL_ADDRESS_BITS |
| 77 | 1 | LINEAR_ADDRESS_BITS |
| 78 | 2 | NX_STATE |
| 80 | 2 | SMEP_STATE |
| 82 | 2 | SMAP_STATE |
| 84 | 2 | PCID_STATE |
| 86 | 2 | MTRR_STATE |
| 88 | 2 | NMI_ROUTING_STATE |
| 90 | 8 | PAT_MSR |
| 98 | 30 | RESERVED |

CR0.PG, CR4.PAE, CR4.MCE, EFER.LME and EFER.LMA MUST be set; CPUID.01H:EDX.MCE MUST report machine-check exception support; RFLAGS.IF, TF, DF, NT, RF, VM, IOPL, and AC MUST be clear (RFLAGS bit 1 retains its architectural fixed value). In particular, DF MUST be clear so the kernel enters with the standard forward string-operation direction. The initial profiles require CPL 0, IA-32e long mode, and paging enabled. entry_profile_id 0x00010001 requires BCR execution_environment BARE_METAL; 0x00010002 requires GUEST. privilege_level MUST equal 0. execution_mode MUST equal IA32E_LONG_MODE; translation_regime_id MUST agree with PAGING_MODE (1 maps to IA32E_4_LEVEL; 2 maps to IA32E_5_LEVEL). LINEAR_ADDRESS_BITS MUST equal 48 for four-level paging and 57 for five-level paging; PHYSICAL_ADDRESS_BITS MUST match the effective usable physical-address width for the selected address namespace, after architecture-defined encryption/KeyID reductions; raw CPUID width alone is not sufficient when those mechanisms are configured. translation_root_address MUST equal the normalized physical base address decoded from CR3 after applying the selected architecture/platform address-encoding rule and removing low control/PCID bits. The corresponding RDR MUST contain that normalized base and the full root-table page; encryption/KeyID metadata MUST be represented only through the registered platform contract, never silently folded into the locator base. The profile's paging mode and address-width fields MUST agree with CR4.LA57 and the implemented physical/linear widths; common address_width_bits MUST equal LINEAR_ADDRESS_BITS. For BARE_METAL, PHYSICAL_ADDRESS_BITS is the effective usable system physical-address width after excluding any active encryption/KeyID metadata bits. For GUEST, it is the guest-physical address width exposed by the virtual CPU/hypervisor, not the host's physical-address width; the producer MUST obtain it from the virtualization/platform contract and MUST NOT infer it from host MAXPHYADDR alone. All guest-visible page-table addresses, RDR extents, and the decoded CR3 root MUST fit within that guest-physical width. Host physical addresses, host encryption bits, and host page-table addresses MUST NOT be exposed in guest-visible UBS records. The RDR set MUST cover all active page-table pages. NX_STATE, SMEP_STATE, and SMAP_STATE are 1 NOT_SUPPORTED_OR_DISABLED and 2 ENABLED; PCID_STATE is 1 DISABLED or 2 ENABLED; MTRR_STATE is 1 DISABLED, 2 ENABLED, or 3 NOT_APPLICABLE; NMI_ROUTING_STATE is 1 ARCHITECTURAL_DEFAULT (NMI is delivered through the local IDT vector 2), 2 PLATFORM_DEFINED (a registered platform binding defines the route), or 3 UNKNOWN. Initial x86_64 profiles MUST NOT use UNKNOWN; PLATFORM_DEFINED requires the corresponding platform routing contract to be selected and supported. PAT_MSR is the actual IA32_PAT value. RDR CACHE_POLICY attributes and the selected platform contract define effective memory types; MTRR_STATE alone MUST NOT be treated as a complete memory map. Width, paging mode, NX, SMEP, SMAP, PCID, MTRR, and NMI fields MUST match actual state. root_pointer, entry_address, stack_base, stack_pointer, and stack_base + stack_length - 1 MUST be canonical KERNEL_VIRTUAL addresses under the initial x86_64 paging profile. GDTR_BASE and IDTR_BASE MUST also be canonical KERNEL_VIRTUAL addresses. The initial x86_64 GDT uses CS_SELECTOR=0x08, SS_SELECTOR=0, DS/ES/FS/GS=0, LDTR=0, and TR_SELECTOR=0x10. GDT entry 0 is null, entry 1 is the accessed flat 64-bit DPL0 code descriptor 0x00AF9B000000FFFF, and entries 2-3 form the 16-byte 64-bit TSS descriptor. The TSS descriptor MUST be present, DPL0, busy (type 0xB) after successful LTR, have canonical base and limit 0x67; TR MUST be loaded and MUST NOT be null. The 104-byte TSS MUST set RSP0 to the entry stack top, RSP1/RSP2 to zero, IST1/IST2/IST3/IST4 to dedicated double-fault/NMI/machine-check/page-fault stack tops, IST5-IST7 to zero, reserved fields to zero, and I/O map base to 0x68. The GDT MUST be readable and covered by a critical MEMORY RDR; the TSS MUST be readable and covered by a critical MEMORY RDR; all four IST stacks MUST be writable and covered by critical MEMORY RDRs. The 32 IDT entries MUST be present DPL0 64-bit interrupt gates (TYPE=0xE) using CS_SELECTOR, with IST1 for #DF vector 8, IST2 for NMI vector 2, IST3 for #MC vector 18, IST4 for #PF vector 14, and IST=0 for other exception vectors. CR4.FRED MUST be zero. Early handlers MUST be terminal assembly paths and MUST NOT depend on an error-code frame layout, FP/SIMD state, firmware services, or port I/O. The kernel MUST replace the TSS and establish its own RSP0 before any privilege-level transition, and establish an explicit I/O permission bitmap before granting port-I/O access to any CPL greater than IOPL. In both initial x86_64 profiles, CR4.CET MUST be clear, IA32_U_CET and IA32_S_CET MUST be zero where implemented, and the producer MUST establish CET/shadow-stack disabled state before transfer. CR4.PKE and CR4.PKS MUST be clear; PKRU and PKRS MUST be initialized to zero where implemented. IA32_FS_BASE, IA32_GS_BASE, and IA32_KERNEL_GS_BASE MUST be zero. DR0-DR3 MUST be zero and DR7 MUST be zero; DR6.B0-B3, BD, BS, and BT MUST be clear; architecturally fixed/reserved bits MUST have their required values. These constraints keep hidden thread, protection-key, control-flow-enforcement, and debug state from changing early-kernel behavior. A future profile that needs any of these facilities MUST define an explicit extension rather than silently relaxing this baseline. For encrypted-memory platforms, a registered platform binding and machine-readable handoff representation MUST define the encryption/KeyID scheme, metadata bit positions, physical-width reduction, normalized RDR address representation, page-table interpretation, and kernel reconstruction rule. The initial x86_64 profile MUST fail closed if address encryption/KeyID encoding is active and that complete contract is absent. The baseline EPD MUST NOT expose host-private encryption metadata to a guest. Their complete table extents MUST be mapped and covered by critical MEMORY RDRs in KERNEL_VIRTUAL with READ access, and IDTR_LIMIT MUST cover at least the 32 architectural exception vectors (at least 512 bytes). GDTR_BASE MUST be 8-byte aligned and IDTR_BASE 16-byte aligned; IDTR_LIMIT+1 MUST be a multiple of 16. All 32 exception gates MUST be present 64-bit DPL-0 interrupt gates with the fixed IST assignments, use CS_SELECTOR, and target canonical mapped executable addresses covered by critical RDRs with READ|EXECUTE. IDTR_LIMIT is a byte offset from IDTR_BASE, so it MUST be at least 511 for 32 entries (512 bytes total); IDTR_LIMIT+1 MUST be a multiple of 16. CS_SELECTOR MUST identify a DPL-0 64-bit code descriptor (L=1, D=0, RPL=0). Initial IDT gates MUST use the revision-0.5 IST assignments: #DF vector 8 uses IST1, NMI vector 2 uses IST2, #MC vector 18 uses IST3, #PF vector 14 uses IST4, and other architectural exception vectors use IST0. The 64-bit TSS is mandatory and TR_SELECTOR MUST be nonzero. Guest profiles MUST additionally define any hypervisor-delivered exceptions such as #VE/#VC. SS_SELECTOR MUST be the null selector for the normalized initial x86_64 profile. The complete field layout and first-instruction invariants are specified by the [x86_64 Entry ABI Supplement](x86_64-entry-abi.md). TR_SELECTOR MUST identify the loaded busy 64-bit TSS descriptor in the GDT; a null TR is invalid. The kernel MUST install its own IDT and descriptor/TSS state before enabling external interrupts or relying on privilege transitions.

#### 7.2.3. AArch64 architecture-state block

architecture_state_kind = 2. The active register bank is selected by privilege_level (EL1 or EL2).

| Block offset | Size | Field |
|---:|---:|---|
| 0 | 8 | CURRENTEL |
| 8 | 8 | SCTLR_ELx |
| 16 | 8 | TCR_ELx |
| 24 | 8 | TTBR0_ELx |
| 32 | 8 | TTBR1_ELx |
| 40 | 8 | MAIR_ELx |
| 48 | 8 | DAIF |
| 56 | 8 | VBAR_ELx |
| 64 | 8 | EL2_CONTROL (HCR_EL2; zero for EL1) |
| 72 | 8 | EL2_TRANSLATION_CONTROL (VTCR_EL2; zero for EL1 or stage-2 inactive) |
| 80 | 8 | EL2_TRANSLATION_ROOT (VTTBR_EL2; zero for EL1 or stage-2 inactive) |
| 88 | 2 | PHYSICAL_ADDRESS_BITS |
| 90 | 2 | VIRTUAL_ADDRESS_BITS |
| 92 | 2 | GRANULE_ID |
| 94 | 2 | EL2_AVAILABILITY_STATE |
| 96 | 4 | CACHE_MAINTENANCE_STATE |
| 100 | 8 | CPACR_EL1 |
| 108 | 8 | CPTR_EL2 (zero for EL1) |
| 116 | 8 | SPSEL |
| 124 | 2 | GUEST_PHYSICAL_ADDRESS_BITS (IPA width; zero for non-guest) |
| 126 | 2 | RESERVED |

CURRENTEL is the raw architectural register value; bits [3:2] MUST equal 0b01 for EL1 and 0b10 for EL2. The EL1 profiles require EL1 (privilege_level=1); the EL2 profiles require EL2 (privilege_level=2). entry_profile_id 0x00020001 requires BCR execution_environment BARE_METAL and translation_regime_id 1; 0x00020003 requires GUEST and translation_regime_id 3; 0x00020002 requires BARE_METAL and translation_regime_id 2; 0x00020004 requires BARE_METAL with translation_state DISABLED and translation_regime_id zero; 0x00020005 requires BARE_METAL with translation_state DISABLED and translation_regime_id zero. execution_mode MUST match the selected EL. DAIF.I and DAIF.F MUST be set in both initial profiles. architecture_state_kind MUST equal architecture_id, and architecture_state_size MUST equal 128. The common translation fields MUST match the active ELx translation registers. SCTLR_ELx.M MUST be set when translation_state is ENABLED and clear when translation_state is DISABLED. SCTLR_ELx.EE MUST be clear so the current exception level uses little-endian data accesses. root_pointer, entry_address, stack_base, stack_pointer, stack_base + stack_length - 1, and VBAR_ELx MUST be valid untagged addresses in the active ELx address space and conform to the active T0SZ/T1SZ ranges. VBAR_ELx MUST be 2 KiB aligned and interpreted in the active ELx address space. The complete 2 KiB vector table MUST be mapped, readable, executable, and covered by a critical MEMORY RDR with READ|EXECUTE in KERNEL_VIRTUAL when translation is enabled, or SYSTEM_PHYSICAL when disabled. Every vector entry required by the selected profile MUST contain a valid handler. For every EL1 profile, EL2_CONTROL, EL2_TRANSLATION_CONTROL, EL2_TRANSLATION_ROOT, and CPTR_EL2 MUST be zero: EL1 cannot directly read the EL2 register bank, and the guest-visible handoff MUST NOT expose hypervisor-private stage-2 tables or control state. For EL1 with BCR execution_environment BARE_METAL, EL2_AVAILABILITY_STATE MUST be EL2_UNAVAILABLE or EL2_AVAILABLE_STAGE2_DISABLED according to the platform state. Profile 0x00020001 requires translation enabled with regime 1; profile 0x00020004 requires translation disabled with regime zero. For EL1 with BCR execution_environment GUEST, EL2_AVAILABILITY_STATE MUST be EL2_STAGE2_ACTIVE and translation_regime_id MUST be 3; the guest's stage-1 TTBR root is in GUEST_PHYSICAL, and translation_resources contains all guest-visible stage-1 tables only. Stage-2 translation is performed by the hypervisor, is not addressable by the guest, and MUST NOT be represented as guest RDR resources. For EL2 entry, BCR execution_environment MUST be BARE_METAL and EL2_AVAILABILITY_STATE MUST be EL2_AVAILABLE_STAGE2_DISABLED. Profile 0x00020002 requires translation enabled with regime 2; profile 0x00020005 requires translation disabled with regime zero. For EL2 entry, EL2_CONTROL and CPTR_EL2 report actual active EL2 state; HCR_EL2.VM MUST be clear and stage-2 fields MUST be zero because the initial EL2 profile does not enable stage-2 translation. In both initial EL2 profiles HCR_EL2.E2H MUST be zero and HCR_EL2.TGE MUST be zero. This baseline therefore uses the non-VHE EL2 translation regime, with TTBR0_EL2 as the sole active stage-1 root; no TTBR1-based upper translation regime is supported by these profile IDs. VHE/EL2&0 semantics are not supported and require a separately registered profile. The same E2H/TGE restrictions apply when SCTLR_EL2.M is clear. SPSEL is the raw SPSel bit and MUST equal 1 in the initial profiles, selecting SP_ELx; common stack_pointer MUST equal that active stack pointer. CPACR_EL1 and CPTR_EL2 MUST report relevant FP/SIMD/SVE/SME access controls exactly as observed at entry; the common NOT_READY state does not imply that those facilities are hardware-trapped. EL2_AVAILABILITY_STATE values are 1 EL2_UNAVAILABLE, 2 EL2_AVAILABLE_STAGE2_DISABLED, 3 EL2_STAGE2_ACTIVE, 4 PLATFORM_DEFINED. This field reports EL2/stage-2 availability only; it is not an exception-routing bitmap. Exact exception routing and higher-level handler guarantees are defined by the selected entry profile and the common exception_state contract. CACHE_MAINTENANCE_STATE values are 1 PRODUCER_PERFORMED_REQUIRED_MAINTENANCE, 2 COHERENT_NO_MAINTENANCE_REQUIRED, 3 PROFILE_DEFINED. Initial AArch64 profiles MUST use 1 or 2; value 3 is valid only when a registered profile extension defines the exact maintenance contract. For AArch64, GRANULE_ID MUST be zero when translation is disabled and MUST match translation_granule_id when translation is enabled. When translation is enabled, PHYSICAL_ADDRESS_BITS MUST match the effective width selected by TCR_ELx.IPS, and VIRTUAL_ADDRESS_BITS MUST match the active T0SZ/T1SZ ranges; when translation is disabled, VIRTUAL_ADDRESS_BITS MUST be zero and PHYSICAL_ADDRESS_BITS MUST report the implemented physical-address width from ID_AA64MMFR0_EL1.PARange. Common address_width_bits MUST equal VIRTUAL_ADDRESS_BITS when translation is enabled and PHYSICAL_ADDRESS_BITS when disabled. For regime 3, stage-2 granule and address-width details are hypervisor-private and are outside the guest-visible CHP contract; the common fields describe the guest-visible stage-1 regime only. GUEST_PHYSICAL_ADDRESS_BITS MUST nevertheless report the guest IPA width configured by the hypervisor's stage-2 translation regime. The guest producer obtains this value from a defined hypervisor/virtual-platform contract; it MUST NOT attempt to read EL2-only VTCR_EL2 or infer the width from TCR_EL1.IPS. All guest-visible GUEST_PHYSICAL RDR extents and stage-1 table addresses MUST fit within this IPA width. The value MUST be non-zero for the guest profile and MUST be zero for every non-guest AArch64 profile. It is obtained from the hypervisor contract and describes the guest IPA width; it is not a claim about host physical-address width. Security state and exception routing MUST be explicit. The kernel MUST install its own VBAR and exception stacks before unmasking exception classes.

#### 7.2.4. RISC-V64 architecture-state block

architecture_state_kind = 3. Register slots are interpreted by the selected S-mode or M-mode profile; inapplicable slots MUST be zero.

| Block offset | Size | Field |
|---:|---:|---|
| 0 | 2 | XLEN (64) |
| 2 | 2 | PRIVILEGE_MODE (1 S; 3 M) |
| 4 | 2 | SATP_MODE (zero if translation disabled) |
| 6 | 2 | VIRTUALIZATION_STATE (1 NON_VIRTUALIZED; 2 GUEST) |
| 8 | 8 | STATUS_REG (sstatus or mstatus) |
| 16 | 8 | INTERRUPT_ENABLE_REG (sie or mie) |
| 24 | 8 | INTERRUPT_PENDING_REG (sip or mip) |
| 32 | 8 | TRAP_VECTOR_REG (stvec or mtvec) |
| 40 | 8 | TRANSLATION_REG (raw SATP in S-mode; zero in M-mode) |
| 48 | 8 | EXCEPTION_DELEGATION_REG (actual medeleg; zero only if not implemented) |
| 56 | 8 | INTERRUPT_DELEGATION_REG (actual mideleg; zero only if not implemented) |
| 64 | 8 | VIRTUAL_STATUS_REG (hstatus; zero if not virtualized) |
| 72 | 8 | GUEST_TRANSLATION_REG (hgatp; zero if not virtualized) |
| 80 | 8 | VIRTUAL_SUPERVISOR_STATUS (vsstatus; zero if not virtualized) |
| 88 | 8 | VIRTUAL_SUPERVISOR_INTERRUPT_ENABLE (vsie; zero if not virtualized) |
| 96 | 8 | VIRTUAL_SUPERVISOR_TRAP_VECTOR (vstvec; zero if not virtualized) |
| 104 | 2 | PHYSICAL_ADDRESS_BITS |
| 106 | 2 | VIRTUAL_ADDRESS_BITS |
| 108 | 2 | ISA_PROFILE_ID |
| 110 | 2 | CACHE_COHERENCY_STATE |
| 112 | 2 | DELEGATION_OBSERVATION_STATE |
| 114 | 2 | DELEGATION_SOURCE_CLASS |
| 116 | 4 | DELEGATION_SOURCE_REGISTRY_ID |
| 120 | 4 | DELEGATION_SOURCE_ID |
| 124 | 4 | DELEGATION_IMPLEMENTATION_FLAGS |

For S-mode, privilege MUST equal 1, execution_mode MUST equal S_MODE, XLEN 64, sstatus.SIE and sstatus.SBE MUST be clear, and VIRTUALIZATION_STATE MUST equal NON_VIRTUALIZED (1); BCR execution_environment MUST be BARE_METAL. When SATP.MODE is Bare (0), translation_state MUST be DISABLED and entry_profile_id MUST equal 0x00030001; for Sv39 (8), Sv48 (9), and Sv57 (10), translation_state MUST be ENABLED and entry_profile_id MUST equal 0x00030002, 0x00030003, and 0x00030004 respectively. For M-mode, privilege MUST equal 3, execution_mode MUST equal M_MODE, mstatus.MIE and mstatus.MBE MUST be clear, and VIRTUALIZATION_STATE MUST equal NON_VIRTUALIZED; BCR execution_environment MUST be BARE_METAL and entry_profile_id MUST equal 0x00030005. For S-mode with translation enabled, translation_root_address MUST equal the SATP PPN field shifted by 12; translation_granule_id identifies the 4 KiB base page-table granule. For M-mode, privilege MUST equal 3, XLEN 64, translation MUST be disabled, SATP_MODE and TRANSLATION_REG MUST be zero, VIRTUAL_ADDRESS_BITS MUST be zero, and mstatus.MIE MUST be clear. EXCEPTION_DELEGATION_REG and INTERRUPT_DELEGATION_REG MUST report the actual medeleg/mideleg values when the corresponding CSRs are implemented; zero is a valid actual register value and MUST NOT be interpreted as proof of non-implementation. DELEGATION_IMPLEMENTATION_FLAGS bit 0 indicates that medeleg is implemented and bit 1 indicates that mideleg is implemented; all other bits MUST be zero. When a corresponding CSR is not implemented, its flag MUST be clear and its value field MUST be zero. When implemented, its flag MUST be set and its value field MUST contain the actual CSR value, including zero if that is what the CSR reads. For M-mode entry the producer reads these CSRs directly. For S-mode entry the S-mode execution context cannot read the M-mode delegation CSRs: the values MUST be captured by the M-mode firmware/boot stage or another component with machine privilege before the transition to S-mode, then carried unchanged in the EPD. An S-mode-only adapter MUST NOT synthesize zero or claim the profile if it cannot obtain authoritative pre-transition values. The producer MUST identify the source of this observation in DELEGATION_SOURCE_CLASS, DELEGATION_SOURCE_REGISTRY_ID, and DELEGATION_SOURCE_ID; these EPD fields are distinct from the BCR's immediate-producer identity and do not confer trust. The platform binding MUST define how the captured values are transported to the S-mode producer. If a platform cannot provide the required values, it MUST use a separately registered profile whose delegation contract does not require reporting those CSRs. DELEGATION_OBSERVATION_STATE values are 1 DIRECT_M_MODE_READ, 2 CAPTURED_BY_M_MODE_COMPONENT, and 3 REGISTERED_PLATFORM_CONTRACT. DELEGATION_SOURCE_CLASS uses the BCR producer_class registry (1 FIRMWARE, 2 BOOTLOADER, 4 PREVIOUS_KERNEL, 6 FIXED_PLATFORM); DELEGATION_SOURCE_REGISTRY_ID and DELEGATION_SOURCE_ID identify that source under the producer registry. For M-mode entry, state MUST be 1 and source class/registry/ID MUST be zero. For S-mode entry, state MUST be 2 or 3, source class MUST identify the M-mode capture component or platform authority, and source registry/ID MUST be non-zero; state 2 requires a source class identifying firmware, bootloader, previous kernel, or fixed platform, while state 3 requires source class FIXED_PLATFORM and a registered platform contract. State 0 and all other values are invalid/reserved. The captured values, implementation flags, and observation-source fields MUST be transferred as one indivisible observation for the same hart and same boot transition. The M-mode authority MUST capture the values after its final configuration of delegation and MUST guarantee that no intervening component changes medeleg/mideleg before S-mode entry. A producer MUST reject mismatched, missing, cross-hart, or stale captures. In S-mode, SATP mode values are 0 (Bare), 8 (Sv39), 9 (Sv48), or 10 (Sv57); any other mode is rejected unless a registered profile extension defines it. For Sv39/Sv48/Sv57, address_width_bits MUST equal 39/48/57 respectively and VIRTUAL_ADDRESS_BITS MUST equal that same value; for Bare, address_width_bits MUST describe the physical address width and VIRTUAL_ADDRESS_BITS MUST be zero. PHYSICAL_ADDRESS_BITS MUST be established by the selected RISC-V platform binding; if the producer cannot establish it, the producer MUST NOT claim the initial profile. When enabled, translation_regime_id MUST equal the SATP mode value; when Bare, translation_state MUST be DISABLED and translation_regime_id zero. In S-mode Bare, SATP_MODE MUST be zero; TRANSLATION_REG still carries the actual SATP value, whose PPN/ASID fields are ignored when MODE is Bare. For Sv39/Sv48/Sv57, root_pointer, entry_address, stack_base, stack_pointer, stack_base + stack_length - 1, and the trap-vector base MUST be canonical virtual addresses under the corresponding sign-extension rule; for Bare/M-mode they MUST fit within PHYSICAL_ADDRESS_BITS. TRAP_VECTOR_REG MUST use Direct mode in the initial profiles; its base address (all mode bits removed) MUST be 4-byte aligned and interpreted in the active privilege/address-translation context. It MUST be mapped executable and covered by a critical MEMORY RDR with READ|EXECUTE in KERNEL_VIRTUAL when S-mode translation is enabled, or SYSTEM_PHYSICAL when translation is disabled (including all M-mode entry). The producer-provided trap handler MUST safely handle synchronous exceptions until the kernel installs its own trap vector. For each implemented RISC-V FP or vector extension, the corresponding FS or VS field in STATUS_REG MUST be Off (0) in the initial profiles; when an extension is not implemented, its status field MUST be zero. For M-mode, mstatus.MPRV MUST be zero and mstatus.MPP MUST equal M (3); the initial M-mode profile MUST NOT enter with effective lower-privilege data accesses. The platform binding MUST guarantee that all mandatory kernel, stack, handoff, and trap-handler memory is accessible with the permissions required at M-mode. For S-mode, the platform binding MUST guarantee that all mandatory memory is accessible under the active PMP/PMA policy; the S-mode producer MUST NOT infer accessibility merely from a physical address being present in an RDR. If PMP configuration is controlled by M-mode, the M-mode authority MUST establish and retain permissions sufficient for the kernel's mandatory resources until the kernel has installed its own memory-protection policy. Translation registers MUST match common translation fields. Delegation and virtualization fields MUST reflect actual routing. ISA_PROFILE_ID uses the UBS RISC-V ISA profile registry: 1 RV64I_M_MODE_BASE, 2 RV64I_S_MODE_BASE, 3 RVA20S64, 4 RVA22S64, 5 RVA23S64, 6 RVA20U64, 7 RVA22U64, 8 RVA23U64; these numeric values are UBS-local identifiers, not RISC-V architectural encodings. S-mode profiles MUST use values 2-5 or a registered profile that explicitly includes S-mode and the required supervisor extensions. Values 6-8 are user-mode profiles and MUST NOT be used to claim S-mode kernel compatibility. M-mode profiles MUST use value 1 or a separately registered M-mode profile; S-mode profile IDs MUST NOT be treated as M-mode baselines. The selected profile MUST satisfy the kernel image's minimum ISA and privilege-mode requirements. The selected ISA profile MUST satisfy the kernel image's minimum ISA requirements. CACHE_COHERENCY_STATE values are 1 COHERENT_CPU_HARTS, 2 NON_COHERENT_REQUIRES_PLATFORM_SYNC, 3 UNKNOWN; a profile requiring coherent access MUST reject 2 or 3 unless its platform binding supplies the required synchronization contract. The kernel MUST establish its own trap vector and interrupt policy before enabling interrupts.

#### 7.2.4.1. RISC-V ISA profile registry semantics

The identifiers in ISA_PROFILE_ID are UBS registry values. They are not the profile version numbers or bit encodings defined by RISC-V International. UBS values 3, 4, and 5 name the supervisor application-processor profiles RVA20S64, RVA22S64, and RVA23S64 respectively; values 6, 7, and 8 name the corresponding user profiles RVA20U64, RVA22U64, and RVA23U64. An S-mode kernel entry MUST select an S-capable profile. A U-profile MUST NOT be used as evidence that S-mode, supervisor CSRs, or supervisor extensions are implemented. The baseline value RV64I_S_MODE_BASE is a UBS minimum contract and does not claim conformance to an RVA application-processor profile.

#### 7.2.4.2. Guest address-space interpretation

For x86_64 GUEST, EPD PHYSICAL_ADDRESS_BITS is the guest-physical address width supplied by the hypervisor/virtual CPU contract, and all guest-visible physical extents are GUEST_PHYSICAL. The producer MUST NOT export host physical addresses, host CR3, host encryption metadata, or host page-table resources. For AArch64 EL1 GUEST, GUEST_PHYSICAL_ADDRESS_BITS is the IPA width selected by the hypervisor's stage-2 regime. Stage-2 tables and controls remain private to the hypervisor. For all guest profiles, the guest kernel sees only its own guest-physical address space; it MUST NOT assume that a guest-physical address equals a host-physical address.

#### 7.2.5. Initial entry-profile registry

Candidate profile IDs, each revision 1.0:

| Architecture ID | Entry profile ID | Name | Required state |
|---:|---:|---|---|
| 1 | 0x00010001 | X86_64_LONG_MODE_CPL0_BARE_METAL | IA-32e, paging on, CPL0, RDI=root, IF=0, BARE_METAL |
| 1 | 0x00010002 | X86_64_LONG_MODE_CPL0_GUEST | IA-32e, paging on, CPL0, RDI=root, IF=0, GUEST |
| 2 | 0x00020001 | AARCH64_EL1_BARE_METAL | EL1, X0=root, IRQ/FIQ masked, BARE_METAL |
| 2 | 0x00020002 | AARCH64_EL2_BARE_METAL | EL2, X0=root, IRQ/FIQ masked, BARE_METAL |
| 2 | 0x00020003 | AARCH64_EL1_GUEST | EL1 guest, X0=root, IRQ/FIQ masked, hypervisor stage-2 active |
| 2 | 0x00020004 | AARCH64_EL1_BARE_METAL_MMU_OFF | EL1, X0=root, IRQ/FIQ masked, MMU off |
| 2 | 0x00020005 | AARCH64_EL2_BARE_METAL_MMU_OFF | EL2, X0=root, IRQ/FIQ masked, MMU off |
| 3 | 0x00030001 | RISCV64_S_MODE_BARE | S-mode, SATP Bare, a0=root, a1=hart ID, S interrupts disabled |
| 3 | 0x00030002 | RISCV64_S_MODE_SV39 | S-mode, Sv39, a0=root, a1=hart ID, S interrupts disabled |
| 3 | 0x00030003 | RISCV64_S_MODE_SV48 | S-mode, Sv48, a0=root, a1=hart ID, S interrupts disabled |
| 3 | 0x00030004 | RISCV64_S_MODE_SV57 | S-mode, Sv57, a0=root, a1=hart ID, S interrupts disabled |
| 3 | 0x00030005 | RISCV64_M_MODE_BARE | M-mode, translation off, a0=root, a1=hart ID, M interrupts disabled |

All initial profiles MUST set endianness=LITTLE_ENDIAN, interrupt_state=PROFILE_MASKED_SOURCES, exception_state=PROFILE_DEFINED_EARLY_EXCEPTION_STATE, cache_state=PRODUCER_SYNCHRONIZED_FOR_ENTRY, fp_state=NOT_READY_KERNEL_MUST_INITIALIZE, and vector_state=NOT_READY_KERNEL_MUST_INITIALIZE. vector_state describes SIMD/vector execution-unit register state, not the exception vector base/table. fp_state and vector_state are software readiness guarantees and do not, by themselves, promise that hardware access is trapped; initial kernel code MUST NOT execute FP/SIMD/vector instructions until it has initialized the relevant control and context state. Architecture-specific access-control fields MUST report the actual entry state. PROFILE_DEFINED_EARLY_EXCEPTION_STATE means every synchronous exception that may arise before the kernel installs its own vectors, and every architecturally possible unmasked asynchronous event, is either delivered to a valid producer-provided handler with mapped executable code and a valid stack, or is explicitly routed by the selected architecture/platform profile to a higher-privilege or platform authority whose handler remains valid. For x86_64, IDT vectors 0-31 MUST all be valid present 64-bit interrupt gates with valid targets and the IST assignments defined by the x86_64 entry ABI supplement; NMI uses vector 2 and machine check uses vector 18, and the platform binding MUST define any platform-specific NMI/MCE routing. For AArch64, all 16 architectural vector slots in the active 2 KiB VBAR table MUST contain valid branch/handler entries for the selected current-EL and stack-pointer groups; the producer MUST state the routing of SError and debug exceptions, which DAIF does not universally mask. For RISC-V64, the initial profile requires Direct-mode stvec/mtvec and a valid synchronous-exception handler; SIE/MIE and the corresponding individual enable register MUST be clear, while pending interrupt state may remain set but MUST NOT be delivered to the current privilege level before the kernel installs its trap policy. Events delegated away from the current privilege level MUST have an explicitly identified higher-level authority and a handler/resource lifetime contract. Current-level vector/table storage and handler code MUST be represented by critical RDRs with READ and, for handler code, EXECUTE rights; their ownership and lifetime MUST cover the interval until the kernel installs and activates its own exception handling. Events routed to a higher authority remain under that authority's resource and lifetime contract and MUST NOT be misrepresented as guest-visible resources. A producer MUST NOT claim this state if an early exception could enter an invalid, unmapped, or reclaimed handler or be routed to an undeclared authority. coherency_state MUST accurately report ENTRY_DATA_VISIBLE_TO_BOOT_CPU or ARCHITECTURALLY_COHERENT. Initial profiles require producer-established instruction/data visibility to the boot CPU. Initial AArch64 profiles require NON_SECURE_OR_NORMAL_WORLD security state. Initial x86_64 and RISC-V64 profiles use NOT_APPLICABLE security state. Initial RISC-V profiles require V=0 (NON_VIRTUALIZED) and do not enter in VS-mode. This does not require the H extension to be absent: an implementation may support H and execute the kernel in HS-mode with V=0. In that case the handoff remains a non-guest S-mode entry. The hstatus/hgatp/vs* slots are context fields and MUST be zero when no VS guest context is active; zero in those slots means not represented/not applicable, not that the underlying H-extension CSRs were read and found architecturally zero. A VS-mode guest entry requires a separately registered profile with explicit VS-stage-1 and hypervisor-stage-2 semantics. FP and vector states MUST be NOT_READY_KERNEL_MUST_INITIALIZE unless a future profile explicitly specifies otherwise. No profile promises all asynchronous events disabled: x86 NMI/machine-check, AArch64 SError/debug, and platform-routed RISC-V events remain possible under their respective bindings.

Root register convention: x86_64 RDI; AArch64 X0; RISC-V64 a0. The x86_64 entry_profile_id MUST select the BARE_METAL or GUEST variant and BCR execution_environment MUST match it. AArch64 EL1 likewise selects the BARE_METAL or GUEST profile variant; the guest variant requires active hypervisor stage-2 translation. AArch64 EL2 and all initial RISC-V profiles require BARE_METAL. RISC-V64 a1 carries the boot hart ID and MUST equal BPIR.identifier_value. For AArch64, the selected namespace value MUST equal MPIDR_EL1 masked by 0x000000FF00FFFFFF. x86_64 BPIR MUST match the APIC ID obtained using the supported CPUID topology/ID mechanism. AArch64 BPIR MUST match MPIDR_EL1 under its registered namespace. The transfer is a non-returning jump with no return address. The incoming stack pointer is 16-byte aligned at the first kernel instruction for all initial profiles. Stack and root addresses MUST be interpreted in the active CPU address space, not inferred from their numeric values.

#### 7.2.6. Cross-record validation

The EPD architecture and binding revision MUST equal the root. architecture_state_kind MUST equal the EPD architecture_id, and architecture_state_size MUST equal 128. Its entry_profile_id, entry_profile_major, and entry_profile_minor MUST exactly equal the corresponding root fields and identify a supported entry profile revision. architecture_binding_revision candidate value 1 identifies revision 1 of each common architecture binding. The root pointer MUST equal the architecture argument register; the entry address MUST equal KAD and the actual program counter. Stack and translation resource references MUST resolve to critical RDRs of compatible kind, address space, extent, access, ownership, and lifetime. The consumer MUST NOT assume producer page tables are suitable for long-term kernel use merely because they are described. For x86_64 GUEST, PHYSICAL_ADDRESS_BITS MUST describe the guest-physical width and every guest physical resource/table extent MUST use GUEST_PHYSICAL; host physical addresses and host translation structures MUST NOT appear. For AArch64 EL1 GUEST, GUEST_PHYSICAL_ADDRESS_BITS MUST be non-zero and every guest-visible physical extent MUST fit within the declared IPA width; it MUST be zero for non-guest AArch64 profiles. For RISC-V S-mode, DELEGATION_IMPLEMENTATION_FLAGS MUST agree with the implementation state of medeleg/mideleg, and DELEGATION_OBSERVATION_STATE/source fields MUST satisfy the S-mode capture contract; M-mode direct observations MUST use state 1 with zero source fields. The consumer MUST reject contradictions between the profile, EPD fields, BCR execution environment, and address-space/resource declarations.

### 7.3. Boot Processor Identity Record (BPIR) — candidate schema

The BPIR is mandatory core type 3. Exactly one MUST exist and it MUST be critical. Schema revision: 1.0. It identifies the processor executing the entry instruction using a native architecture namespace and explicit scope, never a dense logical CPU index. Its fixed payload is 44 bytes at [24,68); minimum record_size is 68 bytes.

| Offset | Size | Field | Meaning |
|---:|---:|---|---|
| 24 | 2 | architecture_id | MUST equal root architecture |
| 26 | 2 | identifier_kind | Architecture identifier kind |
| 28 | 4 | namespace_registry_id | 1 is common UBS processor-ID registry |
| 32 | 4 | namespace_id | Identifier namespace |
| 36 | 2 | namespace_version | Registry version |
| 38 | 2 | identifier_width_bits | 32 or 64 for initial namespaces |
| 40 | 2 | scope_kind | Uniqueness scope |
| 42 | 2 | flags | Zero in schema 1.0 |
| 44 | 8 | identifier_value | Opaque hardware/virtual processor ID |
| 52 | 8 | scope_id | Domain scope; zero only for MACHINE |
| 60 | 4 | processor_record_instance_id | Optional matching Processor record; zero if no inventory |
| 64 | 4 | reserved | Zero |

Common namespace registry 1, version 1: namespace 1 X86_APIC_ID (32 bits); namespace 2 AARCH64_MPIDR_AFFINITY (64 bits, MPIDR_EL1 affinity identity with non-identity/reserved bits masked per registry); namespace 3 RISCV_HART_ID (64 bits, platform-defined hart ID). For registry 1, identifier_kind MUST equal namespace_id and architecture_id MUST map to exactly one corresponding namespace: x86_64 to 1, AArch64 to 2, and RISC-V64 to 3. AArch64 MPIDR affinity value is MPIDR_EL1 masked with 0x000000FF00FFFFFF, retaining Aff3, Aff2, Aff1, and Aff0 only. For x86_64, after checking CPUID.00H:EAX, use CPUID leaf 0x1F when its first topology subleaf is valid; otherwise use leaf 0x0B when its first topology subleaf is valid. A first topology subleaf is valid when ECX[15:8] (level type) and EBX[15:0] (logical-processor count at that level) are both non-zero. The selected topology leaf's EDX value is the 32-bit x2APIC ID. If neither topology leaf is available/valid and IA32_APIC_BASE indicates x2APIC mode, read IA32_X2APIC_APICID (MSR 0x802); otherwise use the 8-bit initial APIC ID field from CPUID.01H:EBX[31:24], zero-extended. The producer MUST reject the profile if the selected method cannot establish an identifier unique within the declared BPIR scope. RISC-V uses the platform hart ID supplied in a1.

scope_kind: 1 MACHINE (scope_id zero), 2 GUEST, 3 PLATFORM_DOMAIN, 4 HYPERVISOR_DOMAIN (scope_id non-zero); BPIR scope_kind MUST agree with BCR execution_environment and the selected architecture profile: BARE_METAL uses MACHINE or the declared platform domain; GUEST uses GUEST or HYPERVISOR_DOMAIN. zero invalid, 5-0x7FFF reserved, 0x8000-0xFFFF extension. Scope IDs are meaningful only within the selected namespace/profile and do not create global machine identity. The selected namespace MUST guarantee that identifier_value uniquely identifies one processor within the declared scope at handoff; if it cannot, the producer MUST select another supported namespace or reject the profile. identifier_value MUST fit within identifier_width_bits; for 32-bit identifiers, upper 32 bits MUST be zero. If a supported processor-inventory record family is present, processor_record_instance_id MUST be non-zero and MUST resolve to exactly one Processor record defined by that schema/extension, with matching namespace, value, and scope. If no supported processor inventory is present, processor_record_instance_id MUST be zero. A producer MUST NOT invent a generic Processor record type that is not registered. The identity MUST match the actual executing processor under the selected profile. If a reliable ID cannot be established, the producer cannot claim an initial profile requiring that identity.

### 7.8. Resource Description Record (RDR) — candidate schema

This section defines the first field-level wire schema. It is normative only after the ABI draft is explicitly frozen; until then, numeric enum assignments are provisional. One RDR describes exactly one resource identity. A resource with multiple independently meaningful extents MUST be represented by multiple resource records linked by typed relationships, not by treating a discontiguous span as contiguous.

#### 7.8.1. Fixed payload

The RDR has a fixed 112-byte payload immediately following the 24-byte common record header. Therefore its minimum record_size is 136 bytes. All offsets below are relative to the beginning of the RDR record, including its common header. The fixed payload occupies record offsets [24, 136).

| Record offset | Size | Field | Meaning |
|---:|---:|---|---|
| 24 | 8 | resource_id | Non-zero u64 identity, unique across all RDRs in this handoff |
| 32 | 2 | resource_kind | Fundamental resource class |
| 34 | 2 | locator_kind | Tagged locator representation |
| 36 | 2 | address_space_id | Address-space registry ID; zero only where locator kind says no address space |
| 38 | 2 | unit_id | Unit of base/length for range locators |
| 40 | 8 | locator_base | Range start or identifier-range first value; zero for locator forms that do not use it |
| 48 | 8 | locator_length | Range length/count; zero only for locator forms that do not use it |
| 56 | 2 | classification | Semantic classification independent of resource_kind |
| 58 | 2 | ownership_state | Ownership at the handoff boundary |
| 60 | 4 | access_flags | Rights granted to the kernel consumer |
| 64 | 2 | sharing_policy | Sharing and conflict semantics |
| 66 | 2 | lifetime_class | Reclamation class |
| 68 | 2 | release_event | Event that ends a conditional lifetime |
| 70 | 2 | owner_kind | Namespace/class of current controlling authority |
| 72 | 8 | owner_id | Authority identifier in owner_kind namespace; zero only for owner_kind NONE |
| 80 | 4 | consumer_scope_id | Consumer/access-domain scope; zero means the CHP kernel consumer |
| 84 | 4 | resource_flags | Defined resource properties |
| 88 | 8 | alignment | Required base alignment in locator units; zero means no additional alignment guarantee |
| 96 | 8 | granularity | Minimum allocation/release granularity in locator units; zero means unspecified/not applicable |
| 104 | 8 | attributes_offset | Record-relative offset to attribute TLV sequence; zero if empty |
| 112 | 8 | attributes_length | Byte length of attribute TLV sequence |
| 120 | 8 | relationships_offset | Record-relative offset to relationship array; zero if empty |
| 128 | 4 | relationships_count | Number of relationship entries |
| 132 | 2 | relationship_entry_size | MUST be 24 when count is non-zero; zero when count is zero |
| 134 | 2 | reserved | MUST be zero |

All fields are little-endian. The common record header's record_size bounds the fixed payload and all variable data. The producer MUST set reserved and unused fields to zero. A consumer MUST reject invalid enum values for core-defined fields, invalid field combinations, non-zero reserved fields, and any variable-data range outside [136, record_size).

#### 7.8.2. Resource identity and cardinality

resource_id is distinct from the common record instance_id. instance_id identifies this metadata record and is used for generic record references. resource_id identifies the resource itself and is used by resource relationships and references from other resource-aware schemas.

resource_id MUST be non-zero and unique among all Resource Description records in the handoff. A consumer MUST reject duplicate resource_id values. An RDR that backs the KAD, a REQUIRED RAD, the active stack, the handoff root/records, active translation structures, or any other mandatory CHP guarantee MUST have CRITICAL set. An RDR that is purely optional and is not needed to resolve any mandatory reference MAY be non-critical. A mandatory reference MUST NOT rely on a non-critical RDR. A resource reference MUST identify a resource_id, not an RDR instance_id, unless the referring field explicitly says record_instance_id.

Resource IDs are local to one handoff snapshot. They are not persistent hardware identifiers and MUST NOT be assumed stable across boots.

#### 7.8.3. Resource-kind registry

Candidate core values:

| Value | Name | Meaning |
|---:|---|---|
| 0 | INVALID | Never valid in a producer record |
| 1 | MEMORY | CPU-addressable memory resource |
| 2 | IO_RANGE | Architecture/platform I/O address or port range |
| 3 | INTERRUPT | Interrupt vector, line, or controller allocation |
| 4 | DMA_CONSTRAINT | Device DMA addressability or constraint resource |
| 5 | PROCESSOR_FACILITY | Processor-local or processor-associated facility |
| 6 | PLATFORM_RESOURCE | Platform-defined resource with a registered locator/attribute contract |
| 7-0x7FFF | Reserved | MUST be rejected when used |
| 0x8000-0xFFFF | Extension | Defined by a registered extension namespace; unknown critical semantics MUST be rejected |

Resource kind describes what the resource fundamentally is. It MUST NOT be used as a substitute for classification, address space, attributes, ownership, or availability.

#### 7.8.4. Locator kinds and units

Candidate locator kinds:

| Value | Name | Required fields | Semantics |
|---:|---|---|---|
| 0 | INVALID | — | Invalid |
| 1 | ADDRESS_RANGE | address_space_id, unit_id, base, length | Half-open address range [base, base + length) |
| 2 | IDENTIFIER_RANGE | unit_id, base, length | Half-open numeric identifier range |
| 3 | RESERVED_OPAQUE_BYTES | — | Not supported in candidate ABI 1.0; MUST be rejected |
| 4 | OPAQUE_ID | base as opaque u64 token, address_space_id=0, unit_id=0, length=0 | Opaque scalar identifier, meaningful only under the resource-kind contract |
| 5-0x7FFF | Reserved | — | MUST be rejected |
| 0x8000-0xFFFF | Extension | Extension-defined | Requires the corresponding registered locator definition |

For ADDRESS_RANGE, address_space_id MUST be non-zero, unit_id MUST match the unit defined by that address-space registry entry, and locator_length MUST be non-zero. SYSTEM_PHYSICAL, GUEST_PHYSICAL, KERNEL_VIRTUAL, and DEVICE_ADDRESS use BYTE; IO_PORT uses IO_PORT. The endpoint is computed with checked addition in the declared unit; overflow MUST reject the handoff. For IDENTIFIER_RANGE, address_space_id MUST be zero, unit_id MUST identify the identifier namespace/unit (for example INTERRUPT_ID), and locator_length MUST be non-zero. OPAQUE_ID MUST NOT be treated as an address. For range locators, a non-zero alignment requires locator_base to be an exact multiple of alignment; a non-zero granularity requires both locator_base and locator_length to be exact multiples of granularity. OPAQUE_ID MUST have alignment and granularity zero. Opaque byte-sequence locators are intentionally deferred until a distinct locator-data offset/length pair is added; attributes_offset MUST never be overloaded for locator bytes.

Candidate unit IDs:

| Value | Unit |
|---:|---|
| 0 | NONE |
| 1 | BYTE |
| 2 | INTERRUPT_ID |
| 3 | IO_PORT |
| 4-0x7FFF | Reserved |
| 0x8000-0xFFFF | Extension-defined |

A range length is a count of units, never an inclusive end. For BYTE ranges, length is bytes. Address-space and unit combinations not explicitly defined by the common registry require a supported extension. The ABI does not permit a single range record to encode a discontiguous extent.

#### 7.8.5. Address-space registry

Candidate common address-space IDs:

| Value | Name | Meaning |
|---:|---|---|
| 0 | NONE | No address space; valid only for non-address locators |
| 1 | SYSTEM_PHYSICAL | Physical address space visible to the current bare-metal kernel |
| 2 | GUEST_PHYSICAL | Guest-physical address space visible to a virtual machine guest |
| 3 | KERNEL_VIRTUAL | Virtual address space of the consumer kernel; meaningful only with the applicable entry/address-space context |
| 4 | IO_PORT | Port-I/O address space |
| 5 | DEVICE_ADDRESS | Device/DMA address space; not interchangeable with CPU physical addresses |
| 6-0x7FFF | Reserved | MUST be rejected |
| 0x8000-0xFFFF | Extension | Platform/architecture registered address-space definitions |

A producer MUST choose the address-space ID that describes the actual locator, not the address format used by its own firmware or loader. SYSTEM_PHYSICAL and GUEST_PHYSICAL are mutually distinct. DEVICE_ADDRESS MUST NOT be mapped or dereferenced as a CPU physical address without a separate explicit translation contract. An extension-defined address space is not safely consumable by a generic kernel unless that extension is supported.

#### 7.8.6. Classification registry

Candidate classification values:

| Value | Name | Meaning |
|---:|---|---|
| 0 | UNKNOWN | Classification genuinely unknown; never implies availability |
| 1 | USABLE_RAM | Ordinary volatile RAM; still subject to ownership, access, and lifetime |
| 2 | RESERVED_RAM | RAM withheld from general allocation |
| 3 | BOOT_ALLOCATION | Memory assigned to an object or operation for this boot |
| 4 | FIRMWARE_OWNED | Resource remains under firmware authority |
| 5 | PERSISTENT_MEMORY | Memory with persistence semantics |
| 6 | DEVICE_MEMORY | Device/MMIO memory; not ordinary RAM |
| 7 | UNUSABLE | Known defective, inaccessible, or unsafe resource |
| 8 | SPECIAL_PURPOSE | Requires an additional defined attribute or extension contract |
| 9-0x7FFF | Reserved | MUST be rejected |
| 0x8000-0xFFFF | Extension | Extension-defined |

Classification MUST NOT independently grant access, ownership, or allocation rights. In particular, USABLE_RAM is not sufficient to place a range into the kernel allocator.

#### 7.8.7. Ownership and access

Candidate ownership states:

| Value | Name | Meaning |
|---:|---|---|
| 0 | UNASSIGNED | No ownership transfer or allocation is asserted |
| 1 | PRODUCER_RETAINED | Producer/another authority retains control |
| 2 | TRANSFERRED_TO_KERNEL | Control is transferred to the kernel at handoff |
| 3 | SHARED | Control/access is shared under sharing_policy and access contract |
| 4 | PLATFORM_MANAGED | Firmware, hypervisor, service processor, or platform authority retains control |
| 5-0x7FFF | Reserved | MUST be rejected |
| 0x8000-0xFFFF | Extension | Extension-defined |

owner_kind identifies the authority namespace, not a claim of trust. Candidate values are NONE=0, PRODUCER=1, FIRMWARE=2, HYPERVISOR=3, PLATFORM=4, KERNEL=5, DEVICE=6; 7-0x7FFF are reserved and 0x8000-0xFFFF are extension-defined. consumer_scope_id zero denotes the CHP kernel consumer; non-zero values require a profile-defined consumer-scope registry and MUST be rejected when that registry is unsupported. owner_id is interpreted only inside that namespace. For owner_kind NONE, owner_id MUST be zero; otherwise owner_id MUST be non-zero unless that namespace explicitly defines zero as a valid authority identifier. For ownership_state UNASSIGNED, owner_kind MUST be NONE and owner_id zero. For TRANSFERRED_TO_KERNEL, owner_kind MUST be KERNEL; owner_id zero denotes the current CHP consumer, while a non-zero value identifies a kernel authority in the KERNEL namespace. PRODUCER_RETAINED MUST identify a non-kernel retaining authority. PLATFORM_MANAGED MUST use FIRMWARE, HYPERVISOR, PLATFORM, or DEVICE as owner_kind. SHARED MUST identify a non-NONE coordinating authority; the sharing_policy defines its coordination, partition, or alias semantics. These combinations MUST be validated rather than inferred.

access_flags are rights granted to the kernel consumer, independent of ownership:

| Bit | Name | Meaning |
|---:|---|---|
| 0 | READ | Kernel may read |
| 1 | WRITE | Kernel may modify |
| 2 | EXECUTE | Kernel may execute, where meaningful |
| 3 | MAP | Kernel may establish a mapping/exposure for this resource |
| 4 | ALLOCATE | Kernel may allocate/suballocate the resource for general use |
| 5 | RECLAIM | Kernel may reclaim/release the resource when lifetime conditions are met |
| 6 | DEVICE_ACCESS | Device/DMA access is permitted under the associated device contract |
| 7-31 | Reserved | MUST be zero |

A right MUST NOT be inferred from another right. ALLOCATE requires a resource kind and classification for which allocation is meaningful, ownership transferred or explicitly delegated, a compatible lifetime, and no conflicting reservation. RECLAIM requires an applicable reclamation contract. EXECUTE on non-memory resources is invalid. DEVICE_ACCESS does not imply CPU READ/WRITE. A producer MUST NOT set rights it cannot guarantee at the handoff boundary.

#### 7.8.8. Sharing policy

Candidate values:

| Value | Name | Meaning |
|---:|---|---|
| 0 | EXCLUSIVE | No concurrent independent consumer may access/own the resource |
| 1 | SHARED_READ_ONLY | Multiple declared consumers may read; WRITE MUST NOT be granted |
| 2 | SHARED_COORDINATED | Multiple consumers may access under an explicitly defined coordination contract |
| 3 | PARTITIONED | The resource is subdivided into non-overlapping ownership/access partitions described by related resources |
| 4 | ALIASED | Multiple locators refer to the same underlying resource; explicit alias relationships are required |
| 5 | NOT_APPLICABLE | Sharing semantics do not apply to this resource kind |
| 6-0x7FFF | Reserved | MUST be rejected |
| 0x8000-0xFFFF | Extension | Extension-defined |

For SHARED_COORDINATED, the coordination mechanism MUST be defined by a supported profile or extension; this record does not carry callbacks. PARTITIONED requires explicit child/partition resource relationships. ALIASED requires an explicit ALIAS_OF relationship and compatible attributes/ownership. A consumer MUST reject contradictory overlapping exclusive ranges in the same address space unless a defined relationship makes the overlap valid. ownership_state SHARED MUST NOT be paired with sharing_policy EXCLUSIVE or NOT_APPLICABLE. sharing_policy SHARED_READ_ONLY MUST NOT grant WRITE. sharing_policy NOT_APPLICABLE MUST be used only where the resource kind/profile establishes that sharing semantics do not apply.

#### 7.8.9. Lifetime and reclamation

Candidate lifetime classes:

| Value | Name | Meaning |
|---:|---|---|
| 0 | UNSPECIFIED | No safe reclamation assumption; treat as not reclaimable |
| 1 | PERMANENT | Not reclaimable by the kernel under this contract |
| 2 | KERNEL_LIFETIME | Assigned for kernel lifetime or until a kernel-defined explicit release |
| 3 | UNTIL_HANDOFF_CONSUMED | Reclaimable after the kernel has safely copied/finished reading the relevant handoff data |
| 4 | UNTIL_ARTIFACT_CONSUMED | Reclaimable after the referenced artifact is no longer needed |
| 5 | UNTIL_SUBSYSTEM_INITIALIZED | Reclaimable after the named subsystem initialization event |
| 6 | EXPLICIT_RELEASE | Reclaimable only after a defined release protocol/event |
| 7 | EXTERNALLY_MANAGED | Reclamation controlled by an authority outside the kernel |
| 8-0x7FFF | Reserved | MUST be rejected |
| 0x8000-0xFFFF | Extension | Extension-defined |

release_event refines conditional lifetimes:

| Value | Name | Meaning |
|---:|---|---|
| 0 | NONE | No event reference |
| 1 | HANDOFF_CONSUMED | Consumer has copied/finished all relevant handoff data |
| 2 | ARTIFACT_CONSUMED | The artifact identified by the relationship set is no longer needed |
| 3 | SUBSYSTEM_INITIALIZED | The subsystem identified by the relationship set is initialized |
| 4 | EXPLICIT_KERNEL_RELEASE | Kernel has completed the defined release action |
| 5 | EXTERNAL_AUTHORITY_RELEASE | External authority confirms release |
| 6-0x7FFF | Reserved | MUST be rejected |
| 0x8000-0xFFFF | Extension | Extension-defined |

UNSPECIFIED MUST use release_event NONE, carry no release-target attributes, and be treated conservatively as non-reclaimable. PERMANENT and EXTERNALLY_MANAGED MUST use release_event NONE, carry no release-target attributes, and MUST NOT grant RECLAIM. Conditional lifetime classes MUST specify a compatible non-NONE release_event and its target as follows: UNTIL_HANDOFF_CONSUMED requires HANDOFF_CONSUMED and no release-target attribute; UNTIL_ARTIFACT_CONSUMED requires ARTIFACT_CONSUMED and one or more RELEASE_AFTER_ARTIFACT_ID attributes; UNTIL_SUBSYSTEM_INITIALIZED requires SUBSYSTEM_INITIALIZED and exactly one RELEASE_AFTER_SUBSYSTEM attribute; EXPLICIT_RELEASE requires either EXPLICIT_KERNEL_RELEASE with no release-target attribute, or EXTERNAL_AUTHORITY_RELEASE with exactly one RELEASE_AUTHORITY relationship to an RDR identifying the controlling authority. KERNEL_LIFETIME may use NONE or EXPLICIT_KERNEL_RELEASE. For ARTIFACT_CONSUMED, the declared artifact IDs MUST equal the complete set of KAD/RAD artifacts that directly reference the resource; reclamation is permitted only after every listed artifact's consumer contract declares it consumed. If a resource is shared by multiple artifacts, it cannot be reclaimed until all such artifacts are consumed. Any release-target attribute not explicitly required by the selected release_event MUST be absent. A FUTURE_OWNER transition is independent of the resource reclamation lifetime and MUST NOT modify release_event or grant RECLAIM. Its authority MUST be the party responsible for satisfying or confirming the transition condition; current owner authority and access rights remain effective until completion. The transition contract MUST define the event boundary, any target object/subsystem, and the evidence or action that constitutes completion. A resource with no future ownership transfer MUST omit FUTURE_OWNER. The lifetime class defines the earliest point at which reclamation could be safe; the independent RDR RECLAIM access right MUST also be present before the kernel may reclaim the resource. Without RECLAIM, the resource remains non-reclaimable even after the event. The actual release point is the latest applicable obligation among every object and reference backed by the resource. Reclamation permission does not imply sanitization or zero-filled contents.

#### 7.8.10. Resource flags

Candidate resource_flags:

| Bit | Name | Meaning |
|---:|---|---|
| 0 | CONTIGUOUS | Locator denotes one contiguous extent |
| 1 | DYNAMIC | Resource availability/extent may change under a separately defined contract |
| 2 | HOTPLUGGABLE | Resource may be added/removed after handoff |
| 3 | REQUIRES_EXPLICIT_MAPPING | Consumer must establish a mapping before CPU access |
| 4 | CONTENTS_VALID | Contents are defined/meaningful at handoff |
| 5 | CONTENTS_ZEROED | Producer guarantees all bytes in the described memory extent are zero at handoff |
| 6 | ENCRYPTED | Memory contents are in an explicitly defined encrypted state |
| 7 | CACHE_COHERENT | Coherency is guaranteed for the declared participating agents |
| 8-31 | Reserved | MUST be zero |

CONTIGUOUS MUST be set for ADDRESS_RANGE and IDENTIFIER_RANGE. REQUIRES_EXPLICIT_MAPPING MUST imply the RDR MAP access right. CONTENTS_ZEROED implies CONTENTS_VALID and applies only to memory resources. ENCRYPTED and CACHE_COHERENT are descriptive guarantees, not instructions to configure hardware. If a property requires more detail than one bit can express, it MUST be represented by a typed attribute TLV or an extension.

#### 7.8.11. Attribute TLV sequence

attributes_offset and attributes_length identify a sequence within this RDR record. If attributes_length is zero, attributes_offset MUST be zero. Otherwise attributes_offset MUST be at least 136, 8-byte aligned, and the complete sequence MUST lie within record_size.

Each TLV has an 8-byte header. A single RDR MUST contain no more than 4,096 TLVs:

| Relative offset | Size | Field |
|---:|---:|---|
| 0 | 2 | attribute_type |
| 2 | 2 | attribute_flags |
| 4 | 4 | value_length |

The value immediately follows the header. Each TLV's total occupied extent is align_up(8 + value_length, 8); inter-TLV padding MUST be zero. The sequence MUST be consumed exactly with no trailing bytes. Bit 0 of attribute_flags is CRITICAL; all other bits are reserved and zero. Unknown non-critical attributes MAY be skipped; unknown critical attributes MUST cause rejection of this RDR if the record is critical, otherwise the record MUST be discarded if it can be safely isolated. TLVs MUST be ordered by ascending attribute_type; repeated RELEASE_AFTER_ARTIFACT_ID values are ordered by ascending artifact_id.

Candidate common attribute types:

| Value | Name | Value encoding |
|---:|---|---|
| 1 | CACHE_POLICY | u16 enum |
| 2 | RESERVED | MUST NOT be emitted; consumers MUST reject it in candidate ABI 1.0. CPU access rights are defined exclusively by access_flags |
| 3 | COHERENCY | u16 enum |
| 4 | PERSISTENCE | u16 enum |
| 5 | ENCRYPTION_STATE | u16 enum |
| 6 | NUMA_NODE | u32 identifier |
| 7 | DMA_VISIBILITY | u16 enum |
| 8 | SUBALLOCATION_ALIGNMENT | u64 bytes; minimum alignment required for allocations carved from this resource, distinct from the resource base alignment field |
| 9 | MAX_ADDRESS | u64 exclusive upper bound permitted for allocations/addresses derived from this resource; it does not alter the RDR locator extent |
| 10 | MEMORY_RELIABILITY | u16 enum |
| 11 | RELEASE_AFTER_ARTIFACT_ID | u64 artifact_id; repeatable |
| 12 | RELEASE_AFTER_SUBSYSTEM | 16-byte tuple: registry_id:u32, registry_version:u16, reserved:u16, subsystem_id:u64 |
| 13 | FUTURE_OWNER | 48-byte tuple: future_ownership_state:u16, future_owner_kind:u16, transition_event:u16, future_sharing_policy:u16, future_owner_id:u64, future_access_flags:u32, authority_kind:u16, reserved:u16, authority_id:u64, transition_contract_registry_id:u32, transition_contract_version:u16, reserved2:u16, transition_contract_id:u64 |
| 0x8000-0xFFFF | Extension | Extension-defined |

Each common attribute MUST have exactly the value_length defined by its encoding. SUBALLOCATION_ALIGNMENT MUST be non-zero and is valid only for MEMORY resources. MAX_ADDRESS is valid only for ADDRESS_RANGE locators with a non-zero address_space_id, and its exclusive upper bound MUST be greater than locator_base. Duplicate instances of a singleton attribute type MUST be rejected. RELEASE_AFTER_ARTIFACT_ID is the only repeatable common attribute in candidate ABI 1.0; its values MUST be non-zero, unique, and sorted by ascending artifact_id. RELEASE_AFTER_SUBSYSTEM MUST occur at most once; registry_id, registry_version, and subsystem_id MUST be non-zero and reserved MUST be zero. Both release-target attributes and FUTURE_OWNER MUST have the CRITICAL attribute flag set. FUTURE_OWNER MUST occur at most once and have value_length 48. future_ownership_state MUST be a defined ownership state; authority_kind MUST be a defined non-NONE owner kind and authority_id MUST satisfy its namespace rules. The future ownership state/future_owner_kind combination MUST obey the same consistency rules as the current ownership_state/owner_kind pair: UNASSIGNED requires NONE/zero; TRANSFERRED_TO_KERNEL requires KERNEL; PRODUCER_RETAINED requires a non-kernel authority; PLATFORM_MANAGED requires FIRMWARE, HYPERVISOR, PLATFORM, or DEVICE; SHARED requires a non-NONE coordinating authority. For future UNASSIGNED, future_sharing_policy MUST be NOT_APPLICABLE and future_access_flags MUST be zero. Otherwise future_owner_kind MUST be non-NONE and future_owner_id MUST satisfy its namespace rules. transition_event is independent of RDR release_event and uses this registry: 1 HANDOFF_COMPLETE; 2 HANDOFF_CONSUMED; 3 ARTIFACT_CONSUMED; 4 SUBSYSTEM_INITIALIZED; 5 EXPLICIT_AUTHORITY_RELEASE; 6 PROFILE_DEFINED; 7-0x7FFF reserved; 0x8000-0xFFFF extension. For HANDOFF_COMPLETE and HANDOFF_CONSUMED, transition-contract registry/version/ID fields MUST be zero. For ARTIFACT_CONSUMED, SUBSYSTEM_INITIALIZED, EXPLICIT_AUTHORITY_RELEASE, and PROFILE_DEFINED, all three transition-contract fields MUST be non-zero and resolve through a supported contract registry. The contract identifies the exact target/condition and how its completion is established. future_sharing_policy MUST be a defined sharing policy compatible with future_ownership_state. future_access_flags uses the same bit assignments and validity rules as access_flags and describes the kernel consumer's rights after the ownership transition; it grants no right before that transition. FUTURE_OWNER transition targets and completion criteria are defined by its transition contract, independently of RDR reclamation target attributes and RELEASE_AUTHORITY relationships. FUTURE_OWNER describes ownership only after that event has been satisfied by the named authority. Until then, current ownership and access remain in force. The future_access_flags field describes only post-transition kernel rights; ALLOCATE and RECLAIM remain subject to the resource's classification, extent, lifetime, authority, and all other RDR rules. future_sharing_policy MUST obey the same compatibility constraints as sharing_policy; SHARED_READ_ONLY MUST NOT be paired with WRITE in future_access_flags. The future ownership/access tuple is descriptive and MUST NOT authorize a transition before the declared authority and transition contract confirm completion. Unknown non-critical attribute values are skipped using value_length and alignment. Attribute-specific enum registries and full value semantics are a follow-up registry task; consumers MUST NOT infer defaults for absent attributes.

For x86_64, CACHE_POLICY is the effective memory type for the complete RDR extent, after combining the page-table PAT selection with the applicable MTRR or virtual-platform memory type. It is not the raw PAT entry. Candidate common CACHE_POLICY values are: 1 UC, 2 WC, 3 WT, 4 WP, 5 WB, and 6 UC_MINUS (UC-). Values 0 and 7-0x7FFF are reserved; 0x8000-0xFFFF are extension values. These candidate numeric assignments remain subject to registry freeze. For an x86_64 RDR describing MEMORY or memory-mapped DEVICE resources whose cacheability affects kernel mappings, exactly one CRITICAL CACHE_POLICY attribute is required. A resource extent with more than one effective type MUST be split into separate RDRs. Simultaneous aliases of the same physical bytes MUST NOT use conflicting effective types. The x86_64 architecture supplement defines PAT validity, page-walk PAT selection, effective page-table memory-type reporting, MTRR/platform calculation, and encrypted-address constraints.


#### 7.8.12. Relationship array

relationships_offset and relationships_count identify a packed array of 24-byte entries. relationships_count MUST NOT exceed 4,096. If count is zero, offset MUST be zero and relationship_entry_size MUST be zero. If count is non-zero, entry size MUST be 24, offset MUST be at least 136 and 8-byte aligned, and the entire array MUST lie within record_size.

| Entry offset | Size | Field | Meaning |
|---:|---:|---|---|
| 0 | 8 | target_resource_id | Non-zero resource_id of another RDR |
| 8 | 2 | relationship_type | Typed relationship |
| 10 | 2 | relationship_flags | Bit 0 CRITICAL; remaining bits reserved |
| 12 | 4 | relationship_scope | Profile/extension-defined scope; zero for common global scope |
| 16 | 8 | reserved | MUST be zero |

Candidate relationship types:

| Value | Name | Meaning |
|---:|---|---|
| 1 | CONTAINS | This resource is a parent/container of the target |
| 2 | PARTITION_OF | This resource is a partition/subrange of the target |
| 3 | ALIAS_OF | Both resources identify the same underlying storage/resource through distinct locators |
| 4 | DEPENDS_ON | Safe use or lifetime of this resource depends on the target |
| 5 | SHARES_WITH | Resource is shared with the target under compatible sharing rules |
| 6 | RELEASE_AUTHORITY | Target identifies the authority/resource whose release event governs this resource |
| 7 | BACKING_RESOURCE | Target provides backing for this resource |
| 8-0x7FFF | Reserved | MUST be rejected |
| 0x8000-0xFFFF | Extension | Extension-defined |

Every target_resource_id MUST resolve to exactly one RDR. Self-reference is invalid for all common relationship types. Duplicate identical relationship entries MUST be rejected. Relationship direction is defined by the table and MUST NOT be reversed by interpretation. Cycles are invalid for CONTAINS, PARTITION_OF, and BACKING_RESOURCE; cycles in DEPENDS_ON are invalid. ALIAS_OF MUST be symmetric in the effective graph and its paired records MUST have compatible locator/ownership/access semantics. A non-critical unknown relationship MAY be ignored only if no mandatory invariant depends on it.

#### 7.8.13. Variable-data placement and overlap

The attribute sequence and relationship array MUST each lie wholly within the record payload. They MUST NOT overlap each other. Any OPAQUE_BYTES locator uses a separately defined bounded locator-data field in a future schema revision; candidate ABI 1.0 therefore does not permit OPAQUE_BYTES until that field is added. Producers MUST use OPAQUE_ID or an extension locator instead. This avoids overloading attributes_offset with two meanings.

All bytes in gaps between fixed payload and variable regions, and all alignment padding inside those regions, MUST be zero. The consumer MUST validate offsets, lengths, counts, multiplications, and aligned extents with checked arithmetic before reading any variable data.

#### 7.8.14. Required semantic validation

A consumer MUST validate at least:

1. resource_id uniqueness and non-zero value;
2. supported resource_kind, locator_kind, classification, ownership, sharing, lifetime, owner, and unit enums;
3. locator-kind field combinations and address-space compatibility;
4. non-zero range length and checked endpoint arithmetic;
5. alignment and granularity constraints where non-zero;
6. access-right compatibility with resource kind, classification, ownership, sharing, and lifetime;
7. lifetime/release-event compatibility and all required relationship targets;
8. uniqueness and bounds of TLV and relationship arrays;
9. relationship target existence, type, direction, and graph-cycle restrictions;
10. overlap/alias/partition consistency across all resource records;
11. no inference of access, allocation, or reclamation from classification or record presence alone.

The kernel MUST NOT add a resource to a general physical-memory allocator unless the resource is kind MEMORY, uses locator_kind ADDRESS_RANGE in SYSTEM_PHYSICAL or GUEST_PHYSICAL address space with unit BYTE, has an allocatable classification, lies within the declared MRID coverage, and ownership/access explicitly grant allocation, its lifetime permits allocation, and no overlapping reservation or contradictory relationship exists. KERNEL_VIRTUAL, DEVICE_ADDRESS, IO_PORT, identifier, and opaque locators MUST NOT be treated as physical-memory extents. Otherwise the resource remains described but unavailable for general allocation.


### 7.9. Memory/Resource Inventory Descriptor (MRID) — candidate schema

The MRID is the single mandatory inventory-scope record identified by core record type ID 4. It describes the declared coverage and completeness of the resource inventory; it does not describe individual resources and grants no access or allocation rights. Individual resources remain represented by RDR records.

The MRID MUST occur exactly once in a conforming CHP handoff. Its record criticality MUST be set. The candidate schema below is designed to make partial inventories safe and explicit rather than to require every producer to enumerate all platform address spaces.

#### 7.9.1. Fixed payload

The common 24-byte record header is followed by a 40-byte fixed payload ending at record offset 64. Because candidate ABI 1.0 requires at least one 40-byte coverage entry, the minimum valid MRID record_size is 104 bytes.

All fields are little-endian. Offsets in this table are relative to the beginning of the MRID record.

| Offset | Size | Field | Meaning |
|---:|---:|---|---|
| 24 | 4 | inventory_flags | Inventory-wide flags; MUST be zero in candidate ABI 1.0 |
| 28 | 2 | coverage_entry_size | MUST equal 40 |
| 30 | 2 | coverage_entry_count | Number of coverage entries; MUST be non-zero |
| 32 | 8 | coverage_offset | Record-relative offset to the coverage-entry array |
| 40 | 4 | classification_registry_id | Registry defining classification values used by RDRs |
| 44 | 2 | classification_registry_version | Version of that registry |
| 46 | 2 | unreported_range_policy | Policy for ranges not represented by an applicable RDR |
| 48 | 8 | unreported_policy_contract_id | Contract identifier when the selected policy delegates interpretation |
| 56 | 8 | reserved | MUST be zero |

The fixed payload occupies [24,64). The coverage array MUST begin at or after offset 64, MUST be 8-byte aligned, and MUST lie wholly within record_size. The array MUST contain exactly coverage_entry_count entries of coverage_entry_size bytes. coverage_entry_count MUST NOT exceed 4,096. No trailing bytes or implicit entries are permitted. All gaps and padding MUST be zero.

The initial common classification registry is registry ID 1, version 1, and uses the common classification values defined in the RDR schema. A producer using another registry MUST identify a registered extension registry; an unsupported critical registry MUST cause the handoff to be rejected. Registry ID and version zero are invalid.

#### 7.9.2. Coverage entry

Each entry describes one explicit scope within one address space. The array is a packed sequence of 40-byte entries.

| Entry offset | Size | Field | Meaning |
|---:|---:|---|---|
| 0 | 2 | address_space_id | Address-space registry value used by RDR locators |
| 2 | 2 | coverage_kind | Shape of the declared scope |
| 4 | 2 | completeness | Completeness within this exact scope |
| 6 | 2 | provenance_kind | Known source/derivation of this scope's inventory |
| 8 | 4 | coverage_flags | MUST be zero in candidate ABI 1.0 |
| 12 | 4 | reserved | MUST be zero |
| 16 | 8 | scope_base | Base for BOUNDED_RANGE; otherwise zero |
| 24 | 8 | scope_length | Length for BOUNDED_RANGE; otherwise zero |
| 32 | 4 | provenance_source_id | Optional source identifier in the producer/extension namespace; zero if unavailable |
| 36 | 4 | reserved | MUST be zero |

Candidate coverage_kind values:

| Value | Name | Meaning |
|---:|---|---|
| 0 | INVALID | Invalid; MUST be rejected |
| 1 | FULL_ADDRESS_SPACE | The entire address space identified by address_space_id |
| 2 | BOUNDED_RANGE | The half-open interval [scope_base, scope_base + scope_length) |
| 3-0x7FFF | Reserved | MUST be rejected |
| 0x8000-0xFFFF | Extension | Extension-defined |

For FULL_ADDRESS_SPACE, scope_base and scope_length MUST both be zero. The meaning and bounds of the address space MUST be defined by its address-space registry entry. For BOUNDED_RANGE, scope_length MUST be non-zero and endpoint arithmetic MUST be checked for overflow. The scope is a half-open interval. Address-space ID zero and unregistered address spaces MUST be rejected.

Candidate completeness values:

| Value | Name | Meaning |
|---:|---|---|
| 0 | UNKNOWN | Producer cannot establish completeness |
| 1 | COMPLETE | Every resource/range relevant to the declared inventory contract within this exact scope is represented |
| 2 | PARTIAL | Known omissions or limitations exist within this scope |
| 3 | FILTERED | Information is intentionally omitted by platform or producer policy |
| 4-0x7FFF | Reserved | MUST be rejected |
| 0x8000-0xFFFF | Extension | Extension-defined |

COMPLETE applies only to the exact scope encoded by this entry. It MUST NOT be interpreted as complete machine-wide, host-wide, or guest-wide inventory unless that exact scope is defined by the address-space registry and actually guaranteed. PARTIAL, UNKNOWN, and FILTERED MUST NOT be treated as exhaustive.

Candidate provenance_kind values:

| Value | Name | Meaning |
|---:|---|---|
| 0 | UNKNOWN | Source/derivation is not known |
| 1 | FIRMWARE_REPORTED | Derived from firmware-provided information |
| 2 | LOADER_DISCOVERED | Discovered directly by the producer/loader |
| 3 | INHERITED | Inherited from a previous boot stage |
| 4 | HYPERVISOR_PROVIDED | Supplied by a hypervisor or virtual-machine monitor |
| 5 | PLATFORM_FIXED | Established by a fixed platform definition |
| 6 | NORMALIZED | Derived by normalization from one or more known sources |
| 7 | MIXED | Combines multiple provenance classes |
| 8-0x7FFF | Reserved | MUST be rejected |
| 0x8000-0xFFFF | Extension | Extension-defined |

Provenance is descriptive and MUST NOT be treated as proof of correctness, authenticity, or trust. provenance_source_id is meaningful only in the producer or extension namespace associated with the provenance kind; zero means no more specific source identifier is supplied. Consumers MUST NOT infer trust from a provenance value.

#### 7.9.3. Unreported-range policy

Candidate unreported_range_policy values:

| Value | Name | Meaning |
|---:|---|---|
| 0 | INVALID | Invalid; MUST be rejected |
| 1 | UNAVAILABLE | Every unreported or unclassified physical range is unavailable for general allocation |
| 2 | EXTERNAL_CONTRACT | An explicitly identified external contract defines the status of otherwise unreported ranges |
| 3-0x7FFF | Reserved | MUST be rejected |
| 0x8000-0xFFFF | Extension | Extension-defined |

For UNAVAILABLE, unreported_policy_contract_id MUST be zero. For EXTERNAL_CONTRACT, the identifier MUST be non-zero and MUST resolve through a contract mechanism defined by the selected profile or a supported extension. If that contract is unavailable or unsupported, the consumer MUST fall back to treating all unreported physical ranges as unavailable. candidate ABI 1.0 producers SHOULD use UNAVAILABLE.

The policy MUST NOT be used to infer that an unreported range is RAM, accessible, owned by the kernel, or safe to map. It only defines the conservative treatment of omissions. A policy other than UNAVAILABLE MUST NOT weaken any explicit RDR ownership, access, lifetime, or classification requirement.

#### 7.9.4. Scope and coverage invariants

1. Each coverage entry MUST identify exactly one registered address space.
2. Entries for the same address space MUST NOT overlap. A FULL_ADDRESS_SPACE entry MUST be the only entry for that address space.
3. Multiple BOUNDED_RANGE entries for one address space MAY describe disjoint scopes. They MUST NOT be merged implicitly by the consumer.
4. An RDR using locator_kind ADDRESS_RANGE MUST be wholly contained in exactly one coverage entry for its address space. IDENTIFIER_RANGE and OPAQUE_ID locators do not denote address-space ranges and are not matched to these coverage entries; their namespace enumeration/completeness requirements, when needed, MUST be defined by the applicable profile or extension. A resource MUST NOT straddle two entries, even if their ranges are adjacent; the producer must use one encompassing scope or split the resource into separately identified resources where semantically valid.
5. Coverage entries describe the scope in which the producer makes inventory claims; they do not assert that every byte in the scope is RAM or a usable resource.
6. Every range offered as allocatable MUST have a complete RDR description, regardless of whether the enclosing coverage entry is COMPLETE or PARTIAL.
7. PARTIAL, UNKNOWN, and FILTERED scopes MAY still contain explicitly described allocatable ranges, but only those exact RDR extents that independently satisfy all RDR allocation conditions may be used. Omitted or unclassified ranges remain unavailable.
8. A producer MUST NOT claim COMPLETE merely because it has copied a firmware map. It must establish that the normalized inventory covers the declared scope and all relevant resource classes required by the profile.
9. The inventory descriptor does not override a more restrictive platform, architecture, security, or profile contract.

The coverage array MUST be sorted by ascending address_space_id and then ascending scope_base. For a given address space, FULL_ADDRESS_SPACE sorts before no other entry because no other entry is permitted. Producers MUST emit this canonical order; consumers MUST reject unsorted entries, duplicate entries, and overlapping scopes. This deterministic order is for canonical encoding only and MUST NOT imply semantic priority.

#### 7.9.5. Relationship to RDR and allocator safety

The MRID and RDR form one contract:

- MRID declares which address-space scopes are inventoried and the completeness of each scope.
- RDR declares individual resources, their typed extents, classification, ownership, access rights, sharing, and lifetime.
- The root record stream's order has no semantic effect.

A consumer MUST validate the MRID before using any RDR to initialize memory management. It MUST verify every range-based RDR against exactly one matching coverage entry and validate the RDR extent with checked arithmetic.

The kernel MUST NOT treat an address range as allocatable merely because it lies inside a COMPLETE scope. It MUST still require an explicit RDR with memory kind, an allocatable memory classification, transferred or explicitly delegated ownership, ALLOCATE permission, compatible lifetime, and no contradictory reservation or overlap. Conversely, a PARTIAL inventory does not automatically invalidate a fully described allocatable RDR extent; it only prevents assumptions about omitted ranges.

For physical-memory allocation, unreported, unclassified, or out-of-scope physical ranges MUST be excluded from the allocator unless a supported external contract explicitly establishes their status. A consumer MUST NOT synthesize free ranges by subtracting reported resources from a presumed machine-wide address range.

#### 7.9.6. Required semantic validation

A consumer MUST validate at least:

1. Exactly one critical MRID record exists and its schema version is supported.
2. The fixed payload is present; reserved fields and unsupported flags are zero.
3. coverage_entry_size equals 40; count is non-zero and within the profile/common hard limit.
4. coverage_offset, count multiplication, array end, and alignment are validated using checked arithmetic before reading entries.
5. The classification registry ID/version is supported.
6. The unreported-range policy and its contract identifier are mutually consistent and supported.
7. Every coverage entry uses a supported address space, coverage kind, completeness value, and provenance kind.
8. FULL_ADDRESS_SPACE and BOUNDED_RANGE field constraints are satisfied.
9. Entries are canonically sorted, unique, and non-overlapping.
10. Every RDR using locator_kind ADDRESS_RANGE is contained by exactly one matching scope.
11. No completeness state is promoted by the consumer; COMPLETE is limited to the encoded scope.
12. No absent RDR or unreported range is interpreted as free, allocatable, or accessible by default.

Malformed MRID data invalidates the mandatory inventory and therefore the CHP handoff. An unsupported critical extension or registry required to interpret coverage MUST cause rejection rather than fallback to guessed address-space semantics.



### 7.10. Kernel Artifact Descriptor (KAD) — candidate schema

The KAD is the mandatory core record with type ID 6. Exactly one KAD MUST exist in a conforming CHP handoff and its record criticality MUST be set. It describes the loaded kernel artifact and maps its logical image layout to the resources that back its occupied runtime memory. It does not replace the executable format specification, architecture entry binding, security evidence, or RDR resource authority.

The KAD describes the image that is executing the CHP consumer entry. A compatibility shim linked into the kernel image remains part of that kernel artifact unless a profile explicitly defines a distinct executable artifact boundary.

#### 7.10.1. Fixed payload

The common record header is 24 bytes and the KAD fixed payload is 88 bytes, ending at record offset 112. Because candidate ABI 1.0 requires at least one 56-byte segment descriptor, the minimum valid KAD record_size is 168 bytes.

All fields are little-endian. Offsets are relative to the beginning of the KAD record.

| Offset | Size | Field | Meaning |
|---:|---:|---|---|
| 24 | 8 | artifact_id | Non-zero handoff-local artifact identity |
| 32 | 4 | format_registry_id | Registry namespace for image format |
| 36 | 4 | format_id | Image format identifier within registry |
| 40 | 4 | format_version | Format revision/compatibility value |
| 44 | 2 | architecture_id | Architecture identity of the loaded image |
| 46 | 2 | representation_kind | Loaded representation |
| 48 | 4 | descriptor_flags | KAD flags; MUST be zero in candidate ABI 1.0 |
| 52 | 2 | integrity_status | Availability of integrity evidence |
| 54 | 2 | entry_address_space_id | Address space used by entry_address |
| 56 | 8 | logical_size | Logical image size in bytes |
| 64 | 8 | loaded_size | Total occupied runtime memory size in bytes |
| 72 | 8 | entry_address | Runtime address of the kernel entry point |
| 80 | 4 | entry_segment_index | Index of segment containing entry |
| 84 | 2 | segment_entry_size | MUST equal 56 |
| 86 | 2 | segment_count | Number of loaded segment descriptors |
| 88 | 8 | segments_offset | Record-relative offset to segment descriptor array |
| 96 | 2 | source_copy_count | Number of retained source/staging-copy RDR references |
| 98 | 2 | source_copy_entry_size | MUST equal 8 when count is non-zero; zero when count is zero |
| 100 | 4 | reserved | MUST be zero |
| 104 | 8 | source_copies_offset | Record-relative offset to the u64 resource_id array; zero when count is zero |

The fixed payload occupies [24,112). candidate ABI 1.0 requires segment_count to be non-zero and no greater than 4,096; segment_entry_size MUST equal 56. segments_offset MUST be at or after 112, MUST be 8-byte aligned, and the complete array MUST lie within record_size. The array contains exactly segment_count entries. source_copy_count MUST NOT exceed 4,096. When source_copy_count is zero, source_copy_entry_size and source_copies_offset MUST both be zero. When non-zero, source_copy_entry_size MUST equal 8, source_copies_offset MUST be at or after 112 and 8-byte aligned, and the complete u64 resource_id array MUST lie within record_size. The segment and source-copy arrays MUST NOT overlap. No unaccounted trailing data is permitted; gaps and padding MUST be zero.

artifact_id is unique across the shared KAD/RAD artifact identity namespace in the handoff and MUST be non-zero. It is distinct from RDR resource_id and record instance_id. The KAD artifact identity MUST be the identity used by any artifact relationships or integrity evidence that refers to the loaded kernel.

format_registry_id, format_id, and format_version identify the content/image format where known. Registry ID zero is reserved for an explicitly opaque format designation; in that case format_id and format_version MUST both be zero and the consumer MUST NOT infer an executable format. For a known format, all three values MUST be non-zero and the registry/version MUST be supported if format interpretation is required by the selected profile. An unknown non-critical format may be retained as opaque metadata only where the consumer does not need to interpret it to satisfy the mandatory entry contract.

architecture_id MUST identify the same architecture as the root and selected architecture binding. The image format's architecture compatibility MUST be validated independently. candidate ABI 1.0 uses the common architecture registry; zero and unregistered values are invalid.

Candidate representation_kind values:

| Value | Name | Meaning |
|---:|---|---|
| 0 | INVALID | Invalid; MUST be rejected |
| 1 | CONTIGUOUS | One loaded runtime extent represented by exactly one segment descriptor |
| 2 | SEGMENTED | Runtime image consists of multiple explicitly described segments |
| 3-0x7FFF | Reserved | MUST be rejected |
| 0x8000-0xFFFF | Extension | Extension-defined |

CONTIGUOUS requires exactly one segment, whose logical_offset is zero and whose memory_length equals loaded_size. SEGMENTED requires at least two segments. Segment ordering is canonical by ascending logical_offset, not record order. Gaps in logical image space are permitted only where the identified image format defines them; they MUST NOT be silently interpreted as backing memory. candidate ABI 1.0 does not encode segment-alias relationships, so logical occupied intervals and runtime intervals in the same address space MUST NOT overlap. An image format that requires overlapping/aliased mappings needs a future schema revision or a supported extension; a producer MUST normalize the loaded representation into non-overlapping segments where possible. Every occupied byte of the loaded image MUST be covered by exactly one segment.

Candidate integrity_status values:

| Value | Name | Meaning |
|---:|---|---|
| 0 | NOT_SUPPLIED | No integrity evidence is supplied |
| 1 | EVIDENCE_SUPPLIED | Evidence exists and is described by a supported security/integrity record or contract |
| 2 | UNAVAILABLE | Producer cannot provide integrity status |
| 3-0x7FFF | Reserved | MUST be rejected |
| 0x8000-0xFFFF | Extension | Extension-defined |

EVIDENCE_SUPPLIED does not mean verified, trusted, authentic, or policy-accepted. The actual evidence, subject identity, covered bytes/representation, verification result, and policy outcome belong to the Security and Trust Model and its records. KAD MUST NOT encode a boolean "trusted" assertion. KAD describes the loaded runtime image: a segment marked WRITABLE may be modified after handoff only as permitted by the image format, architecture binding, and RDR WRITE authority. Integrity evidence MUST identify whether it covers the source image, loaded pre-relocation image, relocated image, or another precisely defined stage; evidence for one stage MUST NOT be assumed to cover later mutations.

#### 7.10.2. Loaded segment descriptor

Each segment descriptor is 56 bytes and maps a logical image interval to a runtime address interval backed by a resource.

| Entry offset | Size | Field | Meaning |
|---:|---:|---|---|
| 0 | 8 | logical_offset | Offset in the logical image |
| 8 | 8 | content_length | Number of initialized image bytes supplied for this segment |
| 16 | 8 | memory_length | Total runtime occupied length, including any format-defined zero-fill tail |
| 24 | 8 | runtime_base | Base address of the segment in its runtime address space |
| 32 | 8 | resource_id | RDR resource backing the occupied runtime extent |
| 40 | 8 | resource_offset | Offset from the beginning of that RDR resource extent |
| 48 | 2 | runtime_address_space_id | Address-space registry value for runtime_base |
| 50 | 2 | segment_flags | Segment flags |
| 52 | 4 | reserved | MUST be zero |

Candidate segment_flags:

| Bit | Name | Meaning |
|---:|---|---|
| 0 | ZERO_FILL_TAIL | Bytes in [content_length, memory_length) are required to be zero at entry |
| 1 | EXECUTABLE | Segment contains instructions that may be executed under the loaded image contract |
| 2 | WRITABLE | Segment is writable under the loaded image contract |
| 3 | READABLE | Segment is readable under the loaded image contract |
| 4-15 | Reserved | MUST be zero |

The permission flags describe the loaded image's intended segment semantics; they do not grant CPU access to the consumer independently of the RDR access rights and architecture mapping state. The effective permissions MUST be compatible with the applicable image format, architecture binding, and active translation state. Unknown flag bits MUST cause rejection of the KAD.

For every segment:

- memory_length MUST be non-zero.
- content_length MUST NOT exceed memory_length.
- resource_id MUST be non-zero and resolve to exactly one RDR of kind MEMORY with locator_kind ADDRESS_RANGE and backing address_space_id SYSTEM_PHYSICAL or GUEST_PHYSICAL. The resource locator MUST describe the backing storage, not the runtime virtual mapping.
- runtime_address_space_id MUST identify a supported address space permitted for loaded kernel image mappings by the selected architecture binding.
- runtime_base + memory_length MUST be checked for overflow.
- resource_offset + memory_length MUST be checked for overflow and MUST fit wholly within the referenced RDR extent.
- The RDR resource MUST have ownership, access, and lifetime semantics compatible with the kernel image remaining resident and executing. Ownership MUST be TRANSFERRED_TO_KERNEL or SHARED under a sharing policy that prevents every other participant from modifying the executable bytes or revoking the kernel's required access for the image's lifetime; lifetime MUST be PERMANENT or KERNEL_LIFETIME. The resource MUST NOT grant ALLOCATE or RECLAIM rights while the image is resident. RDR EXECUTE, READ, and WRITE rights MUST cover the corresponding KAD EXECUTABLE, READABLE, and WRITABLE segment flags; KAD flags do not grant rights absent from RDR.
- ZERO_FILL_TAIL MUST be set if content_length < memory_length; when set, the producer MUST establish that the entire tail is zero before entry. If content_length equals memory_length, ZERO_FILL_TAIL MUST be clear.
- If content_length is zero, ZERO_FILL_TAIL MUST be set and the image format MUST permit a pure zero-initialized segment.
- Segment entries MUST be sorted by ascending logical_offset. Logical occupied intervals [logical_offset, logical_offset + memory_length) MUST NOT overlap.
- Runtime intervals in the same address space MUST NOT overlap. candidate ABI 1.0 has no segment-level alias descriptor; formats requiring overlapping/aliased runtime mappings need a future schema revision or a supported extension. Different address spaces are not assumed to alias or translate identically.

The resource_id and resource_offset identify backing storage through the RDR. They do not assert that the resource's base address equals runtime_base. This distinction permits a physical backing extent to be mapped at a different kernel virtual address. A segment whose runtime address space is physical may use the same numeric value for runtime_base and the resource's physical location only when that equality is actually true and validated.

For CONTIGUOUS, the sole segment MUST have logical_offset zero and memory_length equal loaded_size. Its logical coverage and content_length MUST agree with the image format's loaded image semantics. For SEGMENTED, loaded_size MUST equal the checked sum of all segment memory_length values; logical_size MUST be at least the greatest logical_offset + memory_length and MUST agree with the image format's logical image span, including format-defined zero-fill regions. No sum or endpoint calculation may overflow.

#### 7.10.3. Entry-point correlation

entry_address_space_id MUST be a supported CPU-addressable address space under the selected architecture binding. entry_address MUST identify an instruction address within the executable portion of exactly one loaded segment. The segment containing the entry MUST have EXECUTABLE set. The entry address MUST be in the same runtime address space as that segment and satisfy the image format's entry alignment and validity rules.

For a segmented KAD, entry_segment_index MUST be less than segment_count and MUST identify the segment containing entry_address. For CONTIGUOUS, the sole segment index is zero and entry_segment_index MUST equal zero. The entry address MUST be within [runtime_base, runtime_base + content_length), not merely within a zero-fill tail.

The entry address and its execution state MUST agree with the actual program counter/control-transfer target defined by the architecture binding. KAD MUST NOT override the root entry profile or architecture binding. A mismatch between KAD and the actual CHP entry contract invalidates the handoff.

#### 7.10.4. Retained source and staging copies

Each source_copies array entry is a non-zero resource_id and MUST resolve to exactly one RDR resource describing one retained source/staging copy. Entries MUST be sorted by ascending resource_id; duplicate resource IDs in the array MUST be rejected. Each referenced RDR independently defines ownership, access, classification, and lifetime. Retained copies MUST NOT be confused with loaded runtime extents and MUST NOT be included in loaded_size. A source-copy resource MAY be the same RDR as a loaded segment backing resource only if the resource's single ownership/access/lifetime contract safely covers both uses; in that case it cannot be reclaimed while any loaded segment still depends on it.

A producer MUST describe all retained source files, compressed images, relocation buffers, or staging copies that remain allocated and relevant to the handoff. If an original source copy was released before handoff, it need not be represented. A source-copy RDR using UNTIL_ARTIFACT_CONSUMED MUST identify the KAD artifact_id through RELEASE_AFTER_ARTIFACT_ID; the KAD image itself is considered consumed for this purpose only after the consumer has validated the loaded image and established that the retained source copy is no longer needed. This rule does not apply to segment backing resources, which MUST remain resident under the KAD segment lifetime requirements.

#### 7.10.5. Cross-record invariants

1. Exactly one critical KAD MUST exist.
2. artifact_id MUST be unique in the artifact namespace and MUST NOT be confused with record instance_id or RDR resource_id.
3. Every segment resource reference MUST resolve to exactly one RDR record.
4. Each referenced RDR MUST be a memory resource with an ADDRESS_RANGE locator in SYSTEM_PHYSICAL or GUEST_PHYSICAL space and sufficient extent for resource_offset + memory_length.
5. Every occupied runtime image extent MUST be represented by a segment and a corresponding RDR; no occupied extent may be inferred from the image's nominal file size.
6. KAD segment runtime ranges MUST be covered by the architecture binding's valid entry/runtime address model. Runtime virtual addresses and backing physical addresses MUST remain distinct.
7. The active entry point in the architecture binding MUST resolve to the KAD entry address and executable segment.
8. KAD's image architecture MUST match the root architecture and selected architecture binding.
9. KAD's loaded image resources MUST remain reserved from general allocation for as long as the image is resident. No KAD segment may be treated as reclaimable while the executing kernel depends on it.
10. A retained source/staging copy is a separate resource with its own lifetime and MUST NOT be merged into the loaded image extent by inference.
11. Integrity evidence status MUST NOT be treated as a trust or policy decision.
12. Unknown critical format or representation semantics required to execute the kernel MUST invalidate the handoff.

#### 7.10.6. Required validation

A consumer MUST validate KAD before using artifact metadata to initialize memory management or security policy. Validation MUST include:

- fixed payload size, schema version, reserved fields, flags, and all array bounds, including source-copy array cardinality and non-overlap;
- supported architecture and format registry identifiers;
- representation/count/offset consistency;
- unique non-zero artifact identity;
- segment array ordering, lengths, alignment, checked arithmetic, and non-overlap rules;
- every RDR reference, resource kind, address space, and resource extent containment;
- consistency between logical image size, loaded size, segment coverage, and format rules;
- entry-point containment and executable permission;
- agreement with the architecture binding's actual entry state;
- retained source/staging resource validity and independent lifetime;
- no overlap with unrelated exclusive resources or allocatable ranges;
- integrity status not misinterpreted as verification or authenticity.

Any malformed KAD, unresolved mandatory resource reference, or contradiction with the actual entry contract invalidates the mandatory CHP handoff.

### 7.11. Required Artifact Descriptor (RAD) — candidate schema

The RAD is the repeatable core record with type ID 7. A RAD describes exactly one additional logical artifact; it is not a container for the entire artifact set. A conforming CHP handoff MAY contain zero RAD records. Each additional artifact required by the selected boot contract MUST have exactly one RAD. Optional artifacts MAY also be described, one per artifact. The loaded kernel image is described by the KAD and MUST NOT be duplicated as a RAD.

Requiredness and record criticality are independent. A REQUIRED artifact MUST use a critical RAD. An OPTIONAL artifact MAY use either critical or non-critical RAD: critical means the consumer must understand the descriptor if it is present; non-critical means it may be safely skipped when framing and cross-record isolation permit. An unknown critical RAD invalidates the handoff. An unknown non-critical RAD with valid framing may be skipped. An optional artifact's presence does not make it mandatory.

#### 7.11.1. Fixed payload

The common 24-byte record header is followed by a 96-byte fixed payload. The minimum RAD record_size is therefore 120 bytes. All fields are little-endian and offsets are relative to the beginning of the RAD record.

| Offset | Size | Field | Meaning |
|---:|---:|---|---|
| 24 | 8 | artifact_id | Non-zero handoff-local artifact identity |
| 32 | 4 | role_registry_id | Namespace for artifact role |
| 36 | 4 | role_id | Artifact role within role registry |
| 40 | 4 | format_registry_id | Namespace for payload format |
| 44 | 4 | format_id | Payload format within format registry |
| 48 | 4 | format_version | Format revision/compatibility value |
| 52 | 2 | representation_kind | Payload representation |
| 54 | 2 | availability | Payload availability |
| 56 | 2 | requiredness | Required or optional in this handoff |
| 58 | 2 | integrity_status | Availability of integrity evidence |
| 60 | 4 | descriptor_flags | MUST be zero in candidate ABI 1.0 |
| 64 | 8 | logical_size | Size after any declared decoding/transformation |
| 72 | 8 | stored_size | Size of the supplied representation |
| 80 | 2 | segment_entry_size | MUST equal 32 |
| 82 | 2 | segment_count | Number of payload extent descriptors |
| 84 | 8 | segments_offset | Record-relative offset to payload extent array |
| 92 | 2 | dependency_entry_size | MUST equal 24 |
| 94 | 2 | dependency_count | Number of dependency/relationship entries |
| 96 | 8 | dependencies_offset | Record-relative offset to dependency array |
| 104 | 8 | name_offset | Record-relative offset to optional UTF-8 name |
| 112 | 4 | name_length | Name byte length; zero means absent |
| 116 | 4 | reserved | MUST be zero |

The fixed payload occupies [24,120). All variable arrays and strings MUST be 8-byte aligned, wholly contained in record_size, and MUST NOT overlap the fixed payload or one another. The arrays MUST have exactly the declared entry sizes and counts. A zero count requires the corresponding offset to be zero. A zero name_length requires name_offset to be zero. Non-empty names MUST be valid UTF-8, MUST NOT contain an embedded NUL, and MUST NOT exceed the common 64 KiB string limit. Names are descriptive only and are not identifiers, paths, or authority.

No unaccounted trailing data is permitted. Any alignment gaps and trailing padding MUST be zero. All count multiplication, offset addition, and extent calculations MUST use checked arithmetic before access.

artifact_id MUST be non-zero and unique across the KAD and all RAD records. It is distinct from record instance_id and RDR resource_id. References from dependencies and security evidence use this artifact_id namespace. The KAD and RAD share one handoff-local artifact identity namespace.

#### 7.11.2. Role, format, and status registries

role_registry_id and role_id identify the semantic purpose of the artifact. Both MUST be non-zero. candidate ABI 1.0 reserves role_registry_id = 1 for the common UBS role registry. Candidate common role_id values are:

| Value | Name | Meaning |
|---:|---|---|
| 0 | INVALID | MUST be rejected |
| 1 | BOOT_MODULE | Auxiliary module supplied for a kernel or subsystem |
| 2 | INITIAL_FILESYSTEM | Initial filesystem image or root-environment object |
| 3 | INITRAMFS | Archive intended for kernel-side unpacking or mounting under the selected profile |
| 4 | CONFIGURATION | Configuration data for a defined consumer |
| 5 | BOOT_ARGUMENTS | Boot parameters for a defined consumer |
| 6 | FIRMWARE_PAYLOAD | Firmware/device-firmware data |
| 7 | CPU_MICROCODE | Processor microcode payload |
| 8 | HARDWARE_DESCRIPTION | ACPI, Device Tree, or another defined hardware description payload |
| 9 | SYMBOL_DATA | Symbols or debug metadata |
| 10 | DIAGNOSTIC_DATA | Diagnostic or tracing data |
| 11 | RECOVERY_IMAGE | Recovery or fallback payload |
| 12 | SECURITY_METADATA | Manifest or security metadata associated with an artifact |
| 13-0x7FFF | Reserved | MUST be rejected when used in the common registry |
| 0x8000-0xFFFF | Extension | Requires a registered extension namespace/contract |

Unknown roles may be retained as opaque metadata only when the RAD is non-critical and the consumer does not need the role to satisfy a required contract. An unknown role on a critical RAD MUST cause rejection.

format_registry_id = 0 explicitly means opaque/unspecified format; in that case format_id and format_version MUST both be zero. For a known format, all three fields MUST be non-zero. Format registry semantics define payload decoding and compatibility; role does not imply format. A consumer MUST validate the format before interpreting payload bytes and MUST NOT infer it from name, extension, or role.

Candidate representation_kind values:

| Value | Name | Meaning |
|---:|---|---|
| 0 | INVALID | MUST be rejected |
| 1 | CONTIGUOUS_MEMORY | One memory-backed payload extent |
| 2 | SEGMENTED_MEMORY | Multiple memory-backed extents concatenated in logical stored-payload order |
| 3 | REFERENCED_RESOURCE | One non-address-range RDR resource locator |
| 4 | METADATA_ONLY | No payload bytes; descriptor carries metadata/relationship only |
| 5 | EMPTY_PAYLOAD | Present payload whose defined logical and stored lengths are both zero |
| 6 | UNSPECIFIED | Representation is unknown; valid only when availability is UNKNOWN or UNAVAILABLE |
| 7-0x7FFF | Reserved | MUST be rejected |
| 0x8000-0xFFFF | Extension | Extension-defined |

candidate ABI 1.0 does not encode inline/embedded payload bytes inside the metadata blob. A producer MUST NOT treat RAD variable-data fields, padding, or neighboring records as embedded payload storage. Payload bytes MUST use a supported RDR-backed representation or a registered extension that defines its own bounded payload location and access contract. This is an ABI limitation, not a claim that the semantic artifact model forbids embedded representations.

Candidate availability values are PRESENT = 1, UNAVAILABLE = 2, and UNKNOWN = 3. PRESENT means the payload is available through the declared representation; it need not be directly CPU-dereferenceable if a supported referenced-resource contract defines access. UNSPECIFIED MUST NOT be used with PRESENT. PRESENT requires a valid representation and all referenced resources. UNAVAILABLE means the producer knows the payload cannot be obtained by the consumer under this handoff contract; it requires segment_count = 0 and segments_offset = 0. UNKNOWN means the producer cannot establish whether the payload is available; it also requires segment_count = 0 and segments_offset = 0. For UNAVAILABLE or UNKNOWN, declared sizes MAY be zero when unknown and MUST NOT be interpreted as evidence of an empty payload. A REQUIRED artifact marked UNAVAILABLE or UNKNOWN invalidates the CHP handoff. An optional unavailable or unknown artifact may be retained as metadata but cannot be consumed. METADATA_ONLY requires PRESENT, segment_count = 0, segments_offset = 0, logical_size = 0, and stored_size = 0. EMPTY_PAYLOAD requires PRESENT, segment_count = 0, segments_offset = 0, logical_size = 0, and stored_size = 0; the artifact's role/format contract MUST explicitly permit an empty payload. METADATA_ONLY and EMPTY_PAYLOAD are semantically distinct. CONTIGUOUS_MEMORY, SEGMENTED_MEMORY, and REFERENCED_RESOURCE require PRESENT, non-zero logical_size and stored_size, and their representation-specific non-empty extent rules.

Candidate requiredness values are REQUIRED = 1 and OPTIONAL = 2. Requiredness is evaluated in the selected profile and handoff context; it is not inferred from role or mere presence. A REQUIRED RAD MUST be critical in its common record header. An OPTIONAL RAD MAY be critical or non-critical according to whether a consumer may safely ignore it when present. A producer MUST NOT mark an artifact optional if another required artifact has a mandatory dependency on it.

Candidate integrity_status values are NOT_SUPPLIED = 0, EVIDENCE_SUPPLIED = 1, and UNAVAILABLE = 2. Reserved values are rejected; extension values require an extension contract. EVIDENCE_SUPPLIED means only that evidence is referenced by a supported security record or contract. It does not mean verified, authentic, trusted, or policy-accepted. Security evidence MUST identify this artifact_id and the exact content/representation stage it covers.

#### 7.11.3. Payload extent descriptor

Each payload extent descriptor is 32 bytes:

| Entry offset | Size | Field | Meaning |
|---:|---:|---|---|
| 0 | 8 | logical_offset | Offset in the stored payload's concatenated byte sequence |
| 8 | 8 | length | Number of stored payload bytes in this extent |
| 16 | 8 | resource_id | RDR resource identity backing this extent |
| 24 | 8 | resource_offset | Offset within the referenced RDR resource extent |

For CONTIGUOUS_MEMORY, segment_count MUST equal one, logical_offset MUST be zero, length MUST equal stored_size, and resource_id MUST resolve to exactly one RDR of kind MEMORY with locator_kind ADDRESS_RANGE in SYSTEM_PHYSICAL, GUEST_PHYSICAL, or KERNEL_VIRTUAL address space. A KERNEL_VIRTUAL extent MUST be readable at the time of consumption, either through a mapping already active at entry or through an explicit supported MAP path; the consumer MUST NOT dereference it before establishing that mapping.

For SEGMENTED_MEMORY, segment_count MUST be at least two and MUST NOT exceed 4,096. Entries MUST be sorted by ascending logical_offset and define an exact, gap-free, non-overlapping partition of [0, stored_size). The checked sum of entry lengths MUST equal stored_size. Every resource_id MUST resolve to exactly one MEMORY RDR with an ADDRESS_RANGE locator in SYSTEM_PHYSICAL, GUEST_PHYSICAL, or KERNEL_VIRTUAL space. A KERNEL_VIRTUAL extent MUST be readable at the time of consumption, either through a mapping already active at entry or through an explicit supported MAP path; the consumer MUST NOT dereference it before establishing that mapping. Different segments MAY refer to the same RDR only when their resource intervals are non-overlapping. Overlapping backing intervals require a future segment-alias definition or a supported extension.

For REFERENCED_RESOURCE, segment_count MUST equal one, logical_offset and resource_offset MUST be zero, and length MUST equal stored_size. resource_id MUST resolve to exactly one RDR whose locator_kind is OPAQUE_ID or a supported extension locator that defines byte retrieval. Because the common OPAQUE_ID locator carries no byte length or CPU address, the resource-kind contract or selected profile MUST define how the consumer obtains a bounded byte sequence and MUST guarantee that at least stored_size bytes are available and stable for the declared lifetime. If no such retrieval/extent contract is available, REFERENCED_RESOURCE is not usable and a required artifact invalidates CHP. The RAD does not turn an opaque identifier into a CPU pointer or imply that the payload is directly dereferenceable.

METADATA_ONLY and EMPTY_PAYLOAD have no payload extent descriptors. Every other PRESENT representation MUST use its specified non-zero segment_count.

For every extent, length MUST be non-zero, resource_offset + length MUST be checked for overflow, and the RDR MUST grant READ access. For ADDRESS_RANGE resources, the resulting interval MUST fit wholly within the RDR locator extent. If the RDR requires explicit mapping, the applicable architecture/profile contract MUST define a usable mapping path. The RDR MUST preserve the payload for the declared consumption lifetime. Resource ownership, sharing, access, and reclamation remain exclusively governed by RDR. A consumer MUST NOT reclaim or modify a referenced payload merely because it has parsed the RAD.

logical_size describes the decoded/logical object; stored_size describes bytes represented by the extent array. For an untransformed payload they MUST be equal. If they differ, the identified format or an applicable profile MUST define the transformation, decoding limits, and resulting logical-size validation. The ABI does not mandate a compression format or permit a consumer to guess one. Size limits and decompression/resource budgets MUST be applied before processing untrusted content.

#### 7.11.4. Dependency and relationship descriptor

Each dependency descriptor is 24 bytes:

| Entry offset | Size | Field | Meaning |
|---:|---:|---|---|
| 0 | 8 | target_artifact_id | Identity of the related KAD/RAD artifact |
| 8 | 2 | relationship_kind | Typed relationship |
| 10 | 2 | relationship_flags | MUST be zero in candidate ABI 1.0 |
| 12 | 2 | consumer_phase | Phase value defined by relationship/profile contract; zero means not specified |
| 14 | 2 | reserved | MUST be zero |
| 16 | 4 | extension_registry_id | Zero for common relationships; otherwise registered extension namespace |
| 20 | 4 | reserved | MUST be zero |

Candidate common relationship_kind values (extension_registry_id = 0):

| Value | Name | Meaning |
|---:|---|---|
| 0 | INVALID | MUST be rejected |
| 1 | REQUIRES | Target must be present and usable for this artifact to be usable |
| 2 | LOADS_BEFORE | This artifact must be consumed/initialized before the target |
| 3 | LOADS_AFTER | This artifact must be consumed/initialized after the target |
| 4 | SUPERSEDES | This artifact replaces the target under an explicit compatibility rule |
| 5 | PROVIDES | This artifact provides a named capability/content role defined by its format or profile |
| 6 | CONFLICTS_WITH | The two artifacts must not be consumed together |
| 7 | ASSOCIATED_METADATA | Target is metadata associated with this artifact |
| 8 | DERIVED_FROM | This artifact was derived from the target; provenance only |
| 9-0x7FFF | Reserved | MUST be rejected |
| 0x8000-0xFFFF | Extension | Requires a non-zero registered extension namespace |

dependency_count MUST NOT exceed 4,096. Every target_artifact_id MUST resolve to exactly one KAD or RAD artifact. Self-reference is invalid except where a future relationship definition explicitly permits it. Duplicate identical relationship entries are invalid. A REQUIRED artifact's REQUIRES target MUST be present, available, and usable; otherwise the required artifact contract fails. A dependency on an OPTIONAL artifact does not promote it implicitly: the producer MUST mark the target REQUIRED when the selected contract requires it. CONFLICTS_WITH is symmetric in effect: one declaration is sufficient to establish the conflict, and the consumer MUST treat the pair as mutually incompatible. Conflicts among required artifacts invalidate the handoff. Cycles in ordering relationships are invalid. The consumer MUST NOT infer dependency or initialization order from record order.

For common relationships, extension_registry_id MUST be zero. For an extension relationship, it MUST identify a registered namespace that defines the relationship's direction, cardinality, cycle behavior, and failure semantics. Unknown extension relationships on a critical RAD MUST be rejected; they may be ignored on a non-critical RAD only if doing so cannot affect any required artifact contract.

#### 7.11.5. Cross-record invariants and validation

1. Each RAD describes exactly one artifact, and artifact_id is unique across KAD and RAD.
2. The kernel image MUST be represented only by the KAD in the common CHP core.
3. Every required additional artifact MUST have exactly one REQUIRED, critical RAD. An optional artifact, when described, MUST have exactly one OPTIONAL RAD; its criticality MAY be critical or non-critical and is determined independently by safe-skip semantics.
4. Every payload extent reference MUST resolve to exactly one RDR of the permitted locator/resource kind, with valid access, bounds, ownership, sharing, and lifetime.
5. Every required artifact MUST be PRESENT, supported, compatible, and usable before the kernel relies on it. A required unavailable, malformed, unsupported-critical, or unresolved artifact invalidates the handoff.
6. An optional artifact failure does not invalidate the handoff unless a required dependency or selected profile makes it necessary.
7. Artifact dependencies MUST resolve within the shared KAD/RAD artifact identity namespace and MUST obey the declared relationship semantics.
8. A security-evidence reference MUST bind to the artifact identity and exact content stage; integrity status is not a policy verdict.
9. RAD payload bytes MUST remain immutable for the declared lifetime unless the applicable artifact/security contract explicitly defines a mutation or transformation boundary. KAD runtime-image mutability is governed separately by KAD segment permissions, the executable format, architecture binding, and RDR authority.
10. No artifact role, name, record order, or format label grants execution authority. Executable or interpreted content requires an explicit consumer policy and supported format.

Before using an artifact, the consumer MUST validate the fixed payload, all offsets/counts, arrays, UTF-8 name, role and format registries, availability/requiredness/criticality agreement, representation-specific extent rules, checked arithmetic, every RDR reference, dependencies, and any required integrity policy. A malformed required RAD invalidates CHP. A malformed optional non-critical RAD may be discarded only when it is safely isolated from required references and invariants. A malformed optional critical RAD MUST invalidate the handoff.

### 7.12. Cross-record identity and closure rules

The following identity namespaces are independent and MUST NOT be interchanged:

| Identity | Width | Uniqueness scope | Used by |
|---|---:|---|---|
| record instance_id | u32 | All records in one handoff | Generic record references and record indexing |
| resource_id | u64 | All RDR records in one handoff | RDR relationships and KAD/RAD resource references |
| artifact_id | u64 | KAD and all RAD records together | Artifact dependencies and security-evidence subjects |

Numeric equality between values from different namespaces is permitted and has no semantic relationship. A field MUST resolve only in the namespace explicitly named by that field. A resource reference MUST resolve to exactly one RDR resource_id; an artifact reference MUST resolve to exactly one KAD/RAD artifact_id; a generic record reference MUST resolve to exactly one record instance_id of its declared target type.

The following cross-record requirements apply to every conforming CHP handoff:

1. Exactly one critical record of each type 1, 2, 3, 4, and 6 MUST exist; BCR MUST reference the unique MRID; EPD MUST match root architecture, binding revision, and entry profile; BPIR MUST identify the processor actually executing the entry; at least one type-5 RDR MUST exist, and every RDR satisfying a mandatory resource requirement MUST be critical; type-7 RAD records are repeatable and may be absent only when no additional artifact is required or supplied.
2. Every mandatory resource reference from the handoff, KAD, RAD, or another supported core/extension record MUST resolve to exactly one RDR. The referenced RDR MUST satisfy the referring record's resource-kind, locator, access, extent, ownership, sharing, and lifetime requirements.
3. The complete metadata extent [root_pointer, root_pointer + total_size) MUST be contained in exactly one MEMORY RDR ADDRESS_RANGE in the address space in which the architecture entry profile defines root_pointer. That RDR MUST grant READ and MUST NOT grant WRITE; the producer MUST keep the metadata immutable, and the consumer MUST NOT modify it, through handoff consumption. Its lifetime MUST NOT expire before the consumer finishes parsing/copying the metadata. The endpoint MUST be checked for overflow. A producer MUST NOT rely on an undocumented virtual-to-physical inference to establish this coverage.
4. Every RDR with locator_kind ADDRESS_RANGE MUST be contained in exactly one MRID coverage entry with the same address_space_id. This includes non-memory address ranges; coverage is not limited to physical RAM.
5. Every KAD segment backing resource MUST resolve to a MEMORY RDR with an ADDRESS_RANGE locator in SYSTEM_PHYSICAL or GUEST_PHYSICAL; every RAD memory-backed payload extent MUST resolve to a MEMORY RDR with an ADDRESS_RANGE locator in SYSTEM_PHYSICAL, GUEST_PHYSICAL, or KERNEL_VIRTUAL. A KERNEL_VIRTUAL payload extent MUST be mapped and readable under the selected architecture entry profile. Every referenced subrange MUST fit within its RDR locator.
6. The KAD artifact_id and every RAD artifact_id MUST be unique in one shared artifact namespace. A RAD MUST NOT duplicate the kernel image described by KAD.
7. Every required additional artifact selected by the CHP/profile MUST have exactly one REQUIRED, critical RAD. An optional artifact may be omitted; if described, it MUST be OPTIONAL, while its criticality is independently selected according to safe-skip semantics. A present empty artifact is distinct from an absent descriptor and from a metadata-only artifact.
8. A resource whose lifetime is UNTIL_ARTIFACT_CONSUMED MUST identify every KAD/RAD artifact that directly references it through the required release-target attributes. Reclamation is permitted only after all such artifacts are consumed and RDR grants RECLAIM.
9. Unknown non-critical records and safely discardable malformed optional records MUST NOT be referenced by mandatory records or be required to establish a mandatory guarantee. If discarding a record makes a required reference unresolved or makes resource ownership/lifetime ambiguous, the handoff MUST be rejected.
10. No record order, numeric ID ordering, physical adjacency, or filename/name value carries semantic priority or resolves a conflict.

Candidate schema 1.0 minimum valid record sizes, including mandatory fixed payloads, are BCR 88 bytes, EPD 288 bytes (plus the translation-resource array when translation is enabled), BPIR 68 bytes, RDR 136 bytes, MRID 104 bytes, KAD 168 bytes, and RAD 120 bytes. The EPD architecture-state block is mandatory. The BCR selected-coverage index array and EPD translation-resource array are each subject to the common 4,096-entry and checked-arithmetic limits.


### 7.13. Normative closure rules for inventory and resource ranges

#### 7.13.1. BCR observation scope versus MRID coverage

BCR inventory_scope_mode selects the scopes for which the producer makes the BCR-level inventory-observation/completeness statement. It does not alter the MRID coverage array and does not authorize an RDR to escape MRID validation. Every RDR using ADDRESS_RANGE MUST still be wholly contained in exactly one MRID coverage entry for the same address_space_id, whether or not that coverage entry is selected by BCR. Under SELECTED_COVERAGE, entries not selected carry no BCR-level completeness claim; their own MRID completeness/provenance fields remain descriptive and MUST NOT be promoted. A selected subset MUST NOT be interpreted as a restriction on which explicitly described resources may be referenced by mandatory records. Optional inventory families require their own scope references and are never implied by BCR.

#### 7.13.2. Deterministic range-overlap validation

A consumer MUST perform overlap validation only after all ADDRESS_RANGE locators have passed checked-endpoint validation and have been grouped by the exact pair (address_space_id, unit_id). Numeric values in different address spaces MUST NOT be compared to infer overlap, containment, or aliasing. IDENTIFIER_RANGE and OPAQUE_ID locators are not address ranges and MUST NOT enter this algorithm.

For each pair of ranges in the same group:

1. Disjoint half-open intervals are valid with respect to overlap.
2. Any intersecting pair MUST have an explicit, supported relationship that explains the geometry and resource semantics. Mere matching numeric values, matching names, SHARES_WITH, DEPENDS_ON, or record order is not sufficient.
3. CONTAINS is valid only when the source resource's interval strictly contains the target interval. PARTITION_OF is valid only when the source interval is strictly contained in the target interval. The corresponding reverse-direction relationship MUST NOT be inferred. A partition child MUST NOT overlap another child of the same parent unless a separately valid ALIAS_OF relationship explains identical backing.
4. ALIAS_OF MUST be symmetric in the effective relationship graph. It asserts the same underlying resource through distinct locators; it MUST NOT be used to excuse merely coincident numeric addresses. The paired resources MUST have compatible resource kinds, byte extents, ownership, access, sharing, and lifetime. For two locators in the same address space and unit, their intervals MUST be exactly equal. For different address spaces, equality of numeric base values is irrelevant; the applicable platform/architecture contract must establish the alias mapping.
5. SHARES_WITH alone does not authorize overlapping address ranges. If two RDRs describe the same underlying bytes, ALIAS_OF is required in addition to any sharing relationship needed to describe access coordination.
6. BACKING_RESOURCE and DEPENDS_ON do not by themselves authorize overlap. They describe dependency/backing semantics, not range geometry.
7. A partial overlap that is neither strict containment nor an explicitly defined alias is invalid. Two equal intervals without ALIAS_OF are invalid duplicate descriptions. Contradictory exclusive ownership/access claims are invalid even when a relationship exists.
8. The consumer MUST validate relationship direction, target existence, resource-kind compatibility, graph-cycle rules, and ownership/access/lifetime compatibility before accepting an overlap exception. An unknown relationship MUST NOT be used to legalize an overlap.

If the consumer cannot prove that an overlap is valid under these rules, it MUST reject the affected mandatory resource set; it MUST NOT select one description by priority or silently subtract one range from another.

#### 7.13.3. Ownership/access/lifetime compatibility matrix

The following constraints supplement, and do not replace, the field-specific rules in Section 7.8:

| Ownership state | Required owner_kind | ALLOCATE / RECLAIM | Other access rights |
|---|---|---|---|
| UNASSIGNED | NONE; owner_id=0 | MUST NOT be granted | Only explicit rights guaranteed by the selected profile; no ownership or allocation is inferred |
| PRODUCER_RETAINED | Non-kernel authority | MUST NOT be granted in baseline ABI 1.0 | Only explicitly granted and enforceable consumer rights |
| TRANSFERRED_TO_KERNEL | KERNEL | May be granted only when classification, resource kind, lifetime, and all other constraints permit | Explicit rights only |
| SHARED | Non-NONE coordinating authority | Only when a supported coordination/partition contract explicitly authorizes the particular operation | Must obey sharing_policy; SHARED_READ_ONLY forbids WRITE |
| PLATFORM_MANAGED | FIRMWARE, HYPERVISOR, PLATFORM, or DEVICE | MUST NOT be granted in baseline ABI 1.0 | Only explicitly delegated and enforceable rights |

Additional constraints:

- ALLOCATE is valid only for a resource kind/classification for which suballocation is meaningful; in baseline ABI 1.0 this means MEMORY with an allocatable classification.
- RECLAIM MUST be absent for UNSPECIFIED, PERMANENT, and EXTERNALLY_MANAGED lifetimes. KERNEL_LIFETIME with release_event=NONE is not reclaimable; KERNEL_LIFETIME with EXPLICIT_KERNEL_RELEASE may be reclaimed only after the defined release action. Other conditional lifetimes require their specified release event and target.
- RECLAIM does not override references from KAD/RAD, active stack, handoff metadata, page tables, or any other live object. The latest applicable release obligation wins.
- EXECUTE is meaningful only for CPU-executable memory and MUST NOT be granted for non-memory resources. ALLOCATE MUST NOT be inferred from USABLE_RAM, and RECLAIM MUST NOT be inferred from a lifetime label alone.
- MAP MUST be present whenever REQUIRES_EXPLICIT_MAPPING is set. MAP is a permission to establish a mapping, not proof that a mapping is already active.
- SHARED_READ_ONLY MUST NOT be paired with WRITE. SHARED_COORDINATED requires a supported coordination contract. PARTITIONED requires explicit partition relationships. ALIASED requires ALIAS_OF. EXCLUSIVE MUST NOT coexist with ownership_state=SHARED.
- A producer MUST NOT emit a combination it cannot enforce at the handoff boundary. If a combination is not covered by the common rules or a supported profile/extension, it is invalid rather than implementation-defined.

#### 7.13.4. Artifact/resource lifetime closure

Before accepting any RELEASE_AFTER_ARTIFACT_ID set, the consumer MUST build the complete KAD/RAD artifact identity index and the complete reverse index of direct resource references from KAD and RAD payload extents and KAD source-copy references. For each RDR with lifetime UNTIL_ARTIFACT_CONSUMED, the set of RELEASE_AFTER_ARTIFACT_ID values MUST equal the set of distinct KAD/RAD artifact_id values that directly reference that resource. It MUST NOT omit a direct consumer or include an unrelated artifact. The resource is eligible for reclamation only after every listed artifact's applicable consumer contract has declared it consumed, all other references/obligations have ended, and RDR grants RECLAIM. An artifact dependency does not create a direct resource reference unless the dependent artifact contract explicitly says that it retains or accesses the target's backing resource.

The consumer MUST separately account for non-artifact references, including the active stack, handoff metadata, translation structures, exception tables/handlers, and platform resources. Artifact consumption never releases a resource while another live object still depends on it.

#### 7.13.5. EPD state, guarantee, and observation semantics

The architecture-specific register block records the actual entry values or explicitly defined decoded values at the instant of control transfer; it is not a general register dump. Every derived field MUST agree with the corresponding raw architectural state and selected profile. A producer MUST NOT substitute a capability value for an active-state value or report a desired state instead of the actual state.

The selected entry profile is the producer's normative guarantee: the producer MUST establish each required condition itself or rely on a named, supported platform/hypervisor contract that guarantees it through the handoff boundary. A value merely observed in a register is not, by itself, proof that an external authority will preserve the corresponding resource, handler, or access condition. Where the producer cannot directly observe a required value, it may report it only through an explicit capture/provenance mechanism defined by that field's schema (as for RISC-V delegation); it MUST NOT invent a default. Where no such mechanism exists, the producer cannot claim the profile.

Common EPD state fields describe distinct obligations: cache_state describes producer-side synchronization before transfer; coherency_state describes visibility/coherency for the declared participants; interrupt_state describes the profile's masking contract; exception_state describes safe early exception routing; fp_state/vector_state describe kernel initialization obligations, not hardware capability or trap state. Architecture-specific access-control registers remain authoritative for whether execution units are actually accessible or trapped. The consumer MUST validate both the reported raw state and the profile guarantee, without inferring one from the other.

#### 7.13.6. Active translation-resource set

The EPD translation_resources array is the canonical set of RDR resource IDs backing every page-table/translation-structure page reachable from every active translation root that is visible to the kernel at entry. It MUST include all root tables and all reachable subordinate table pages, deduplicated by resource_id and sorted ascending. It MUST NOT include unrelated allocated page-table pages that are not reachable from an active root. If multiple active roots share a table page, that resource appears once. For AArch64 with both TTBR0 and TTBR1 active, the set is the union reachable from both roots; the singular translation_root_address/resource_id pair identifies TTBR0 when active, otherwise TTBR1. A guest MUST include only guest-visible stage-1 structures; hypervisor-private stage-2 structures MUST NOT be exposed. A producer that cannot establish the complete reachable set MUST NOT claim an entry profile that requires translation enabled.

The consumer is not required to walk and adopt the producer's tables as its own address space. It MUST nevertheless be able to validate each listed resource's bounds and access, and may independently walk the active tables when the selected architecture binding requires verification of mappings for the root, entry, stack, exception vectors, or other mandatory data.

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

The consumer MUST reject values exceeding limits before allocating memory or iterating over producer-controlled counts. Every variable-length array or TLV sequence in one record MUST contain no more than 4,096 entries, and the sum of all such entries in one record MUST also not exceed 4,096. This applies to MRID coverage entries, KAD segments and source-copy references, RAD payload extents and dependencies, RDR relationships, and RDR attribute TLVs. A profile MAY impose lower limits. The consumer MUST validate count, entry size, multiplication, offset, and end bounds before iterating. BCR coverage-index arrays and EPD translation-resource arrays are subject to the same per-array and aggregate 4,096-entry limits. Parser work MUST be bounded by validated extent and count.

## 9. Common entry-register proposal

The UBS-defined root register is assigned independently of any platform or language calling convention; RISC-V64 additionally passes the boot hart ID in a1:

| Architecture | Proposed register |
|---|---|
| x86_64 | RDI |
| AArch64 | X0 |
| RISC-V64 | a0 (x10); a1 (x11) carries BPIR.identifier_value |

The register contains a pointer to the root in the address space active at entry. The pointer MUST be readable under the selected entry profile and refer to the root's first byte. If translation is disabled, the architecture binding defines its physical interpretation. Boot processor identity is carried in its mandatory record. Where the architecture uses an input register to correlate the executing processor (RISC-V64 a1), that input MUST equal BPIR.identifier_value and is a validation copy, not a second identity namespace.

Transfer is a non-returning jump, not a language-level function call. No return address is present unless an architecture supplement explicitly defines one. All registers other than the root argument and explicitly enumerated architecture state are unspecified; the consumer MUST NOT rely on incidental loader register contents.

This register allocation and the profile IDs in Section 7.2.5 are candidate ABI 1.0 conventions, not yet frozen. The EPD defines the corresponding stack, privilege, translation, interrupt/exception, cache/coherency, and architecture-state fields. Exact register clobbers and all profile-specific state requirements remain subject to architecture-manual review.

## 10. Validation sequence

A conforming consumer MUST:

1. Establish safe access to the root pointer's minimum 72-byte extent under the architecture entry contract.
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
2. Freeze the common registries and their governance: address spaces, resource kinds, locator kinds, classifications, ownership/owner kinds, access flags, sharing, lifetimes, release events, artifact roles/formats/relationships, processor namespaces, architecture/binding/profile IDs, source protocols, producer identities, and transition contracts. Extension values remain unsupported unless their registry context is explicit and registered.
3. Complete architecture-manual review of all 12 initial entry profiles, including raw register masks, exception routing, hidden state, translation roots, physical/virtual widths, cache maintenance, and platform/hypervisor provenance.
4. Publish machine-readable schema definitions and an independent validator that implements the normative framing, overlap, ownership, artifact-lifetime, and cross-record algorithms in Sections 5.4, 5.5, 7.12, and 7.13.
5. Produce language-neutral golden binary fixtures for the smallest valid handoff and representative optional/extension cases, plus malformed-input and adversarial fixtures.
6. Implement a reference Rust parser with compile-time layout assertions and explicit little-endian decoding; verify it against the golden fixtures.
7. Test at least two independently implemented producer/consumer pairs on real or faithfully emulated x86_64, AArch64, and RISC-V64 environments before declaring binary interoperability.
8. Verify little-endian-only operation against the supported platform scope and document unsupported big-endian environments.

## 13. Implementation staging

1. Review and freeze common framing (root, record header, offsets, alignment, versioning, limits).
2. Cross-review and freeze the seven candidate CHP core record payload layouts and their cross-record invariants.
3. Validate and freeze the x86_64, AArch64, and RISC-V64 entry profiles and register-state encodings against the architecture manuals.
4. Publish machine-readable constants and Rust repr(C) wire structs with compile-time size/offset assertions. Parsers MUST still decode little-endian fields explicitly rather than assume host layout.
5. Build golden fixtures and a strict parser/validator.
6. Implement a minimal producer/adapter and validate on x86_64, then AArch64 and RISC-V64.
7. Add optional record families only after the core ABI is independently interoperable.

## 14. Normative source alignment

The design is constrained by the CHP Mandatory Semantic Schema, Core Handoff Profile, Handoff Data Model, Memory and Resource Model, Artifacts and Boot Modules Model, and Architecture Bindings.

For UEFI producers, the adapter must capture the final memory map before successful ExitBootServices, use the matching current map key, preserve descriptor stride/size, and avoid post-transition dependencies on Boot Services. See the [UEFI 2.11 Boot Services specification](https://uefi.org/specs/UEFI/2.11/07_Services_Boot_Services.html).

---
**Design status:** Draft 0.6 incorporates the ABI Closure Review's normative rules for schema compatibility, extension-value handling, BCR/MRID scope, resource overlap validation, ownership/access/lifetime compatibility, artifact/resource release closure, EPD guarantee-versus-observation semantics, and translation-resource completeness. Candidate field layouts and registry assignments remain unfrozen. This document MUST NOT be treated as an interoperability guarantee until the remaining decisions in Section 12 are closed and the required fixtures, parser, architecture-manual review, and independent producer/consumer tests pass.
