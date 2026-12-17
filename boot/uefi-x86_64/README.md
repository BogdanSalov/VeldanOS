# VeldanOS UEFI x86_64 loader

This crate is the native UEFI application and initial UBS producer for x86_64.

## Current milestone

- Rust `no_std` UEFI application entry point.
- Bounded kernel-file loading from the filesystem hosting BOOTX64.EFI (64 MiB maximum, regular files only, short-read detection).
- Bounds-checked ELF64 little-endian / x86_64 program-header parser.
- Strict relocation-free ELF load planner: bounded PT_LOAD count/span, identity-linked segments, page alignment, no overlapping pages, and W^X enforcement.
- UEFI physical-page allocation at each linked PT_LOAD address, file-byte copying, and zero-fill of each segment's memory tail; allocations are rollback-safe on errors.
- `DescriptorTableExtents::for_allocation` now exports checked, non-overlapping GDT/TSS/IDT byte ranges from the actual Rust layout; the UEFI producer uses its checked TSS address rather than repeating an unchecked `offset_of!` addition.
- The prepared descriptor allocation now places the IDT at an explicitly 16-byte-aligned field boundary (the TSS's 104-byte size otherwise left the following IDT at offset 136, which is misaligned). A layout test guards GDT/TSS/IDT offsets and the one-page size bound.
- The x86 descriptor-table builder now has a byte-for-byte normalized-profile validator for GDT, TSS, and all 32 IDT gates; the UEFI producer invokes it before retaining the descriptor allocation. This validates the prepared image only: LGDT/LTR/LIDT and live descriptor-state installation remain intentionally unimplemented.
- EPD/RDR closure now checks the descriptor dependency graph: GDT → TSS, TSS → entry stack plus four distinct non-overlapping canonical IST stacks, and IDT → critical executable handler resources. These graph edges are required to be critical. The validator chooses the most-specific covering RDR so a parent allocation can coexist with typed subrange records.
- The full EPD/RDR closure now also requires a unique critical read-only RDR range covering the complete immutable handoff root, plus critical readable RDR coverage for the x86 GDT and IDT extents. Stack, descriptor-table, and root-storage ownership/lifetime constraints are checked explicitly.
- KAD now has a bounded untrusted-wire validator for canonical segment/source-copy arrays, reserved bytes, entry-segment membership, and checked extents; EPD cross-validation invokes it before accepting KAD entry metadata.
- x86_64 EPD validation accepts both registered four-level bare-metal and guest profile layouts, including LA57/57-bit canonical-address rules for the five-level mode; the current UEFI producer still deliberately builds four-level tables only.
- The full CHP gate now correlates EPD with KAD and resolves stack, translation-table, and KAD segment backing IDs against critical RDR MEMORY resources, including extent and access checks. Placeholder EPD/KAD records are intentionally rejected by the full gate; this does not yet assemble a producer-side complete CHP stream.
- Critical UBS 1.0 Entry Profile Descriptor (EPD) encoder for the common 136-byte contract, mandatory architecture block, and bounded sorted translation-resource ID array. It checks local stack, address-space, and translation invariants; cross-record resource authority and first-instruction machine-state correlation remain pending.\n- Critical UBS 1.0 Kernel Artifact Descriptor (KAD) encoder with bounded segment/source-copy arrays, checked extents, canonical ordering, representation invariants, entry-point-to-executable-segment correlation, and non-overlapping runtime/logical ranges. Cross-record RDR authority and actual-entry correlation remain separate validation obligations.
- Critical UBS 1.0 Boot Context (BCR) and Boot Processor Identity (BPIR) encoders with strict enum, provenance, namespace, width, scope, and selected-coverage validation; both emit exact mandatory record framing and zero reserved fields. These are producer primitives, not yet wired into the live handoff path.
- Common UBS record framing encoder: exact 24-byte little-endian headers, reserved-zero enforcement, bounded record-stream assembly, unique instance IDs, checked payload sizes, zero inter-record alignment, and no trailing padding after the final record. A 72-byte ABI 1.0 root-header encoder now checks and emits the root framing and profile/architecture identity tuple. These are framing primitives only; they do not yet claim that complete mandatory CHP record payloads or a conformant root are emitted.
- Exact 128-byte x86_64 EPD architecture-state wire type with compile-time size, alignment, and field-offset assertions; a strict encoder now derives CR0/CR3/CR4/EFER/RFLAGS, descriptor-table registers, selectors, PAT, and NX/SMEP/SMAP/PCID state from a machine snapshot while requiring explicit platform metadata for MTRR and NMI routing. The initial validator enforces the four-level CPL0 baseline (including CR0.WP, CR4.PAE/MCE, EFER.LME/LMA/NXE, and RFLAGS=0x2).
- Standalone four-level x86_64 page-table builder: 4 KiB leaves, explicit writable/executable permissions, NX enforcement, canonical-address and physical-range checks, overlap rejection, and caller-provided page-table arena.
- Versioned x86_64 entry ABI baseline documented in `docs/specifications/ubs/x86_64-entry-abi.md`.
- Allocation-free GDT/TSS/IDT data builder with 16-byte-aligned TSS and IDT storage.
- Bounded in-memory PE32+ parser for the executing UEFI image, deriving page-granular RX/RO/RW identity mappings from section characteristics; malformed, unaligned, overlapping, and W^X sections are rejected.
- Bounded transition mapping inventory sized for the maximum supported PE section and ELF PT_LOAD counts, plus transition stacks and descriptor tables (256 entries).
- Fixed-point page-table arena sizing that includes the arena's own identity mapping; the UEFI entry path allocates, reserves, and populates a four-level hierarchy without activating CR3. The builder now reports the exact CR3 root, used table-page count, and arena capacity separately; the complete allocation remains reserved while the exact used extent is available for later resource description. Kernel PT_LOAD allocations and generic page allocations now expose explicit non-freeing retained ownership handles for the post-ExitBootServices phase; the current entry path does not invoke that transfer yet.
- Observational x86_64 machine-state snapshot for CR0/2/3/4, EFER, RFLAGS, GDTR/IDTR, segment/TR/LDTR selectors, PAT, FS/GS bases, and debug registers; decoded helpers expose paging, WP, LMA, NXE, and LA57 state. Capture is explicitly a snapshot of the current loader context, not proof of the eventual kernel-entry state.
- Read-only CPU paging checks: long-mode paging must already be active, CR4.LA57 must be clear for the four-level builder, NX must be supported and EFER.NXE already enabled, and every mapped physical extent must fit the CPUID-reported physical-address width. Active AMD SME and Intel TME are rejected until a platform address/memory-type binding exists. The loader does not modify EFER, CR4, or CR3.
- UEFI Loaded Image protocol integration that inventories and reserves the loader image sections in the transition plan.
- Active firmware RSP discovery against the captured UEFI memory map; the complete containing BootServicesData descriptor is retained and mapped RW because UEFI does not publish exact stack bounds.
- Thirty-two COFF-compatible terminal assembly exception stubs, with vector-ordered handler-address export.

The firmware entry point locates and reads `\\EFI\\VeldanOS\\AUREN.ELF` from the same filesystem as BOOTX64.EFI, validates its ELF64 headers and program headers, then builds a strict load plan. The first policy accepts only ET_EXEC with identity-linked PT_LOAD segments; ET_DYN, PT_INTERP, PT_DYNAMIC, writable-executable segments, unaligned segments, and overlapping page ranges are rejected.

The entry point now attempts physical placement: it requests each PT_LOAD page range at its linked physical address using UEFI AllocatePages, copies file bytes, and zero-fills the remainder. If placement succeeds it still returns EFI_UNSUPPORTED, and the temporary allocations are freed on return. This is deliberate until page-table mappings, CHP handoff construction, ExitBootServices, and the final x86_64 transition are complete. The loader must not report success until all of those steps are complete.

## Build and test image

The repository-level automation is described in [Build and run](../../docs/development/build-and-run.md). The standalone paging primitive and its safety boundaries are documented in [x86_64 page tables](../../docs/development/x86_64-page-tables.md). In short:

```sh
make build
AUREN_ELF=path/to/AUREN.ELF make image
make run
```

Cargo's incremental compilation is used automatically. The image target requires an actual linked Auren ELF; the current kernel crate is still a library scaffold and cannot yet provide it.

## Implementation sequence

1. Complete independent review and conformance evidence for the versioned x86_64 entry ABI supplement.
2. ~~Add UEFI filesystem discovery and bounded kernel-file loading.~~
3. ~~Add bounded ELF load planning and W^X validation.~~
4. ~~Add physical segment placement and zero-fill for identity-linked ET_EXEC images.~~
5. ~~Add a standalone four-level page-table construction primitive.~~
6. ~~Add normalized GDT/TSS/IDT data construction and terminal assembly exception stubs.~~
7. ~~Discover and inventory the executing UEFI PE image, and add its section mappings and reservations to the transition plan.~~
8. ~~Add observational capture of the current x86_64 machine state.~~
9. Complete inventory of the active firmware stack, firmware/system-table dependencies, page-table arena, and final handoff buffers; integrate page-table mappings only after the full transition-resource plan is closed.
10. Add a formally specified relocation policy.
11. Discover UEFI memory state and preserve loader allocations; GOP/framebuffer remains optional under the base profile.
12. Build and validate all seven mandatory CHP record types and root framing.
13. Obtain the final UEFI memory map and call ExitBootServices.
14. Establish exact x86_64 entry state and transfer control to Auren.
15. Add QEMU/OVMF integration and malformed-input tests.


### UBS Resource Description Record encoder

`ubs::rdr` now emits the candidate ABI 1.0 RDR fixed payload (112 bytes) behind the common 24-byte record header. It validates bounded TLV and relationship-array framing, reserved bits, locator arithmetic, basic ownership/access/lifetime combinations, and exact little-endian field offsets. It rejects reserved common attribute IDs, unsupported critical extension attributes, non-global relationship scopes without a contract, and direct self-relationships. The MRID encoder rejects reserved gaps in completeness/provenance enums rather than treating them as extension values. The caller supplies already encoded attribute and relationship bytes; registry-specific semantics, cross-record resource-ID resolution, alias/overlap graph validation, mandatory resource inventory construction, and effective x86 cache-policy derivation remain separate required work. This encoder alone does not establish CHP conformance or enable kernel handoff.


### UBS Memory/Resource Inventory Descriptor encoder

The `ubs::mrid` module emits the critical candidate ABI 1.0 MRID record: the 40-byte fixed payload and canonical 40-byte coverage entries. It validates classification registry identity, unreported-range policy, coverage count, supported common enum ranges, checked bounded-range endpoints, canonical ordering, duplicate/full-space constraints, and overlap rejection. Reserved bytes and flags are emitted as zero.

The encoder requires callers to supply explicit coverage claims; the UEFI producer now derives one bounded `SYSTEM_PHYSICAL` scope per firmware descriptor, marks each scope `PARTIAL` with `FIRMWARE_REPORTED` provenance, and runs allocation-free canonical ordering/overlap validation before continuing preflight. This does not infer a machine-wide physical address space or claim completeness beyond the reported descriptors. Cross-record validation (exactly one MRID, RDR containment in exactly one matching coverage scope, registry resolution, and global resource overlap/relationship checks) remains required before the records can form a conforming handoff.

### Firmware memory inventory normalization

The RDR encoder's ownership/access/lifetime validation was tightened against ABI design rules: `ALLOCATE` is accepted only for transferred MEMORY classified as USABLE_RAM; `RECLAIM` requires kernel ownership and a conditional lifetime; KERNEL_LIFETIME reclamation requires EXPLICIT_KERNEL_RELEASE; REQUIRES_EXPLICIT_MAPPING requires MAP; and CONTENTS_ZEROED requires CONTENTS_VALID on MEMORY. These checks are conservative common-schema validation and do not yet constitute a complete cross-record RDR validator. The validator also enforces non-zero, strictly ascending `RELEASE_AFTER_ARTIFACT_ID` values; the exact `RELEASE_AFTER_SUBSYSTEM` tuple and its lifetime pairing; `RELEASE_AUTHORITY` relationship cardinality for external explicit release; and the 48-byte `FUTURE_OWNER` tuple's reserved fields, ownership/authority combinations, access rights, transition event, and contract-field rules. Artifact release IDs are checked in streaming order without a large temporary stack array. Cross-record artifact-set equality, target-ID resolution, transition-contract registry resolution, and graph-wide invariants remain outside this per-record encoder. Transition-contract registry resolution remains outside this validator. `validate_artifact_release_sets` now also accepts a caller-built, canonical `(resource_id, artifact_id)` index and verifies exact equality with every RDR's `RELEASE_AFTER_ARTIFACT_ID` set, rejecting missing, extra, duplicate, unsorted, and dangling references. The check streams the TLVs and reference index without heap or large stack allocation; the caller remains responsible for deriving the complete direct-reference index from validated KAD/RAD records. A bounded `validate_resource_set` pass now resolves every relationship target against a unique RDR resource ID, rejects duplicate resource IDs, requires symmetric `ALIAS_OF` pairs with compatible ownership/access semantics, and detects cycles in `CONTAINS`, `PARTITION_OF`, `DEPENDS_ON`, and `BACKING_RESOURCE`. It uses caller-provided scratch slices and performs no allocation; the caller must provide three scratch arrays sized to the resource count. The same pass validates ADDRESS_RANGE intersections only within identical address-space/unit pairs: strict containment needs a correctly directed CONTAINS/PARTITION_OF edge, while equal intervals need symmetric compatible ALIAS_OF edges. Unexplained equal, partial, or overlapping ranges are rejected. Alias compatibility also requires matching effective CACHE_POLICY values when present. For address-range aliases, the current validator additionally requires identical address-space/unit/base/length; cross-address-space aliasing is rejected until a platform contract can prove the mapping.

The `memory_inventory` layer maps preserved UEFI descriptor kinds to the candidate UBS 1.0 classification registry while retaining the original descriptor attributes as opaque bits. It splits descriptors at every live transition-reservation boundary: each reserved fragment is classified as `BOOT_ALLOCATION`, while the non-reserved fragments retain the original descriptor classification. This avoids withholding unrelated conventional pages and preserves exact physical extents. Reservation order is irrelevant; all fragments are emitted in physical-address order, with checked arithmetic and a compile-time bounded capacity of `MAX_MEMORY_REGIONS + 2 * MAX_TRANSITION_RESERVATIONS`.

Only unreserved conventional-memory fragments are marked as allocator candidates. Unreserved Boot Services memory remains firmware-owned in this pre-`ExitBootServices` inventory; only explicitly tracked live fragments are boot allocations. Runtime-services memory, ACPI ranges, MMIO, persistent memory, unusable memory, and special-purpose descriptors are never allocator candidates in this layer.

This is an intermediate normalization model, not an RDR producer: it does not grant kernel access, ownership transfer, reclamation, or effective cache policy. Raw UEFI memory attributes are not translated into CACHE_POLICY without a complete PAT/MTRR/platform memory-type calculation. The active x86 PAT is now read only after CPUID confirms PAT support; all eight entries are checked for legal encodings and PAT[0] must be WB before the four-level transition mapping is prepared. This is a necessary precondition, not a substitute for evaluating MTRRs or calculating each resource's effective cache type. The paging layer now decodes IA32_MTRRCAP, validates bounded variable MTRR base/mask pairs (including physical-width, reserved-bit, contiguous-mask, size, and alignment rules), and decodes the eleven fixed-range MTRR registers with their distinct 64 KiB/16 KiB/4 KiB slot geometry. A CPUID-gated read-only snapshot captures active ranges using a fixed 32-entry variable-range bound and rejects malformed or unsupported configurations; the UEFI preflight now fails closed when an exposed MTRR configuration cannot be validated. The snapshot resolver now applies fixed-range precedence below 1 MiB, the UC-dominates rule, and the defined WB+WT overlap result; undefined variable-range combinations fail closed. When MTRRs are disabled, it correctly resolves the MTRR contribution as UC for all physical addresses. A separate PAT/MTRR resolver accepts only Intel and AMD64 vendor identities and applies outcomes that agree between their effective page-memory-type tables; unknown vendors and vendor-specific outcomes (including AMD's CD result) fail closed rather than being misreported as UC. The baseline PAT[0]=WB path is common to both vendors. A bounded extent checker samples all variable/fixed MTRR boundaries and rejects a resource whose effective type changes within its extent, without scanning every page. An allocation-free segment iterator can also split an extent into maximal contiguous runs of uniform effective type, coalescing adjacent runs when raw MTRR boundaries do not change the result. The RDR layer also exposes a composed extent-to-TLV helper: it verifies uniform effective type across the whole physical extent and emits the 16-byte critical CACHE_POLICY TLV mapped into the candidate common registry. These primitives are still not wired into an RDR producer or reconciled with UEFI memory attributes and resource aliases; therefore they do not yet establish a final per-resource RDR CACHE_POLICY. A later post-`ExitBootServices` phase must explicitly account for firmware memory reclamation and all still-live loader dependencies before emitting RDR/MRID claims.

