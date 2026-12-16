# UBS Core Handoff Profile (CHP)

**Status:** Normative semantic conformance profile; binary ABI not yet frozen  
**Profile identifier:** `ubs.core` (symbolic identity; candidate wire mapping `chp_id = 1` is defined in the ABI draft)  
**CHP revision:** 1.0 (candidate semantic revision)  
**Applies to:** x86_64, AArch64, and RISC-V64 architecture bindings  
**Purpose:** Minimum interoperable loader-to-kernel handoff

## 1. Purpose and status

The Core Handoff Profile (CHP) defines the minimum information and guarantees required for a boot environment to transfer control to a UBS-aware kernel. It narrows the general UBS data models into a baseline that can be implemented by simple firmware loaders, adapters for existing boot protocols, hypervisors, kernel-to-kernel loaders, and embedded startup code.

CHP is a semantic conformance profile, not a binary ABI. It does not assign byte offsets, field widths, record tags, register numbers, magic values, or serialization layouts. Those decisions belong to the separate ABI specification and architecture ABI supplements. The ABI design draft proposes chp_id = 1 for `ubs.core` and profile_id = 1 for CHP_BASELINE revision 1.0; these are candidate wire mappings, not frozen constants. This document defines semantic conformance independently of those candidate encodings.

The terms **MUST**, **MUST NOT**, **REQUIRED**, **SHOULD**, **SHOULD NOT**, and **MAY** express normative requirements within this proposal.

A **source loader** loads the kernel and transfers control under a native boot protocol. A **CHP producer** constructs the CHP handoff and establishes the selected CHP entry contract. A **CHP consumer** validates and consumes that handoff. A **compatibility adapter** translates a source protocol into CHP. These are contractual roles, not necessarily separate executables: an adapter may be linked into the kernel image and execute as its first-stage entry shim. In that arrangement, the shim is the CHP producer and the later kernel initialization code is the CHP consumer.

## 2. Scope and design principles

CHP establishes only what every conforming consumer needs to safely identify the handoff, interpret the initial execution environment, locate and protect boot-time resources, and begin kernel initialization. The baseline profile defines one control-transfer event and one boot processor entering the consumer. Simultaneous multi-processor entry is outside CHP; any such model requires a separately identified extension profile.

The profile follows these principles:

1. **Minimum truthful contract.** A producer MUST report facts and guarantees it can substantiate. It MUST NOT fabricate unavailable topology, firmware, security, or device information.
2. **No implicit defaults for safety-critical facts.** Unknown address spaces, ownership, lifetime, execution state, or entry guarantees MUST NOT be silently interpreted as safe values.
3. **One-way handoff.** A consumer MUST be able to proceed without calling back into the producer or relying on boot services after entry.
4. **Explicit resource accounting.** Every memory range relevant to the initial kernel takeover MUST have unambiguous address-space semantics and a safe disposition.
5. **Architecture-specific entry, common data semantics.** Common records retain the same meaning on all architectures; entry-state requirements are supplied by the selected architecture binding.
6. **Optional capability growth.** Device enumeration, security evidence, firmware-native descriptions, SMP startup, and other facilities are optional unless a separately selected profile makes them mandatory.
7. **Bounded parsing.** A consumer MUST be able to reject malformed or resource-exhausting input before trusting references or using supplied addresses.

## 3. Conformance and profile selection

A handoff conforms to CHP only when all mandatory semantic requirements in this document are met and the selected architecture binding's entry contract is satisfied.

The handoff MUST identify:
- the UBS contract family and revision;
- the selected profile identity and profile revision;
- the architecture and applicable architecture entry profile;
- the extent and location semantics of the handoff root and its records.

The exact representation of these identifiers is deferred to the ABI. A consumer MUST NOT infer CHP solely from a familiar bootloader name, a magic value belonging to another protocol, or the processor architecture.

A producer MAY advertise additional profiles or capabilities. These MUST be independently identifiable. A consumer MUST determine the requirements of each selected profile before relying on its data. Optional capability presence MUST NOT silently change CHP baseline semantics.

If a producer cannot meet CHP, it MUST NOT label the handoff as conforming CHP. A kernel may separately implement legacy protocol entry paths, but such paths are outside CHP conformance.

