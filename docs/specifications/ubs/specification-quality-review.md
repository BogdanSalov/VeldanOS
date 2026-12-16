# UBS Specification Quality and Feasibility Review

**Status:** Editorial and engineering review; non-normative  
**Review scope:** Historical semantic/engineering review; ABI design draft 0.4 was added after this review snapshot  
**Repository revision reviewed:** `main` at the review's starting revision  
**Purpose:** Identify contradictions, implementation blockers, and the boundary between adapter-only integration and source-loader changes.

## 1. Executive result

The UBS architecture is technically feasible. A common handoff can be produced for UEFI, GRUB/Multiboot2, Limine, U-Boot, coreboot, hypervisor, kexec, and embedded boot paths without requiring every upstream loader to implement UBS natively.

The preferred integration is a **kernel-linked early entry shim** or a separate second-stage loader. It consumes the source protocol, constructs a fresh CHP handoff, establishes the selected CHP entry state, and transfers control to the canonical kernel consumer. The shim is part of the producer side of the UBS boundary; it is not the normal kernel parser running after the boundary.

An upstream loader change is required only when no later stage can obtain a mandatory fact, preserve a required resource, or establish the required entry state. A shim cannot reconstruct information that was never exposed or regain authority that the source environment has already withdrawn.

At the time of this review, the documents defined a normative semantic CHP baseline but not a binary interoperability standard. ABI design draft 0.4 has since added candidate wire layouts for all seven core records, parser limits, cross-record rules, and architecture entry-state blocks. Those candidate layouts still require registry freeze, architecture-manual review, canonical errors, golden fixtures, and independent implementation testing.

## 2. Findings and dispositions

### F-01 — Adapter placement was underspecified

**Severity:** High  
**Affected documents:** Core Handoff Profile; Implementation and Compatibility Review; UBS overview.

The previous wording described adapters as translators but did not define whether an adapter could be linked into the kernel, whether it ran before or after the handoff boundary, or who established the final CPU state. This could lead implementers to write a Rust parser that is entered under an incompatible source state and assume that it can repair the state retroactively.

**Required rule:** A kernel-linked shim is a CHP producer only while it executes under the source protocol's entry contract. It must build and validate the CHP snapshot, establish the CHP entry state, and branch to a distinct CHP consumer entry. Ordinary consumer code cannot retroactively satisfy entry preconditions.

**Disposition:** Added to CHP section 7.1 and compatibility review section 3.2.

### F-02 — Loader modification was presented too broadly

**Severity:** High  
**Affected documents:** Implementation and Compatibility Review; CHP compatibility table.

The statement that existing loaders must be extended or paired with a shim could be read as requiring upstream changes in every integration. This is not necessary. A kernel image may include a source-protocol-specific entry shim, and a second-stage loader may provide the same bridge.

**Required rule:** Modify the source loader only when mandatory inputs or authority cannot be obtained by a later stage, or when the source entry state cannot be bridged. Conformance belongs to the complete producer-to-consumer path, not necessarily to the upstream loader.

**Disposition:** Compatibility guidance and per-loader integration paths updated.

### F-03 — Source facts and adapter-established guarantees were conflated

**Severity:** High  
**Affected documents:** Core Handoff Profile; Implementation and Compatibility Review.

An adapter cannot invent a missing firmware reservation, security measurement, or complete memory map. However, it can establish new guarantees through actions it controls: allocate a new stack, allocate handoff storage, record its own allocations, identify the executing CPU, install temporary mappings, and switch to a defined entry state.

**Required rule:** Distinguish (a) facts imported from the source protocol, (b) facts obtained through another still-available platform interface, and (c) guarantees established by adapter actions. Each claim needs provenance and must be within the adapter's authority.

**Disposition:** Added to CHP section 7.1 and compatibility review section 3.2.

### F-04 — Resource accounting needed a practical boundary

**Severity:** Medium  
**Affected documents:** Core Handoff Profile; Memory and Resource Model.

The requirement to account for the handoff root, records, and referenced storage could be misread as requiring a separate memory record for every record. That is unnecessary. A single contiguous backing allocation may contain the root and many records. Conversely, the producer must account for every backing allocation it creates or references for mandatory objects.

**Required rule:** Resource accounting describes backing extents and their semantic use, not one resource record per metadata record. A range offered as generally allocatable must have a known extent, classification, ownership transfer, access rights, and lifetime. Unknown properties on unrelated optional resources must not be promoted into guarantees.

**Disposition:** Clarified in CHP section 4.4.

### F-05 — Semantic specification is not yet a binary implementation contract

**Severity:** Critical for interoperability; not an architectural feasibility defect.  
**Affected documents:** All UBS documents.

