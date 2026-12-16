# UBS Artifacts and Boot Modules Model

**Status:** Normative semantic model for CHP-referenced concepts; binary ABI deferred
**Scope:** Description, delivery, validation, dependencies, and lifetime of kernel-adjacent boot artifacts  
**Parent specification:** [Unified Boot Specification](../ubs.md)  
**Normative status:** Not yet frozen; this document defines proposed semantics, not a binary ABI

## 1. Purpose

This document defines how a UBS producer describes objects supplied to a kernel as part of the boot handoff. These objects include the kernel image, initial filesystem images, initramfs/initrd payloads, boot modules, configuration, command-line data, microcode or firmware payloads, symbols, diagnostics, and other explicitly typed data.

The model defines artifact identity, content description, location, representation, integrity metadata, dependencies, availability, ownership, access, and lifetime. It is independent of executable formats, storage formats, compression algorithms, and the mechanism by which an object was obtained.

An artifact is a logical object. Its bytes may be stored contiguously, fragmented across memory, embedded in the handoff, or represented by a platform-specific mechanism. The artifact model must not assume that every artifact is a single physical memory range.

## 2. Design principles

1. **Logical object first.** Identify what an artifact is independently of where its bytes happen to reside.
2. **Explicit content semantics.** A name, filename extension, or producer label is not sufficient to establish a content format or purpose.
3. **Separate location from identity.** Moving or remapping an artifact must not change its handoff-local identity.
4. **Explicit representation.** Contiguous, segmented, embedded, and opaque representations must be distinguishable.
5. **Bounded interpretation.** Every byte-bearing object has a defined extent and validated representation.
6. **Integrity is not authenticity.** A checksum detects accidental changes; trust requires a verification policy and evidence.
7. **Explicit dependencies.** Load order, runtime dependencies, and semantic associations are typed relationships.
8. **Shared resource semantics.** Storage ownership, access rights, and reclamation use the Memory and Resource Model.
9. **No implicit execution.** Supplying an artifact does not authorize the kernel to execute, load, or trust it.
10. **Boot-model independence.** The model works for firmware, custom loaders, chainloading, kexec, virtual machines, and embedded systems.
11. **Immutable snapshot.** Artifact metadata and referenced content remain stable for their declared lifetime.
12. **No format mandate.** UBS does not require ELF, PE/COFF, a particular initramfs format, or a specific configuration syntax.

## 3. Terminology and artifact classes

An **artifact** is a logical object supplied, identified, or explicitly referenced by the producer. A **payload** is the byte content associated with an artifact. A **representation** describes how that payload is located and accessed. A **role** describes the artifact's intended function in the boot contract.

Proposed broad artifact classes include:

- kernel image;
- boot module or auxiliary executable;
- initial filesystem image;
- initramfs/initrd;
- configuration object;
- command-line or boot-argument object;
- firmware or device firmware payload;
- CPU microcode payload;
- hardware description payload;
- symbol, debug, or diagnostic data;
- security metadata or measurement manifest;
- recovery or fallback image;
- opaque platform-defined object.

Classes are semantic categories, not final numeric identifiers. New classes may be introduced without changing existing meanings.

An artifact may have multiple roles only where the definition explicitly allows it. A kernel image must not be inferred from a generic executable class or from a filename.

## 4. Artifact identity and metadata

### 4.1. Handoff-local identity

Every artifact record has a unique identity within the handoff. References to an artifact use this identity, not its physical address, record order, filename, or content digest.

Identity remains stable for the lifetime of the handoff. It need not remain stable across boots.

### 4.2. Descriptive metadata

An artifact may provide:

- semantic class and role;
- human-readable name or label;
- content format and format revision;
- producer and source provenance;
- declared version or build identifier;
- target architecture or platform constraints;
- intended consumer or subsystem;
- content length and representation;
- optional content digest and algorithm;
- optional signature or verification evidence reference;
- dependencies and relationships;
- availability, ownership, access, and lifetime.