## 4. Mandatory semantic content

A conforming CHP handoff MUST convey the following information. The logical object names below are descriptive; numeric record identifiers and wire encodings are deferred to the ABI. The semantic objects, cardinalities, and invariants are normative for CHP.


### 4.0. Mandatory logical record set and cardinality

The following semantic objects are mandatory in every CHP handoff. These names describe logical objects; they do not assign numeric record identifiers or wire layouts.

| Logical object | Cardinality | Required semantics |
|---|---:|---|
| Handoff root | Exactly one | Contract identity/revision, CHP identity/revision, bounded handoff extent, architecture binding, entry profile, and record inventory/framing reference. |
| Boot context | Exactly one | Execution environment and source/boot context, with explicit unknown or not-applicable states where permitted. |
| Architecture entry profile descriptor | Exactly one | Identifies the exact architecture profile whose preconditions are satisfied at the CHP consumer entry. |
| Boot processor identity | Exactly one | Identifies the processor executing the CHP consumer entry in the selected architecture namespace. |
| Memory/resource inventory descriptor | Exactly one | Declares the scope and completeness of the supplied inventory. |
| Resource descriptions | One or more | Describes every resource extent required to preserve the kernel image, entry stack, handoff storage, active translation structures, and required artifacts; includes every range offered as generally allocatable. |
| Kernel artifact descriptor | Exactly one | Identifies the loaded kernel image and correlates its runtime occupied extents with the resource descriptions. |
| Required artifact descriptors | Zero or more | One for each additional artifact that the producer declares necessary for the selected boot contract or kernel's initial operation. |

A CHP handoff MUST NOT claim that the memory inventory is complete merely because it contains one or more memory ranges. Its inventory descriptor MUST state the declared scope and completeness. A partial inventory is conforming only if every range the producer offers as generally allocatable is fully classified and the consumer treats all unreported ranges as unavailable unless another trusted contract establishes them.

A separate full processor inventory, device inventory, firmware-data inventory, and security-evidence inventory are not mandatory. The boot processor identity is mandatory even when no other processor records are supplied.

### 4.1. Handoff root and contract identity

The root MUST provide enough information to:
- identify UBS and its major/minor or equivalent compatibility revision;
- identify CHP and its revision;
- establish the total bounded extent of the handoff representation;
- identify the architecture binding and entry profile;
- locate or enumerate the records that form the handoff;
- distinguish mandatory core information from optional extensions;
- establish the address space and access interpretation used for references to handoff storage.

The root and all mandatory data MUST be readable at entry for the lifetime declared by the producer. The producer MUST NOT reuse or overwrite their backing storage while the consumer may still need it. Where ownership is transferred to the kernel, the consumer determines when its own parsing/consumption is complete and may reclaim the storage only under the declared resource contract; no acknowledgement callback to the producer is implied. The root MUST NOT require pointer chasing through an undocumented or producer-private structure.

A consumer MUST validate the root and its declared extent before following any record reference. Root-level framing, byte order, alignment, and pointer encoding are ABI decisions, not defined here.

### 4.2. Boot context and system identity

The handoff MUST identify the boot context sufficiently to distinguish at least:
- the architecture and execution environment presented to the kernel;
- whether the kernel is running directly on hardware or in a guest/virtual machine context, when known;
- the producer's declared boot model or source protocol, when known;
- whether control is entering through a direct, firmware-mediated, chainloaded, hypervisor-mediated, kernel-to-kernel, or fixed-layout path, when known.

Unknown values MUST be represented explicitly. The producer identity and source protocol are provenance, not proof of trust or authority.

The handoff MUST NOT require a globally unique machine identity, serial number, or other platform identifier. Such identifiers MAY be supplied as optional data subject to privacy and security policy.

### 4.3. Boot processor identity

The handoff MUST identify the processor executing the kernel entry path using an architecture-appropriate hardware identity or an unambiguous reference to the processor inventory.

The identity MUST NOT be assumed to be a dense zero-based index. Hardware identifiers may be sparse, architecture-defined, scoped, or virtualized. If a common processor inventory is present, the boot processor MUST be correlatable with exactly one entry in that inventory. If a full inventory is unavailable, the handoff MUST still identify the executing processor in the architecture binding's terms.