The normative CHP semantic baseline intentionally defers root and record layouts, primitive widths, byte order, reference encoding, binary field layouts, numeric identifiers, register conventions, and hard limits. Therefore it is not possible to write two independent interoperable binary implementations from the current text alone.

**Required rule:** Keep the semantic profile separate from the ABI. The ABI must normatively define every field, size, alignment, reference, limit, compatibility rule, and entry register before claiming binary interoperability.

**Disposition:** Semantic closure is complete and recorded in [CHP Semantic Closure Review](semantic-closure-review.md). The binary interoperability blocker remains until the ABI and conformance suite are specified and tested.

### F-06 — The corpus mixes normative rules and design rationale

**Severity:** Medium  
**Affected documents:** Overview and semantic model documents.

The corpus contains normative statements, design rationale, examples, recommendations, and deferred decisions. This is acceptable in a draft, but each final normative document must clearly separate these classes. Words such as “preferred”, “conceptual”, “recommended”, and “should” must not accidentally determine wire behavior or override a MUST-level rule.

**Required rule for final publication:**
- Normative requirements use the defined RFC 2119/8174 keywords in uppercase.
- Rationale and examples are labelled non-normative.
- Every record/profile definition states requiredness, multiplicity, valid values, reference rules, validation, and failure behavior.
- Open decisions are listed explicitly and cannot be relied upon by conforming implementations.

**Disposition:** CHP explicitly states its normative keyword convention and draft status. The semantic closure pass has reconciled the model-level requirements and their status. A separate ABI editorial pass must still ensure that every wire field has requiredness, multiplicity, valid values, reference rules, validation, and failure behavior.

### F-07 — “Unknown” and “unavailable” cannot satisfy mandatory requirements by default

**Severity:** High  
**Affected documents:** Core Handoff Profile; Handoff Data Model; Memory and Resource Model.

The model correctly distinguishes unknown, unavailable, not applicable, and partial knowledge. The key conformance rule must remain explicit: a mandatory field cannot be made conforming by setting it to unknown unless the profile explicitly permits that state. Partial inventory is valid only with a bounded scope and must never make omitted memory implicitly usable.

**Disposition:** Retained and reinforced in CHP sections 4.4 and 6.

### F-08 — Architecture entry contracts are still descriptions, not complete ABI profiles

**Severity:** Critical for binary interoperability.  
**Affected documents:** Architecture Bindings; Core Handoff Profile.

The architecture document correctly identifies x86_64, AArch64, and RISC-V64 concerns, but exact register conventions, clobbers, stack alignment, page-table transition rules, interrupt/exception requirements, cache maintenance, and platform-specific entry assumptions are not yet frozen.

**Required rule:** Do not claim a standardized architecture entry ABI until each supported profile has exact normative preconditions, inputs, clobbers, and a testable transition contract.

**Disposition:** Deferred to architecture ABI supplements. CHP explicitly states that it is not independently sufficient for binary-compatible entry.

## 3. Adapter feasibility by source environment

| Source | Adapter-only path normally possible? | When source-loader/platform changes become necessary |
|---|---|---|
| UEFI | Yes. A kernel EFI stub or EFI application can be the producer before ExitBootServices. | If another stage has already exited Boot Services without preserving mandatory map/allocation data, or the final transfer cannot be controlled by the adapter. |
| GRUB 2 / Multiboot2 | Yes, where the selected Multiboot2 entry mode supplies enough information and the kernel image includes a compatible early shim. | If required reservations or entry guarantees are absent from all accessible source/platform interfaces, or the selected GRUB path cannot enter the shim safely. |
| Limine | Yes, through an early kernel shim using the selected Limine protocol revision and requested responses. | If a mandatory fact is not exposed by that revision or accessible platform interface, or the required transition cannot be established. |
| U-Boot | Usually, through a kernel shim or second-stage loader consuming board data/DT. | Board-specific U-Boot or firmware changes are needed when mandatory reservations, authority, or entry controls are unavailable downstream. |
| coreboot | Yes, through a payload adapter using coreboot tables and payload-owned allocations. | If the payload interface omits mandatory platform facts and no other source can provide them. |
| PVH / hypervisor | Yes, through a guest-scoped entry adapter. | Hypervisor changes are needed only if the guest contract omits mandatory guest-visible information or cannot establish the selected virtual entry state. |
| kexec | Yes, if the outgoing kernel can construct a new target handoff and establish the target entry state. | The source kernel's kexec path must be extended if it cannot reserve/describe inherited resources or transfer the required state. |
| Embedded / ROM | Yes, with a small static producer. | Platform startup code must change if it cannot supply the required map, ownership, or entry conditions. |

This table describes architectural feasibility, not tested support for every version or board. A compatibility claim must name the exact source protocol revision, architecture, platform profile, and adapter implementation.