Human-readable names are descriptive only. They must not be used as unique identifiers or trusted pathnames.

### 4.3. Unknown metadata

Unknown values must be represented as unknown or absent according to the field definition. Empty strings, zero values, and all-zero digests must not be used as generic unknown sentinels unless the field definition explicitly assigns that meaning.

## 5. Artifact payload representation

### 5.1. Representation kinds

The model should support at least:

- **Contiguous memory:** one bounded memory extent contains the payload.
- **Segmented memory:** an ordered or unordered set of extents forms the payload according to an explicit assembly rule.
- **Embedded data:** payload bytes are contained within the handoff storage.
- **Referenced object:** payload is identified through another typed object or platform facility.
- **Opaque representation:** payload access is defined by a namespaced platform binding.

A representation definition must state whether the payload is directly readable by the kernel at entry, requires mapping, or requires a platform-mediated operation. A common profile should not assume firmware services remain callable.

### 5.2. Contiguous payloads

A contiguous representation identifies one bounded extent and its address-space kind. The extent must be validated for overflow, alignment where required, and containment within an appropriate resource description.

Physical contiguity must not be inferred from virtual contiguity or from a single opaque pointer.

### 5.3. Segmented payloads

A segmented representation identifies each segment and defines the logical order in which segments form the payload. Each segment has its own bounded extent and address-space semantics.

The producer must state whether segments are required to be adjacent, whether zero-length segments are valid, and whether the segment list itself is part of the handoff snapshot.

A consumer must validate total-length arithmetic and reject overlapping or contradictory segments unless the artifact format explicitly permits them.

### 5.4. Alignment and mapping

Artifact definitions may require alignment, addressability, cacheability, or mapping properties. These constraints must be explicit and must refer to the Memory and Resource Model.

The producer must not imply that a payload is directly dereferenceable merely because it supplies a CPU physical address. The applicable architecture binding defines how the kernel accesses the location.

### 5.5. Empty and absent payloads

A metadata-only artifact may have no payload. A payload-bearing artifact with a zero-length extent is distinct from an absent artifact.

The artifact type must define whether empty content is valid. A required kernel image or required initial filesystem must not be represented by an empty payload.

## 6. Content format and interpretation

The artifact record identifies the format where known, including a namespace and revision or compatibility rule. Format identifiers must not rely solely on filename extensions or guessed magic values.

UBS does not prescribe a universal executable format or filesystem archive format. The kernel or a subsystem may support multiple formats.

A consumer must validate the content format before interpreting it. It must not treat a producer's role label as proof that the bytes conform to that format.

For executable artifacts, the applicable image-format specification defines load segments, relocation, entry points, permissions, and architecture compatibility. UBS describes the artifact and its relationship to the handoff; it does not replace the executable format specification.

## 7. Kernel image relationship

The kernel image that receives control is a special artifact role. Its record may identify the loaded image extent, declared image format, architecture, image version, and any associated metadata.

The record must not imply that the image can be relocated or re-entered unless the image contract explicitly permits it.

The active entry point and initial execution state are defined by the architecture binding and Processor and Execution Model. The artifact record may reference image metadata, but must not duplicate or override the entry contract.

The kernel image's memory ranges must be represented consistently with the Memory and Resource Model, including ownership, access, lifetime, and reclamation constraints.

A producer may describe the image as already relocated, position-independent, fixed-address, or otherwise constrained only where the applicable image format or profile defines those semantics.

## 8. Boot modules and auxiliary executable objects

A boot module is an auxiliary artifact supplied for use by the kernel or a subsystem. Examples include drivers, early userspace components, microcode, firmware payloads, recovery components, or platform-specific executable extensions.

A module record should identify:

- module role and content format;
- target architecture or platform constraints where applicable;
- required or optional status within the selected profile;
- load or activation phase, if defined;
- dependencies and conflicts;
- whether the object is executable, data-only, or interpreted;
- integrity metadata and trust evidence references;
- payload representation and lifetime.