The processor's initial execution state is defined by the architecture binding, not inferred from the inventory record.

### 4.4. Minimum memory and resource inventory

The producer MUST provide a memory/resource description sufficient for the consumer to:
- identify memory that may be considered for general-purpose physical memory management;
- exclude memory that is occupied, reserved, inaccessible, platform-managed, or otherwise unavailable;
- preserve all data and execution resources required to complete early kernel initialization;
- determine which ranges are owned by the producer, transferred to the kernel, shared, or externally managed;
- determine access permissions and the conditions under which resources may be reclaimed.

At minimum, the description MUST account for the following resources when present or used by the producer/consumer at the handoff boundary:
- the loaded kernel image and any separately allocated segments or runtime image regions;
- the active kernel entry stack and any other stack whose lifetime extends beyond entry;
- the handoff root, records, and referenced handoff storage;
- active page tables and translation structures required by the entry contract, where applicable;
- early exception vector tables and handler code that may be entered before the kernel installs its own exception handling;
- every required boot artifact and any memory backing it;
- memory ranges reserved by firmware, a hypervisor, the platform, or another owner when their location and reservation are known;
- memory-mapped device or non-RAM ranges that intersect or constrain the described physical address map, when known and relevant to safe allocation.

The producer MUST describe the full extent of every range it allocates or references for the handoff, kernel image, required artifacts, active stack, and active translation structures. It MUST NOT omit such allocations from the resource accounting. A single resource record MAY describe a contiguous backing extent containing several handoff records; the producer need not create one memory record per metadata record.

The producer is not required to provide a complete map of every physical address in the machine if the source environment cannot establish one. In that case, it MUST declare the inventory's completeness as partial or unknown and MUST NOT classify unreported address ranges as usable RAM. A consumer MUST treat unclassified ranges as unavailable for general allocation until independently established by a trusted platform mechanism.

Each range MUST have a defined address-space kind. At minimum, the model MUST distinguish:
- host physical address;
- guest physical address;
- virtual address;
- device/DMA address;
- I/O-port or other architecture-defined I/O address space;
- offset or reference relative to the handoff representation.

These address spaces MUST NOT be interchangeable. In particular, a guest-physical address is the guest's physical view and MUST NOT be treated as a host physical address. A DMA address MUST NOT be assumed to equal a CPU physical address. An address-space kind that cannot be determined MUST be marked unknown and MUST NOT be used as a physical memory address.

Each resource range used to satisfy a mandatory CHP requirement MUST have a meaningful extent, resource kind, ownership disposition, access rights, and lifetime/reclamation rule. For other reported resources, the producer MUST provide each property that is known and applicable, and explicitly mark a safety-relevant property that cannot be established as unknown or unavailable. A consumer MUST NOT infer ownership, permission, or reclaimability from an omitted or unknown property. A range MUST NOT be offered as generally allocatable memory unless the producer can guarantee the required extent, memory classification, ownership transfer, access rights, and lifetime.

Overlapping descriptions MUST be either explicitly compatible under the common resource model or rejected as contradictory. The producer MUST NOT report the same physical bytes as both generally allocatable RAM and an active, reserved, or producer-retained resource without an explicit and valid sharing/aliasing relationship.

### 4.5. Required kernel artifact description

The handoff MUST identify the loaded kernel artifact sufficiently for the consumer to correlate the executing image with its memory/resource description. At minimum, the semantic description MUST provide:
- artifact role identifying it as the kernel image;
- content or loaded-image extent information sufficient for validation;
- the representation or segment mapping needed to interpret its occupied resources;
- ownership and lifetime of any separately retained source image or staging buffer;
- integrity metadata when the producer actually has such metadata, otherwise an explicit indication that no such evidence is supplied.

The handoff MUST also describe any additional artifact that the selected boot contract declares required for the kernel to complete its initial operation. This includes, for example, a required initial filesystem or mandatory early module.

A kernel artifact's name, path, or descriptive label MUST NOT be treated as proof of authenticity. Integrity, authenticity, and measured-boot evidence are distinct and optional in the baseline profile.

If the kernel image is not represented as a contiguous range, the producer MUST describe the segments or other representation accurately. The consumer MUST NOT infer contiguity from a single base address unless the applicable representation explicitly guarantees it.

