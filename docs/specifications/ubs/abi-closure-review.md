# UBS Binary ABI Closure Review

**Status:** completed document-level closure review; ABI freeze not approved  
**Reviewed baseline:** ABI design draft 0.5 and the normative CHP semantic document set on `main`  
**Resulting ABI design:** draft 0.6  
**Scope:** common wire framing, seven core records, cross-record invariants, resource/artifact closure, and the 12 initial architecture entry profiles  
**Non-goal:** this review does not claim hardware conformance or independent binary interoperability.

## 1. Executive decision

The core ABI has a coherent architecture and can represent the mandatory CHP handoff. The review did not identify a need to replace the seven-record model or redesign the root/record framing. It did identify places where two independent implementations could make different decisions despite reading the same draft.

Draft 0.6 closes the document-level ambiguities listed in Section 3 and adds deterministic normative algorithms. It is **not frozen**. Registry governance, exhaustive architecture-manual verification, machine-readable schemas, golden fixtures, reference parser validation, and independent producer/consumer tests remain required.

The review distinguishes:

- **Closed:** the normative interpretation is now explicit in draft 0.6.
- **Candidate/freeze pending:** a proposed value/layout exists, but its numeric allocation or hardware semantics still require approval.
- **Implementation evidence pending:** the text is sufficiently specific to implement, but no independent executable proof has yet been produced.

## 2. Reviewed document set

The review cross-checked:

- `abi-design.md` — wire format and candidate binary layouts;
- `architecture-bindings.md` — x86_64, AArch64, and RISC-V64 entry contracts;
- `chp-mandatory-semantic-schema.md` and `core-handoff-profile.md` — mandatory cardinalities and consumer/producer obligations;
- `handoff-data-model.md` — record identity, references, framing, and snapshot semantics;
- `memory-and-resource-model.md` — resource extents, authority, access, lifetime, and reclamation;
- `artifacts-and-boot-modules-model.md` — artifact identity, representations, dependencies, and consumption;
- `processor-and-execution-model.md` — boot processor identity and execution boundary.

## 3. Findings and closure decisions

### 3.1 Schema evolution and unsupported revisions — CLOSED

**Finding:** the prior text allowed minor revisions to add optional fields while also requiring rejection of trailing bytes where no extension area exists. It did not fully define handling of a known record with an unsupported schema revision.

**Decision in draft 0.6:** the seven initial core schemas are exactly 1.0 and have no implicit extension area. A producer emits exact 1.0. A consumer never parses an unsupported schema with a guessed layout. Unsupported critical known records reject the handoff; unsupported non-critical known records may be discarded only after framing validation and only when isolated from every mandatory reference/invariant. Unknown non-critical types may be skipped after framing validation. Future layout changes require a new schema revision and explicit compatibility rule.

### 3.2 Enum extension ranges — CLOSED CONSERVATIVELY; registry governance pending

**Finding:** an extension-range integer is not self-describing where a field has no registry selector. Different vendors could otherwise assign conflicting meanings to the same value.

**Decision in draft 0.6:** extension values are rejected unless the field explicitly carries a supported registry/namespace selector. Where no selector exists, only schema-defined common values are valid. The ABI does not permit vendor-local reinterpretation of an unqualified enum value.

**Still pending:** central registry allocation and governance, including ownership, review, versioning, collision prevention, and retirement policy. Until those rules exist, extension values remain unusable in the affected core fields.

### 3.3 BCR selected scope versus MRID coverage — CLOSED

**Finding:** BCR's selected coverage could be mistaken for a filter that permits mandatory RDRs outside the selected entries to escape validation.

**Decision in draft 0.6:** BCR selection controls the scope of BCR-level observation/completeness claims only. Every range-based RDR must still be contained by exactly one MRID coverage entry, selected or not. A selected subset neither changes MRID nor weakens validation of mandatory resource references.

### 3.4 Resource overlap/alias validation — CLOSED AT ALGORITHM LEVEL

**Finding:** the prior text listed overlap constraints but did not define a deterministic pairwise validation procedure.

**Decision in draft 0.6:** ranges are compared only within the same exact address-space and unit pair. Disjoint intervals pass. Intersections require an explicit supported geometric relationship. CONTAINS/PARTITION_OF have strict directional containment rules; ALIAS_OF requires a symmetric effective relationship and compatible backing semantics; SHARES_WITH, DEPENDS_ON, and BACKING_RESOURCE do not independently legalize overlapping ranges. Unexplained partial/equal overlap is rejected. Numeric equality across address spaces never proves aliasing.

### 3.5 Ownership/access/lifetime compatibility — CLOSED AT BASELINE RULE LEVEL

**Finding:** compatibility constraints were distributed across sections and did not form one implementable baseline matrix.