The term “module” must not imply that the kernel supports dynamic kernel-module loading. It describes a supplied object; the consuming subsystem defines whether and how it is used.

The producer must not cause an artifact to execute merely by marking it as a module. Execution requires an explicit kernel policy and a supported format.

## 9. Initial filesystem and userspace payloads

Initial filesystem artifacts may include an initramfs archive, initrd image, memory-backed filesystem image, or another profile-defined root-environment object.

The record should identify:

- filesystem or archive format;
- whether the payload is compressed and, if known, the compression format;
- logical and stored sizes where they differ;
- whether the payload is a complete root environment, an overlay, or supplemental content;
- required extraction or mounting constraints;
- dependencies on other artifacts;
- whether the payload may be modified or reclaimed after consumption.

UBS does not prescribe a VFS, archive layout, pathname policy, or userspace initialization model.

A producer must distinguish an archive that the kernel is expected to unpack from a block image that must be exposed as a device. These are different artifact roles and consumption contracts.

## 10. Configuration and boot arguments

Configuration artifacts carry structured or opaque configuration data for the kernel or a named subsystem. A boot-argument object carries parameters intended for a defined consumer.

The record must identify the encoding or syntax where known, character encoding for textual data, length, and whether the data is NUL-terminated or length-delimited. Consumers must not assume a terminator exists outside the declared extent.

A command line is not an unrestricted authority channel. Each consumer defines recognized options, validation, precedence, and security-sensitive behavior.

The producer should preserve the original argument sequence and source provenance where that matters. If multiple sources are merged, the merge order and conflict rules must be defined by the applicable profile.

Sensitive values should not be placed in command-line data where they may be exposed through logs or diagnostics. UBS does not define secret-delivery mechanisms; those require a dedicated secure channel.

## 11. Dependencies, ordering, and relationships

Artifacts may reference other artifacts through typed relationships, including:

- **Requires:** the referenced artifact must be available for this artifact to be usable.
- **Loads before/after:** a sequencing constraint for a defined consumer.
- **Supersedes:** a version or payload replaces another under explicit compatibility rules.
- **Provides:** an artifact supplies a named capability or content role.
- **Conflicts with:** the two artifacts cannot be consumed together under the stated conditions.
- **Associated metadata:** a manifest, symbol file, signature, or configuration describes another artifact.
- **Derived from:** provenance relationship to a source artifact.

Every relationship must define direction, cardinality, and failure behavior. Dependencies must not be inferred from names or record order.

A dependency graph may contain cycles only where the relevant relationship type explicitly permits them. Required dependency cycles that cannot be resolved must invalidate the affected artifact set.

The model must distinguish producer loading order from kernel consumption order. A producer may load all payloads before handoff even when the kernel later consumes them in a different sequence.

## 12. Integrity, authenticity, and verification

### 12.1. Integrity metadata

An artifact may carry a digest over a precisely defined byte sequence. The record must identify the algorithm, digest length, and coverage semantics.

For segmented content, the specification must define whether the digest covers the concatenated logical payload, individual segments, or a manifest of segment descriptors.

A digest supports integrity checking but does not establish who produced the artifact or whether it is authorized.

### 12.2. Authenticity and signatures

Signatures, certificates, manifests, and verification evidence are represented through typed references to security records or external objects. Their interpretation belongs to the Security model and applicable trust policy.

A signature being present does not mean it is valid. A producer's statement that an artifact was verified is an assertion unless accompanied by evidence and a trust context that the consumer can evaluate or explicitly trust.

### 12.3. Measurement

Measured-boot information may associate a measurement with an artifact identity and a defined content scope. The measurement record must identify the measurement algorithm, measured bytes, event ordering, and relevant authority where available.

A measurement is not equivalent to successful policy verification.

### 12.4. Mutation after verification

If an artifact can be modified after verification, the record must identify that possibility and the lifetime of the verified state. A consumer must not assume that a digest or signature remains applicable after decompression, relocation, patching, or other transformations unless the evidence covers the resulting content or the transformation is defined.