### 4.6. Entry contract reference

The handoff MUST identify the architecture entry profile whose guarantees apply. The producer MUST satisfy that profile before transferring control.

The entry profile MUST define, for the target architecture:
- execution privilege or exception level;
- required processor mode and enabled architectural features;
- entry point and stack preconditions;
- address translation state and address interpretation;
- cache and memory coherency requirements;
- interrupt and exception mask/state guarantees;
- required handoff-root passing convention;
- any mandatory register or processor state that the consumer may rely on.

The common CHP profile does not duplicate architecture-specific register semantics. Exact register assignments, control-register encodings, and transition sequences are proposed in [UBS Binary ABI Design](abi-design.md). Until that ABI design is reviewed and frozen, this semantic document and the candidate layouts together are not a finalized binary-interoperability contract.

A producer MUST NOT claim that an interrupt class is fully disabled merely because one mask bit is set. The architecture binding MUST enumerate the exceptions and asynchronous events that remain possible. A consumer MUST establish a safe early exception path before enabling or relying on events not guaranteed to be masked.

## 5. Optional information and non-requirements

The following information is not required by baseline CHP. Its absence MUST NOT invalidate an otherwise conforming core handoff:

- complete device inventory or device graph;
- ACPI tables, Device Tree, SMBIOS, or other firmware-native descriptions;
- Secure Boot state, signatures, measured-boot logs, TPM events, attestation, or trust anchors;
- firmware runtime services or callbacks;
- secondary processor inventory, topology, or startup capability beyond what is needed to identify the boot processor;
- interrupt-controller, timer, DMA/IOMMU, power, reset, console, storage, or network facility descriptions beyond mandatory entry-state constraints;
- NUMA topology, cache topology, detailed processor feature enumeration, or performance counters;
- boot menu data, user selections, command-line arguments, diagnostic logs, symbols, debug data, recovery images, or optional modules;
- platform serial numbers or globally unique machine identifiers.

When supplied, optional information MUST follow the corresponding UBS model and MUST state its provenance, completeness, ownership, address-space semantics, and lifetime where applicable. An optional record MUST NOT contradict mandatory core facts.

A consumer MAY use optional information it understands. It MUST safely ignore unknown optional information, subject to framing and resource-limit validation. An unknown extension marked critical MUST cause rejection unless the consumer implements the required semantics.

## 6. Requiredness, guarantees, and knowledge states

CHP distinguishes three separate questions:
1. Is a datum required by the selected profile?
2. What does the producer know about the datum?
3. What guarantee, if any, does the producer make about it?

A producer MUST NOT use a successful-looking value to hide lack of knowledge. Where meaningful, it MUST distinguish:
- **Known:** the value is established by the producer's source or operation.
- **Unknown:** the producer cannot determine the value.
- **Unavailable:** the value exists or may exist but cannot be supplied or accessed.
- **Not applicable:** the concept does not apply in this boot context.
- **Partial:** only a stated subset or scope is known.

These states are semantic distinctions; the wire encoding is deferred.

A reported observation is not automatically a guarantee. For example, observing a processor as present does not guarantee that it can be started; observing a memory range as RAM does not grant the kernel ownership of it; reporting an image digest does not prove authenticity.

For every mandatory item, the producer MUST either provide the required value/guarantee or fail to claim CHP conformance. It MUST NOT satisfy a mandatory requirement by marking the requirement unknown, unavailable, or not applicable unless this profile explicitly permits that state for the particular item.

Completeness MUST be stated for inventories whose scope may be partial. Absence of a record MUST NOT be interpreted as a complete empty inventory unless the record's semantics explicitly say so.

## 7. Producer obligations

A conforming producer MUST:
1. construct a self-consistent snapshot before transfer;
2. identify the UBS revision, CHP revision, architecture, and entry profile;
3. provide all mandatory core information;
4. satisfy the architecture entry contract at the instant of transfer;
5. accurately account for all memory and resources it allocates, occupies, references, or retains that are relevant to the kernel's initial operation;
6. describe address spaces, ownership, permissions, and lifetime without ambiguity;
7. keep all handoff data and required artifacts readable for their declared lifetimes;
8. stop mutating immutable handoff data before transfer;
9. ensure every mandatory reference resolves within its permitted bounds and address space;
10. avoid claiming guarantees unsupported by the source protocol or platform;
11. declare partial/unknown inventory scope instead of inventing missing entries;
12. ensure the kernel can proceed without producer callbacks after entry.