**Decision in draft 0.6:** a normative matrix now states the owner namespace required for each ownership state and constrains ALLOCATE/RECLAIM. Producer-retained and platform-managed resources cannot grant those rights in baseline ABI 1.0. Shared resources require compatible sharing semantics and explicit coordination for allocation/reclamation. Permanent, externally managed, unspecified, and kernel-lifetime-without-release resources cannot be reclaimed. Other rights remain explicit guarantees, never inferred.

### 3.6 Artifact/resource release closure — CLOSED

**Finding:** RELEASE_AFTER_ARTIFACT_ID needed an explicit algorithm for proving that the list is complete and not over-inclusive.

**Decision in draft 0.6:** the consumer builds the full artifact index and reverse index of direct KAD/RAD resource references. For UNTIL_ARTIFACT_CONSUMED, the release-target set must exactly equal the distinct artifact IDs that directly reference that resource. The consumer separately accounts for non-artifact live references; artifact consumption cannot release a stack, handoff, page-table, or other still-live resource.

### 3.7 EPD guarantee versus observation — CLOSED AT CONTRACT LEVEL

**Finding:** actual register values, producer guarantees, and externally guaranteed state could be conflated.

**Decision in draft 0.6:** architecture blocks describe actual entry values or explicitly decoded values, not desired state or capability. The selected entry profile is the producer's normative guarantee. A guarantee may be established by the producer or by a named supported platform/hypervisor contract. A raw observation alone does not establish continuing authority, mapping, handler lifetime, or resource access. Where a field needs privileged capture, it must use an explicit field-specific capture/provenance mechanism; otherwise the producer cannot claim the profile.

### 3.8 Translation-resource set completeness — CLOSED AT SEMANTIC/ALGORITHM LEVEL

**Finding:** "all active translation structures" needed a precise definition to avoid both omissions and arbitrary over-reporting.

**Decision in draft 0.6:** the set is the deduplicated set of all RDR resources backing every reachable translation-table page from every active kernel-visible translation root. It is sorted by resource ID. Shared tables appear once; unrelated unreachable allocations are omitted. Guest-visible handoffs exclude hypervisor-private stage-2 structures. A producer unable to establish completeness cannot claim a translation-enabled profile.

### 3.9 RISC-V H extension versus guest execution — CLOSED

**Finding:** NON_VIRTUALIZED could be misread as requiring the H extension to be absent.

**Decision in draft 0.6:** initial S-mode profiles require V=0 and prohibit VS-mode guest entry, but do not prohibit H-extension implementation or HS-mode execution. H-extension presence alone does not make the handoff a guest. VS-mode requires a separate profile. H/VS context slots set to zero when no VS guest context is active mean not represented/not applicable, not necessarily that the underlying CSRs read zero.

### 3.10 AArch64 guest IPA description duplication — CLEANED UP

The repeated description of the IPA-width source and prohibition on reading VTCR_EL2 from EL1 has been consolidated in `architecture-bindings.md`. The ABI and architecture binding retain the same rule: the guest producer obtains IPA width from a defined hypervisor/virtual-platform contract; stage-2 internals remain hypervisor-private.

### 3.11 Index/version drift — CLEANED UP

The UBS README previously described ABI draft 0.4 while the design document was already draft 0.5. The index now points to draft 0.6 and links this review.

## 4. Core record closure matrix

| Record | Closure result | Remaining concern |
|---|---|---|
| BCR | Layout and MRID scope relationship clarified | Registry freeze and producer provenance source governance |
| EPD | State/guarantee distinction and translation-resource completeness clarified | Manual-by-manual verification of every architecture profile |
| BPIR | Identity namespace remains distinct from record/resource/artifact IDs | Freeze namespace registry and verify hardware-ID extraction rules |
| MRID | Coverage scope and completeness interpretation clarified | Freeze address-space and classification registries |
| RDR | Overlap algorithm and baseline ownership/access/lifetime matrix added | Freeze all enum/attribute/relationship registries and platform-specific contracts |
| KAD | Artifact/resource reference closure clarified | Verify format-specific segment normalization and relocation semantics |
| RAD | Artifact/resource release and dependency closure clarified | Freeze role/format/relationship registries and payload conformance vectors |

## 5. Initial entry-profile inventory

The ABI currently defines 12 candidate profile IDs:

1. X86_64_LONG_MODE_CPL0_BARE_METAL
2. X86_64_LONG_MODE_CPL0_GUEST
3. AARCH64_EL1_BARE_METAL
4. AARCH64_EL2_BARE_METAL
5. AARCH64_EL1_GUEST
6. AARCH64_EL1_BARE_METAL_MMU_OFF
7. AARCH64_EL2_BARE_METAL_MMU_OFF
8. RISCV64_S_MODE_BARE
9. RISCV64_S_MODE_SV39
10. RISCV64_S_MODE_SV48
11. RISCV64_S_MODE_SV57
12. RISCV64_M_MODE_BARE