## 13. Ownership, access, and lifetime

Artifact payloads are resources. Their ownership, access rights, sharing, and reclamation are governed by the Memory and Resource Model.

The artifact record references or identifies the corresponding resource extent(s), but must not duplicate resource authority semantics.

Relevant lifetime conditions include:

- retained for the entire kernel lifetime;
- retained until the artifact is consumed;
- retained until a named subsystem has initialized;
- retained until explicitly released;
- transferred permanently to the kernel;
- managed externally and not reclaimable by the kernel.

The producer must ensure payload bytes remain available for the declared lifetime. The kernel must not reclaim producer-owned or platform-managed memory merely because it has read the artifact metadata.

The consumer should copy or transform payloads into kernel-owned storage when required by its own lifetime model, then release the original resource only when the handoff contract permits it.

## 14. Availability and requiredness

Artifact presence and artifact usability are separate.

A record may state whether the artifact is:

- present and accessible;
- present but not directly accessible;
- present with restrictions;
- unavailable;
- optional and omitted;
- unknown.

Requiredness is contextual and must be tied to a profile, boot mode, or explicit dependency. An artifact can be optional in the common core but required by a selected profile.

If a required artifact is unavailable, malformed, incompatible, or fails required integrity validation, the consumer must fail the affected requirement or use an explicitly declared fallback. It must not silently substitute an unrelated artifact.

## 15. Versioning and compatibility

Artifact format versions and artifact content versions are distinct from UBS record schema revisions.

A record schema revision governs interpretation of metadata. A content format revision governs interpretation of payload bytes. A product/build version is descriptive unless a compatibility rule gives it normative meaning.

Compatibility declarations should identify:

- supported architecture or machine class;
- minimum or maximum consumer version where applicable;
- required capabilities;
- incompatible versions or features;
- fallback behavior.

Version strings must not be compared lexicographically unless their format explicitly defines that comparison.

Unknown non-critical artifact metadata may be ignored only when doing so cannot change the interpretation or safe consumption of the payload. Unknown critical roles, formats, or dependency semantics require rejection of the affected artifact contract.

## 16. Boot-model independence

### 16.1. Firmware-mediated boot

A firmware loader may obtain artifacts from filesystems, network services, firmware volumes, or other sources. UBS describes the resulting objects and their memory representation; it does not require firmware access to continue after handoff.

### 16.2. Native or custom loader

A custom loader may load artifacts from a custom filesystem, flash layout, network transport, or embedded image. It reports the same content, representation, ownership, and lifetime semantics without implementing firmware protocols.

### 16.3. Chainloading

A chainloader must preserve artifact identities or provide explicit remapping of references, retain payloads for their declared lifetimes, and preserve integrity/provenance evidence where valid.

It must not claim that an inherited artifact was verified by the chainloader unless it performed or can substantiate that verification.

### 16.4. Kernel-to-kernel or kexec-style boot

A preceding kernel may construct artifacts in memory, reuse existing payloads, or pass objects that remain owned by the preceding environment. The new handoff must describe actual extents, access, lifetime, and authority.

The new kernel must not assume that artifacts were loaded by firmware or that their memory has cold-boot initialization properties.

### 16.5. Hypervisor and virtual machines

A hypervisor may supply kernel images, initramfs payloads, configuration, or virtual firmware objects. Guest-visible artifacts must use guest address-space semantics and must not expose host physical addresses.

The hypervisor's claims about provenance, integrity, and lifetime remain subject to the guest's trust model.

### 16.6. Embedded and fixed-layout systems

An embedded producer may describe artifacts embedded in flash, ROM, or fixed memory. If a payload is not directly accessible as ordinary memory, the record must use a platform-defined representation and identify the required access authority.

A fixed-layout profile may omit dynamic artifact discovery while still providing explicit identities, bounds, and compatibility semantics.

### 16.7. Direct and minimal boot