A producer adapter MUST preserve the semantics of the source protocol. If the source protocol lacks a fact, the adapter MUST use the appropriate unknown/unavailable state or omit an optional fact. It MUST NOT synthesize a stronger guarantee merely to fit the profile.


### 7.1. Producer placement and compatibility-adapter boundary

A CHP producer MUST execute in a context that gives it sufficient authority and time to construct the handoff, establish the selected CHP entry state, and preserve all resources described by the handoff. The producer MAY be:

- a native UBS-aware bootloader;
- a UEFI application or kernel EFI stub;
- a second-stage loader;
- a hypervisor or platform startup component;
- a compatibility shim linked into the kernel image and executed before the CHP consumer;
- fixed platform startup code in an embedded system.

A compatibility shim linked into the kernel is a producer only while it is still executing under the source protocol's entry contract. It MUST translate the source inputs, construct and validate the CHP snapshot, establish the CHP entry state, and then transfer control to a distinct CHP consumer entry point. The consumer MUST NOT treat an already-entered ordinary kernel function as if it could retroactively establish the entry conditions that were required at transfer.

A shim MAY establish guarantees that were not supplied directly by the source loader when it can establish them by its own actions. Examples include allocating and owning a new stack, allocating bounded handoff storage, recording its own image and allocations, identifying the currently executing processor using the architecture-defined mechanism, installing temporary mappings, and switching to the selected CHP entry state. Such actions MUST be completed before the CHP transfer, and every resulting allocation or state dependency MUST be described.

A shim MUST NOT claim guarantees that require unavailable information or authority. In particular, it cannot reconstruct an omitted firmware memory reservation, infer a complete physical memory map from a partial map, recover a security measurement that was never made, or regain firmware services after they have been terminated. If a mandatory CHP guarantee cannot be established, the adapter MUST reject that boot path as non-conforming rather than emit a fabricated handoff.

The source loader MUST be modified only when no adapter or subsequent stage can obtain the mandatory source information, preserve the required resources, or establish the required entry state. A kernel-integrated shim or second-stage loader is sufficient when it can do all three without violating the source protocol. CHP conformance applies to the complete producer-to-consumer path; it does not imply that the source loader itself implements UBS.

## 8. Consumer obligations

A conforming consumer MUST:
1. validate the root and framing before dereferencing records;
2. verify profile and ABI compatibility before interpreting profile-dependent data;
3. validate all mandatory records and required architecture entry conditions;
4. validate integer arithmetic, extents, alignment, references, address-space kinds, and resource overlaps before use;
5. treat unknown or unclassified memory as unavailable for allocation;
6. respect resource ownership, access rights, and lifetime constraints;
7. preserve required handoff data and artifacts until their declared consumption/release conditions are met;
8. ignore unknown optional records safely and reject unsupported critical records;
9. avoid relying on optional facilities that are absent or merely observed rather than guaranteed;
10. establish safe exception, interrupt, memory-protection, and diagnostic paths before relying on facilities not guaranteed by the entry profile.

A consumer MAY reject a handoff that is structurally valid but insufficient for that kernel's own requirements. Such a rejection does not necessarily mean the producer violated CHP; the kernel may require optional capabilities or a stricter profile.

## 9. Validation and failure behavior

Validation MUST proceed in stages. A consumer MUST NOT trust a later-stage pointer or semantic claim before the earlier stage that bounds and authorizes it.

The consumer MUST perform validation in the following dependency order. An implementation MAY combine stages internally, but it MUST preserve the stated trust boundaries and MUST NOT dereference data before the stage that validates its bounds and address space.