The profile inventory and candidate IDs are explicit, but the review does **not** certify every register mask, exception routing path, page-table format, cache operation, or platform handoff mechanism against all relevant architecture manuals. That is a separate mandatory freeze gate.

### 3.9 x86_64 entry ABI supplement — IMPLEMENTATION BASELINE ADDED; FREEZE PENDING

The `x86_64-entry-abi.md` supplement fixes the 128-byte x86_64 EPD architecture block offsets, profile IDs, first-instruction register convention, CR0/CR3/CR4/EFER/RFLAGS invariants, descriptor-table and early-IDT requirements, stack contract, APIC-ID selection fallback, and UEFI ExitBootServices transition constraints. It also corrects the IDTR limit interpretation: 32 16-byte gates require a 512-byte table and therefore an IDTR limit of at least 511, not 512. Revision 0.2 corrected a confirmed CR4 contradiction: CR4.MCE is required to be 1 and CPUID.01H:EDX.MCE must report support. Revision 0.5 now requires a loaded 64-bit TSS (TR may not be null), fixes normalized GDT selectors and descriptor contents, defines a 104-byte TSS and dedicated IST stacks for #DF/NMI/#MC/#PF, constrains all early IDT entries to 64-bit interrupt gates, and explicitly disables FRED. Revision 0.3 records further Intel/AMD cross-review decisions: preserve AMD CR0 low reserved fields rather than rewriting them, explicitly exclude CR3 LAM controls, define CR3.PWT/PCD and PCID transition behavior, gate enabled LA57/PCID/SMEP/SMAP/NXE features on CPUID support, and clear vendor-defined AMD EFER feature controls.

This remains an implementation baseline, not an independently interoperable frozen architecture ABI. The cross-review has identified and corrected this first critical issue; full register-by-register Intel/AMD review, machine-readable assertions, executable fixtures, and hardware/emulator conformance remain outstanding. The first loader target is the bare-metal profile only; the guest profile remains outside its implementation scope.

## 6. Remaining blockers before ABI freeze

1. **Registry governance:** allocate and freeze all common IDs and define extension registration, collision handling, versioning, and retirement.
2. **Architecture conformance audit:** verify all 12 profiles against the relevant architecture manuals and platform contracts, including edge cases and hidden state. The x86_64 supplement is a first implementation baseline; its initial Intel/AMD cross-review corrected the CR4.MCE/#MC contradiction and clarified CR0 reserved bits, CR3 LAM/PCID behavior, CPUID feature gates, and AMD EFER controls. Supplement 0.4 adds PAT/MTRR effective-memory-type rules, per-resource CACHE_POLICY requirements, physical-width reductions for AMD SME/SEV and Intel TME, and a fail-closed boundary for encrypted-address metadata that lacks a registered handoff representation. Complete vendor-specific cache-type table validation, independent descriptor-byte verification, register-by-register review, and executable conformance evidence remain pending.
3. **Machine-readable schema:** publish field offsets, sizes, alignment, enum domains, cross-field constraints, and per-record validation in a language-neutral machine-readable form.
4. **Reference parser:** implement strict explicit-little-endian parsing and semantic validation; add compile-time layout assertions for published Rust wire types.
5. **Golden fixtures:** create positive fixtures for every profile and representative negative fixtures for malformed framing, offsets, references, overlaps, ownership, lifetime, and unsupported extensions.
6. **Independent interoperability:** at least two independently implemented producer/consumer pairs must exchange the same fixtures and boot successfully on supported x86_64, AArch64, and RISC-V64 targets or faithful emulators.
7. **Platform scope:** publish the concrete supported firmware/loader/hypervisor combinations. Architecture support alone does not imply universal compatibility with every board or boot protocol.

## 7. Exit criteria

The ABI may be declared frozen only when all of the following are true:

- all candidate numeric registries and schema layouts are approved and versioned;
- all 12 entry profiles pass manual review and have executable conformance tests, including the normalized x86_64 GDT/TSS/IDT/IST/FRED constraints;
- every mandatory field and cross-record rule has a deterministic parser/validator implementation;
- positive and negative golden fixtures pass in at least two independent implementations;
- at least one real or faithful emulated producer/consumer boot path exists for each supported architecture;
- all known ambiguities are either resolved normatively or explicitly excluded from ABI 1.0.

## 8. Final decision

**ABI Closure Review: document-level closure accepted; ABI freeze rejected pending the blockers in Section 6.**

Draft 0.6 is a substantially more deterministic implementation target than draft 0.5. It is suitable for beginning machine-readable schema and validator work in parallel with the remaining architecture review. It is not yet an interoperability guarantee.