A minimal handoff may provide only the kernel image and a small set of required artifacts. It must not imply that omitted optional artifacts are unavailable platform-wide unless the relevant inventory is complete.

## 17. Validation

A consumer must validate artifact metadata and payload representations before use.

Validation should include:

1. **Identity:** artifact identities are unique and every reference resolves.
2. **Schema:** record type, revision, extent, multiplicity, and criticality are supported.
3. **Role:** the artifact role is valid for the selected profile and consumer.
4. **Representation:** every segment and external reference is bounded and uses a permitted address space.
5. **Arithmetic:** offsets, lengths, alignment, segment totals, and digest coverage are checked for overflow and inconsistency.
6. **Content:** format identifiers and payload structure are validated before parsing or execution.
7. **Compatibility:** architecture, platform, version, and capability constraints are satisfied.
8. **Dependencies:** required dependencies resolve and conflicts are handled.
9. **Integrity:** required digests or verification evidence are evaluated according to policy.
10. **Ownership:** payload resources are accessible under the declared access rights and remain valid for the required lifetime.
11. **Cross-model consistency:** payload extents do not contradict memory/resource records; kernel image metadata agrees with the architecture entry contract.
12. **Requiredness:** all artifacts required by the selected profile are present and usable.

A consumer must reject malformed or unsupported critical artifact semantics rather than guessing. Optional artifact failure should not invalidate the whole handoff unless a profile or dependency makes that artifact required.

## 18. Security considerations

Artifacts are untrusted input, including artifacts supplied by firmware or a preceding kernel.

The consumer must:

- validate every extent and reference before reading;
- enforce size limits before allocating memory or decompressing;
- validate archive and executable structures defensively;
- prevent integer overflow and out-of-bounds access;
- verify architecture and platform compatibility;
- apply explicit trust policy before executing or loading code;
- distinguish integrity checks from authenticity verification;
- bind verification evidence to the exact content and transformation stage;
- avoid executing configuration or data artifacts merely because they are present;
- treat command-line options as untrusted input;
- preserve resource ownership and avoid premature reclamation;
- avoid leaking host addresses or secrets into guest-visible metadata;
- reject unknown critical formats or roles.

A decompressor or parser must be treated as an attack surface. Profiles should define maximum payload sizes, expansion limits, nesting limits, and resource budgets where relevant.

## 19. Relationship to other UBS models

- The [Handoff Data Model](handoff-data-model.md) defines artifact record identity, references, criticality, provenance, and snapshot consistency.
- The [Memory and Resource Model](memory-and-resource-model.md) defines payload extents, address spaces, ownership, access, sharing, lifetime, and reclamation.
- The [Processor and Execution Model](processor-and-execution-model.md) defines the active kernel entry context and architecture-level execution guarantees.
- The [Device and Platform Model](device-and-platform-model.md) describes devices that may supply or consume artifacts, including storage and firmware facilities.
- Architecture bindings define executable image entry semantics, relocation constraints, and access requirements.
- The Security model defines trust anchors, signature validation, measurements, and policy.

Artifact records must not redefine resource semantics, and artifact metadata must not override the architecture entry contract or security policy.

## 20. Proposed conformance profiles

The following profile categories are proposed and are not final identifiers:

- **Kernel-only profile:** only the kernel image and mandatory handoff metadata are required.
- **Initial-filesystem profile:** includes a required initramfs/initrd or equivalent initial root artifact.
- **Modular boot profile:** supports multiple typed boot modules and dependency relationships.
- **Verified-artifact profile:** requires defined integrity and authenticity evidence for selected artifacts.
- **Embedded image profile:** supports fixed-layout or ROM/flash-backed artifact representations.
- **Virtualized boot profile:** supports hypervisor-supplied artifacts and guest-scoped locations.
- **Recovery profile:** defines primary/fallback image and artifact selection semantics.

Profiles may combine compatible categories and add stronger guarantees without weakening common semantics.

## 21. Semantic decisions closed for CHP