1. **Entry containment:** establish that the root pointer/value itself is received according to the architecture ABI and can be safely accessed.
2. **Root validation:** verify root identity, supported revision, total extent, alignment, and framing bounds.
3. **Profile validation:** identify CHP and all selected mandatory profiles; reject unsupported mandatory requirements.
4. **Record framing:** validate record boundaries, lengths, counts, and criticality before parsing record bodies.
5. **Reference validation:** validate every reference against the declared address space, extent, and permitted handoff region before dereferencing.
6. **Core semantic validation:** require all mandatory records and validate their relationships.
7. **Resource validation:** check range arithmetic, address-space kinds, overlaps, ownership, permissions, and lifetime consistency.
8. **Architecture validation:** verify that the actual entry state satisfies the selected architecture binding to the extent observable by the consumer.
9. **Takeover:** only after successful validation may the kernel incorporate resources into its allocator, map devices, reclaim temporary buffers, or rely on optional capabilities.

A failure in root framing, unsupported mandatory revision/profile, missing mandatory data, invalid critical reference, contradictory core resource semantics, or unsatisfied entry contract MUST cause controlled rejection. A consumer MUST NOT continue by guessing.

A failure confined to an optional non-critical record MAY be handled by discarding that record if doing so cannot invalidate a mandatory guarantee or leave a referenced resource ambiguously owned. If safe isolation cannot be established, the consumer MUST reject the handoff.

The consumer SHOULD expose a minimal early diagnostic reason when a safe diagnostic channel exists. Diagnostics MUST NOT be a prerequisite for correct rejection.


The required outcome for the principal validation classes is:

| Condition | Required consumer outcome |
|---|---|
| Invalid or inaccessible root; unsupported mandatory contract/profile revision | Reject the handoff. |
| Missing mandatory logical object or mandatory field | Reject the handoff. |
| Invalid mandatory reference, extent overflow, or address-space mismatch | Reject the handoff. |
| Contradictory mandatory resource ownership, access, or lifetime | Reject the handoff. |
| Unsupported critical record or capability | Reject the handoff. |
| Malformed optional non-critical record that can be safely isolated | Discard that record; continue only if no mandatory invariant depends on it. |
| Unknown optional record with valid framing | Ignore it. |
| Partial inventory with explicitly bounded scope and no unclassified range offered as allocatable | Accept the inventory as partial; do not infer facts outside its scope. |
| Kernel-specific optional capability absent | The producer may still conform to CHP; the kernel may decline to boot if its own requirements are not met. |

## 10. Parser safety and resource limits

The ABI supplement MUST define finite limits or a safe mechanism for bounding:
- total handoff size;
- record count and individual record size;
- extension count and nesting depth, if nesting is supported;
- string and variable-length field sizes;
- reference count and resolution work;
- arithmetic and address-width constraints.

A consumer MUST use checked arithmetic for all offsets, lengths, counts, and address-range calculations. It MUST reject integer overflow, out-of-bounds extents, invalid alignment, cyclic references where cycles are forbidden, and resource graphs that exceed declared limits.

A consumer MUST NOT allocate unbounded memory based solely on producer-supplied counts or lengths. It SHOULD impose implementation limits no greater than the maximums allowed by the ABI. The ABI MUST define how a producer signals that its handoff exceeds a required limit; silent truncation is forbidden.

## 11. Minimal boot and degraded information

CHP is intentionally usable on minimal systems. A conforming handoff may contain only:
- a valid root and profile identity;
- architecture and entry-profile identity;
- boot context;
- boot processor identity;
- a truthful minimum memory/resource inventory;
- kernel artifact description;
- any required artifact descriptions;
- the resource and lifetime facts necessary to preserve and take over those objects.

It may omit device inventory, firmware-native tables, security evidence, secondary processors, and optional platform facilities.

A partial memory inventory does not authorize allocation from omitted ranges. A kernel may still boot if it can obtain additional trustworthy memory information through a separately defined platform mechanism, but that mechanism is outside CHP and must not be assumed by a generic consumer.

CHP does not define a general degraded mode that permits missing mandatory facts. It does permit partial knowledge for explicitly scoped inventories and optional information. The difference is essential: partial optional discovery can reduce functionality; missing mandatory safety information prevents conforming handoff.

## 12. Address-space and virtualization requirements

Address-space identity is mandatory semantic information, not an implementation hint.

For a bare-metal handoff, physical ranges normally refer to the platform physical address space as defined by the architecture/platform binding. For a guest handoff, physical ranges exposed to the guest MUST be identified as guest-physical unless the producer explicitly supplies a different address space. The guest kernel MUST NOT infer host physical placement, host ownership, or host DMA reachability from guest-physical ranges.