## 4. Source-protocol facts relevant to adapters

The following published contracts demonstrate why adapter placement and source revisions matter:

- UEFI exposes the memory map through Boot Services. The loader must use the current memory-map key for a successful ExitBootServices transition; after success, Boot Services are no longer available. See the [UEFI 2.10 Boot Services specification](https://uefi.org/specs/UEFI/2.10/07_Services_Boot_Services.html).
- Multiboot2 passes a bounded information structure and typed tags, including optional memory-map and module information. Its machine-state contract differs between source modes, including the EFI amd64 path. See the [GNU GRUB Multiboot2 specification](https://www.gnu.org/software/grub/manual/multiboot2/).
- Limine defines revisioned request/response structures, architecture calling conventions, address-mapping rules, and bootloader-reclaimable memory. The mapping and pointer rules vary by base revision. See the [Limine protocol specification](https://github.com/limine-bootloader/limine-protocol/blob/trunk/PROTOCOL.md).

These references are examples of source contracts, not normative dependencies of UBS. UBS must define its own common semantics and adapter requirements.

## 5. Repository implementation evidence

At the reviewed repository revision, `boot/ubs/README.md` contains scope and design-boundary documentation, but the repository tree does not contain a UEFI loader, GRUB module, Limine implementation, Multiboot2 entry shim, or a concrete UBS producer/consumer implementation. The Auren Rust kernel is currently a minimal scaffold.

Therefore:
- no upstream loader has been modified as part of this review;
- no adapter-only path has yet been compiled or boot-tested in VeldanOS;
- the feasibility assessment is based on the published source-protocol contracts and the UBS semantic design;
- implementation compatibility remains unverified until a real shim and consumer are built and tested.

This limitation must be stated rather than presenting documentation review as implementation proof.

## 6. Specification quality requirements for ABI normative publication

Each normative UBS document must contain, where applicable:

1. **Status and scope:** exact document authority, covered versions, architectures, and profiles.
2. **Terminology:** definitions for every term that affects interpretation.
3. **Normative language:** explicit keyword rules and consistent uppercase usage.
4. **Data definitions:** field meaning, requiredness, multiplicity, units, ranges, defaults, and unknown-state semantics.
5. **Reference rules:** target type, address space, extent, alignment, lifetime, and resolution behavior.
6. **State transitions:** who may change a resource/state, when, and under what preconditions.
7. **Validation:** deterministic checks and ordering.
8. **Failure behavior:** reject, ignore, or degrade conditions, with no ambiguous recovery by guessing.
9. **Compatibility:** version negotiation, extension handling, and downgrade rules.
10. **Conformance:** independently testable producer and consumer requirements.
11. **Examples:** clearly marked non-normative examples that do not override normative clauses.
12. **Traceability:** each requirement maps to a model, ABI field, architecture profile, and conformance test.

A semantic model may be normative before the binary ABI exists, but it must not claim binary interoperability. A binary standard is implementation-ready only when every required field and entry condition is fully specified.

## 7. Required next engineering stages

The cross-document semantic closure pass is complete and recorded in [CHP Semantic Closure Review](semantic-closure-review.md). Since this review snapshot, ABI design draft 0.4 has proposed the common root and record framing, all seven CHP core wire layouts, finite parser limits, cross-record invariants, and the initial architecture entry-state blocks. The remaining engineering stages are:

1. Complete mechanical and semantic cross-review of ABI draft 0.4; fix all offset, size, registry, and cross-reference inconsistencies.
2. Freeze common and extension registries, schema revisions, profile IDs, and architecture entry-profile contracts.
3. Complete architecture-manual review of register, translation, cache/coherency, exception-vector, and stack requirements.
4. Define canonical parser errors and publish golden valid/invalid binary fixtures.
5. Implement a reference Rust no_std parser/validator and producer builder with compile-time layout assertions.
6. Build source-protocol fixtures and positive/negative conformance tests, including malformed and adversarial inputs.
7. Verify independent producer/consumer interoperability under emulation and on hardware before claiming implementation readiness.

## 8. Conclusion

The design is feasible without requiring upstream changes to UEFI firmware, GRUB, Limine, or U-Boot in every case. The default integration strategy should be an adapter at the earliest point controlled by the OS project: preferably a kernel-linked entry shim or a second-stage loader. Upstream changes are conditional, not universal.

The UBS corpus has a closed normative semantic CHP baseline and a detailed but unfrozen candidate binary ABI. The next quality gate is mechanical/semantic ABI review, registry and architecture-profile freeze, canonical fixtures, and independent interoperability tests. The repository still contains no compiled UBS producer/consumer path, so practical compatibility remains unverified.