The artifact model is closed at the logical-semantic level as follows:

1. The loaded kernel is represented by exactly one mandatory kernel artifact descriptor in CHP. The root and architecture entry profile may identify the entry point and execution contract, but they do not replace the kernel artifact's identity, representation, and occupied-resource correlation.
2. Additional required artifacts are represented by one descriptor per logical artifact. Optional artifacts may be supplied without becoming mandatory merely by being present.
3. Artifact identity is handoff-local. Role, content format (or explicit opaque status), representation, requiredness, availability, backing resources, ownership, and lifetime are distinct properties.
4. Contiguous, segmented, embedded, externally referenced, and opaque payload representations remain distinct. Segmented payloads define deterministic logical ordering and mapping to bounded backing extents. Gaps, overlaps, and transformations are explicit.
5. Content-format identifiers use a namespaced extensible vocabulary. Unknown formats may be retained as opaque data; a consumer MUST reject an unknown format only when interpretation is required by a mandatory contract or critical extension.
6. Dependencies and initialization ordering are typed relationships. Dependency cycles are invalid unless a future explicitly defined relationship type permits them without implying an impossible ordering.
7. Integrity, authenticity, verification, measurement, and policy acceptance remain distinct. Verification binds to an exact subject and byte/representation coverage; mutation or transformation requires a new or explicitly chained result.
8. Command-line/configuration data is modeled as a typed artifact or configuration object according to its semantics; it is not implicitly executable or trusted.
9. An absent optional artifact and a present-but-empty artifact are distinct states. Requiredness and availability are independent.

Numeric artifact-role tags, format registries, digest/signature encodings, dependency tag values, and exact segmented-payload wire layouts remain ABI or extension work.

## 22. Design summary

The UBS Artifacts and Boot Modules Model treats every supplied boot object as a typed logical artifact with an explicit role, content format, representation, dependencies, integrity context, availability, and lifetime.

It separates artifact identity from storage location, integrity from authenticity, producer loading order from kernel consumption order, and object description from permission to execute or reclaim it. This allows the same kernel-facing contract to support conventional bootloaders, custom loaders, chainloading, kexec, virtual machines, and embedded systems without imposing one executable, filesystem, or module format.

## 23. Normative artifact requirements

The mandatory CHP artifact schemas are defined in [CHP Mandatory Semantic Schema](chp-mandatory-semantic-schema.md).

- **UBS-ART-001:** Every artifact MUST have unique identity, role, format (or explicit opaque status), payload representation, and requiredness/availability.
- **UBS-ART-002:** Memory-backed payloads MUST identify bounded extents and resource identities; non-memory payloads MUST use typed bounded locators.
- **UBS-ART-003:** Contiguous, segmented, embedded, referenced, and opaque representations MUST remain distinct; contiguity MUST NOT be inferred.
- **UBS-ART-004:** Segmented payloads MUST define ordering and logical-to-backing extent mapping; invalid gaps/overlaps MUST be rejected unless explicitly permitted.
- **UBS-ART-005:** Ownership, access, and lifetime MUST be explicit and consistent with referenced resources.
- **UBS-ART-006:** Relevant dependencies/order MUST be explicit; undefined dependency cycles MUST be rejected.
- **UBS-ART-007:** Requiredness is independent of availability; a missing/inaccessible required artifact MUST reject the selected profile.
- **UBS-ART-008:** Integrity, authenticity, verification, and measurement MUST remain distinct. A digest is not proof of origin or authorization.
- **UBS-ART-009:** Integrity metadata MUST identify algorithm and exact covered bytes/representation.
- **UBS-ART-010:** Mutation after verification MUST invalidate or explicitly qualify the prior result.
- **UBS-ART-011:** Names, paths, labels, and versions MUST NOT prove identity or authenticity.
- **UBS-ART-012:** Backing storage MUST remain available until every declared consumer has completed its consumption condition.
- **UBS-ART-013:** Absent optional artifact and present-but-empty artifact MUST be distinguishable.