The RDR module also exposes x86_64-specific validation for the effective CACHE_POLICY TLV: RAM and memory-mapped DEVICE_MEMORY extents require exactly one critical attribute with a candidate common memory-type value. The caller must provide the effective type after PAT/MTRR/platform resolution; raw PAT state is not accepted as a substitute.


### UEFI memory descriptor fidelity

The bounded memory-map snapshot preserves the raw `EFI_MEMORY_DESCRIPTOR.att`
bitset in each region as an opaque `u64`. The snapshot layer does not reinterpret
unknown bits or infer UBS cache-policy values from them. A future platform
binding must explicitly map supported UEFI attributes into the frozen UBS
classification/cache-policy registries and reject unsupported combinations
where they affect a mandatory guarantee.

The firmware inventory now exposes an allocation-free cache-policy segment
stream. It carries each inventory fragment's classification, allocator status,
and loader-reservation state while splitting it only where the effective
PAT/MTRR type changes. The stream is a producer input primitive; it does not
yet reconcile raw UEFI memory attributes, aliases, or platform-specific
overrides, and it does not itself emit RDR records.

A first conservative RDR producer now emits concatenated critical RDR records
for unreserved conventional RAM only. It assigns the kernel allocator rights
only to those conventional ranges, validates each emitted range against exactly
one MRID coverage scope, and includes the effective CACHE_POLICY TLV. All
firmware-owned, special-purpose, device, and loader-reserved fragments are
intentionally omitted from this producer until their ownership, access, and
lifetime contracts are derived from stronger resource-specific evidence. This
is a bounded producer primitive, not yet the complete RDR set or the CHP
handoff record stream.