Virtual addresses MUST be identified as virtual and accompanied by the applicable address-space context when needed. Device/DMA addresses MUST remain distinct from CPU physical addresses. Handoff-relative offsets MUST be bounded by the handoff extent and MUST NOT be interpreted as machine addresses.

A hypervisor adapter MUST describe only the resources and guarantees visible to the guest. It MUST NOT expose host-only facts as guest guarantees. If a translation relationship is supplied, its scope, direction, and lifetime MUST be explicit.

## 13. Mapping to existing boot environments

CHP is designed as a common target for adapters; it does not assert that existing protocols already satisfy it. In the table, an adapter may be part of the kernel image, a separate second-stage program, or the source loader. The listed source loader does not need modification when a pre-consumer shim can obtain the required data and establish the CHP entry state.

| Source environment | Plausible adapter path | Important limitation |
|---|---|---|
| UEFI | A kernel EFI stub or separate EFI application constructs CHP while Boot Services are available, obtains the final memory map, then performs the successful ExitBootServices transition and CHP entry transfer. | The final memory-map key and descriptor buffer must correspond to the successful ExitBootServices call. No Boot Services call is available to the CHP consumer afterward. A stub can avoid modifying firmware or another loader, but it must own the final transition. |
| GRUB2 / Multiboot2 | A kernel-linked Multiboot2 entry shim or a second-stage loader translates the information tags, establishes a new CHP stack/root, and transfers to the CHP consumer. | Stock GRUB need not be patched if the Multiboot2 inputs and entry state are sufficient for the shim to establish every CHP requirement. Legacy Multiboot2 and EFI amd64 entry states differ; the shim must implement the applicable source-entry bridge. Missing memory reservations or other mandatory facts cannot be fabricated. |
| Limine | A kernel-linked early entry shim translates requested Limine responses into CHP and transfers to the CHP consumer. | A loader change is unnecessary when the required Limine responses and their lifetimes are available. The shim must honor the selected Limine base revision, pointer address-space rules, and reclaimable-memory semantics. |
| Linux x86 boot protocol | Dedicated adapter translates the supported boot parameters and setup state | Linux boot protocol is not itself UBS; only facts actually guaranteed by the selected protocol version may be mapped. |
| AArch64 Image boot | Firmware/boot-stage adapter builds CHP and satisfies the selected AArch64 entry profile | Device Tree and platform boot conventions may be optional inputs, but exact entry state and reserved-memory accounting remain essential. |
| RISC-V boot conventions | SBI/OpenSBI, firmware, or machine-mode adapter builds CHP | SBI availability and hart state are platform/profile-specific; a generic assumption of SBI services is forbidden. |
| U-Boot | A kernel-linked shim or second-stage loader builds CHP from board data exposed at entry; U-Boot may also emit CHP natively. | No U-Boot change is needed if the shim can access sufficient memory/platform data and establish the entry state. Otherwise the board port or U-Boot path must be extended. Board-specific reservations and coherency cannot be inferred from a generic U-Boot version. |
| coreboot | Payload or verified transition stage constructs CHP from coreboot tables and platform state | Coreboot tables may need translation; payload-specific resources and entry conditions remain the producer's responsibility. |
| Xen / PVH / other hypervisors | Hypervisor-specific guest entry adapter | Guest-physical and virtual resource semantics must be preserved; host physical facts are not guest facts. |
| kexec / kernel-to-kernel | Source-kernel handoff adapter constructs a fresh snapshot for the target kernel | Source-kernel state is not automatically a valid target entry state; resources, page tables, and ownership must be re-established explicitly. |
| Embedded / ROM / fixed-layout | Platform startup code or ROM-stage adapter emits the minimum root and resource inventory | Fixed addresses do not remove the requirements for address-space identity, extents, ownership, and entry-state guarantees. |

An adapter may need to reject a source environment or a particular boot instance when it cannot establish mandatory CHP semantics. This is an expected compatibility outcome, not a reason to weaken the profile. Compatibility is therefore a property of a particular source-protocol revision, platform configuration, and adapter implementation—not of a loader's name alone.