The common record layer now also provides a bounded borrowed parser for ABI 1.0 record streams. It validates header sizes, reserved fields, flags, unique instance IDs, checked record extents, zero inter-record padding, exact record count, and the absence of trailing final padding. A separate CHP cardinality pass requires exactly one critical BCR/EPD/BPI/MRID/KAD, at least one critical RDR, permits zero or more required-artifact records, with criticality determined by requiredness, rejects unknown critical records, and requires exact core schema revision 1.0. These are framing/cardinality checks only: type-specific payload parsing, root/profile identity matching, and complete cross-record semantics remain separate obligations.

The root layer now exposes `validate_chp_handoff`, which checks the 72-byte root signature/version/flags and exact extent arithmetic before parsing records, requires the candidate baseline CHP/profile and supported architecture-binding identity, validates the complete record stream and mandatory core cardinalities, and correlates the EPD architecture/entry-profile identity with the root. It also enforces the ABI's complete 264-byte fixed EPD payload before reading its identity fields. It uses caller-provided record-view storage and does not allocate. This is a structural CHP gate, not yet a complete payload-semantic validator: BCR/BPI/EPD state fields, MRID/RDR payload graph, KAD/RAD artifact references, machine-state truth, and RDR/MRID cross-record coverage still need dedicated validation.