## 14. Relationship to other UBS documents

CHP selects and constrains the common semantics described in:
- [CHP Mandatory Semantic Schema](chp-mandatory-semantic-schema.md): exact mandatory logical objects, cardinalities, required semantics, cross-object invariants, and failure outcomes;
- [Handoff Data Model](handoff-data-model.md): root, records, references, criticality, provenance, and validation;
- [Memory and Resource Model](memory-and-resource-model.md): address spaces, extents, ownership, access, lifetime, and reclamation;
- [Processor and Execution Model](processor-and-execution-model.md): boot processor identity and execution-state semantics;
- [Architecture Bindings](architecture-bindings.md): architecture-specific entry guarantees;
- [Artifacts and Boot Modules Model](artifacts-and-boot-modules-model.md): kernel and required artifact identity and representation;
- [Device and Platform Model](device-and-platform-model.md): optional device and facility descriptions;
- [Security and Trust Model](security-and-trust-model.md): optional trust and integrity evidence;
- [Implementation and Compatibility Review](implementation-and-compatibility-review.md): feasibility, adapter strategy, and implementation blockers.

If a general model allows several representations, CHP requires the subset needed for the core handoff. If a general model describes optional capabilities, CHP does not make them mandatory unless explicitly stated here.

## 15. Conformance criteria

A producer conforms to CHP only if all of the following are true:
- it identifies the contract, profile, architecture, and entry profile;
- it provides every mandatory semantic item;
- it satisfies the architecture entry contract;
- it accounts for kernel, handoff, stack, active translation, and required artifact resources;
- it gives unambiguous address-space, ownership, access, and lifetime semantics for those resources;
- it does not promote unknown or partial knowledge into unsupported guarantees;
- all mandatory references and extents are valid and remain available for their declared lifetimes.

A consumer conforms to CHP only if all of the following are true:
- it validates root framing and profile compatibility before dereferencing untrusted data;
- it validates mandatory content, references, ranges, and cross-record consistency;
- it rejects unsupported critical requirements and unsafe contradictions;
- it never allocates unclassified memory or assumes unreported ownership;
- it respects lifetimes and does not depend on producer callbacks;
- it safely ignores unknown optional information.

Interoperability testing MUST include positive tests for minimal and richer conforming handoffs, and negative tests for truncation, arithmetic overflow, invalid references, address-space confusion, overlapping contradictory ranges, missing required artifacts, unknown critical extensions, unsupported profiles, and entry-state mismatches.

## 16. Decisions intentionally deferred to the ABI

The following are not defined by this semantic profile and MUST be resolved before independent implementations can interoperate at the binary level:

- root magic/signature, exact version fields, profile identifiers, and compatibility algorithm;
- byte order, integer widths, alignment, packing, and canonical serialization;
- root and record header layouts, record type identifiers, criticality encoding, and extension namespace;
- pointer/reference representation and the rules for relative versus absolute references;
- exact memory-map and resource-record wire schemas;
- string encoding and variable-length field representation;
- finite normative size/count limits and overflow behavior;
- exact register used to pass the root and architecture-specific entry register state;
- exact architecture entry profile identifiers and machine-state validation rules;
- canonical error codes and optional diagnostic representation;
- conformance test vectors and reference parser behavior.

These decisions MUST be made consistently across the common ABI and architecture supplements. They MUST NOT change the semantic requirements established by CHP without an explicit profile revision.

## 17. Implementation sequence

The recommended implementation sequence is:

1. Review and stabilize this semantic Core Handoff Profile and its [mandatory semantic schema](chp-mandatory-semantic-schema.md).
2. Define the common binary root, record framing, references, and canonical primitive types while preserving the frozen semantic requirements.
3. Define exact wire encodings for the mandatory CHP logical objects.
4. Define architecture ABI supplements for x86_64, AArch64, and RISC-V64, including root-register conventions and entry-state details.
5. Define parser limits, error behavior, and canonical test vectors.
6. Implement a reference Rust parser and semantic validator.
7. Implement at least one producer and one consumer, then adapter conformance tests for additional boot environments.

The binary ABI MUST be derived from the agreed semantic profile rather than allowing an early wire layout to dictate incomplete or contradictory semantics.