The root validator now invokes bounded BCR/BPIR semantic checks: BCR architecture, execution/boot-path enums, source-protocol and producer identity-state tuples, observation scope, exact MRID record-instance reference, and selected coverage-index bounds/order; BPIR architecture-to-namespace mapping, namespace revision, identifier width, processor scope, environment/scope compatibility, and reserved/optional-reference fields. The MRID coverage-array extent is checked before BCR indices are trusted. Baseline CHP currently has no registered processor-inventory record family, so BPIR's optional processor-record reference must be zero. These checks do not yet validate MRID coverage-entry semantics/provenance or full EPD machine-state contents.

MRID now has a bounded wire decoder that checks its exact fixed/coverage-array extents, critical schema identity, registry/policy tuple, reserved bytes, every coverage entry, canonical ordering, and same-address-space overlap rules before returning decoded entries into caller-provided storage. `validate_chp_handoff` accepts that scratch storage and invokes MRID decoding as part of the root-level gate. The caller must provide capacity for the declared coverage count (up to 4,096); no coverage array is allocated internally.

RDR now also exposes a borrowed wire decoder and a bounded whole-set validator. The decoder validates fixed/variable region geometry and delegates payload semantics to the existing RDR contract checks. `validate_rdr_record_set` decodes all RDRs into caller-owned storage, validates each ADDRESS_RANGE against the decoded MRID coverage, applies the x86 effective-cache-policy requirement, then runs graph/alias/cycle/overlap validation over the complete resource set. It requires at least one critical RDR but permits additional optional non-critical RDRs. It uses caller-provided resource and DFS scratch arrays; artifact-reference equality remains a separate cross-record phase until KAD/RAD decoding is implemented.

`validate_chp_handoff_full` composes the structural/root/BCR/BPIR/EPD/MRID gate with `validate_rdr_record_set`, providing one caller-facing baseline validation entry point. It requires caller-provided bounded storage for record views, up to 4,096 MRID coverage entries, decoded RDR descriptors, and the three RDR graph scratch arrays. Artifact identity/resource-reference closure and deeper EPD machine-state verification remain outstanding; this API must not yet be treated as proof that a handoff is fully CHP-conforming.
