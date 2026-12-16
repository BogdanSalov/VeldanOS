# UBS Memory and Resource Model

**Status:** Normative semantic model for CHP-referenced concepts; binary ABI deferred
**Scope:** Semantics of physical memory, boot-time allocations, resource ownership, access, and reclamation  
**Parent specification:** [Unified Boot Specification](../ubs.md)  
**Related document:** [Handoff Data Model](handoff-data-model.md)  
**Normative status:** Not frozen; this document defines the proposed logical contract, not a binary ABI

## 1. Purpose

This document defines how a UBS producer describes memory and resources that exist at the loader-to-kernel boundary, and how a consumer determines what it may use, preserve, modify, transfer, or reclaim.

The design must work across different processor architectures, firmware environments, bootloaders, hypervisors, and operating-system boot models. It must not require a producer to use a particular allocator, firmware memory map, image-loading strategy, or boot sequence.

The central proposal is to model a resource using several independent dimensions:

- **identity and extent** — what resource is being described and where or how it is identified;
- **kind and attributes** — what it is and what properties it has;
- **ownership and sharing** — who controls it at handoff and who may access it;
- **access rights** — which operations are permitted;
- **lifetime and reclamation** — how long guarantees remain in force and when the resource may be reused;
- **constraints and relationships** — what allocations, mappings, or consumers it supports.

These dimensions must not be collapsed into one memory type or one resource-state flag. For example, a region can be ordinary RAM, currently occupied by a kernel image, owned by the kernel after handoff, readable and executable under the entry contract, and not reclaimable until the kernel has relocated or otherwise finished using it.

UBS specifies observable semantics. A producer may internally use UEFI memory descriptors, a Device Tree, ACPI, a hypervisor interface, a private allocator, fixed platform reservations, or no general-purpose allocator at all. It must translate the information it can guarantee into the common model without fabricating facts it does not know.

## 2. Design goals and non-goals

### 2.1. Goals

1. Give the kernel a safe, unambiguous account of physical memory and relevant non-memory resources.
2. Separate resource description from ownership transfer and permission.
3. Express temporary boot allocations and their exact reclamation conditions.
4. Support both simple and sophisticated boot environments.
5. Preserve platform-specific capabilities without making them mandatory for portable consumers.
6. Allow partial inventories while making completeness explicit.
7. Permit resource sharing and aliases where the platform genuinely supports them.
8. Support direct boot, firmware-mediated boot, chainloading, kexec-like transitions, virtual machines, and embedded/ROM-oriented systems.
9. Make malformed, contradictory, or unsupported information detectable before the kernel relies on it.
10. Keep the logical model independent of a serialized representation.

### 2.2. Non-goals

This model does not define:

- the kernel's physical or virtual memory manager;
- a universal page size, page-table format, allocator, or DMA API;
- a universal device-driver interface;
- a universal cache-maintenance or memory-encryption programming interface;
- a universal firmware runtime-services contract;
- a requirement that all physical memory be discovered or managed by the boot environment;
- a requirement that the boot environment allocate all kernel memory from one pool;
- a universal method for discovering or enumerating hardware;
- a guarantee that every resource is available to the kernel merely because it is described.

The architecture binding and platform-specific specifications remain responsible for processor entry conditions and hardware-specific details.

## 3. Terminology

- **Resource:** A bounded or otherwise explicitly identified entity that may be owned, shared, accessed, reserved, or consumed. Physical memory is one resource class, not the definition of all resources.
- **Memory region:** A physical-address range with memory-specific semantics.
- **Allocation:** A resource extent assigned for a particular purpose, such as the kernel image, stack, handoff storage, or an initial module.
- **Reservation:** A constraint that prevents some or all consumers from allocating or reclaiming a resource.
- **Owner:** The entity with the contractual right and responsibility to control a resource. Ownership is not inferred from who created or discovered it.
- **Consumer:** An entity that reads, writes, executes, maps, or otherwise uses a resource.
- **Producer:** The boot environment that constructs the UBS handoff.
- **Reclamation:** The transition that makes a resource available for a new allocation after all prior obligations have ended.
- **Handoff boundary:** The defined instant at which control is transferred to the kernel under the applicable architecture binding.
- **Boot environment:** The loader, firmware, hypervisor interface, chainloader, or other environment responsible for preparing the handoff.

These terms describe contractual roles. They do not require separate software components or privilege domains.

## 4. Resource model

### 4.1. Resource as a first-class object

The common model should represent resources independently from the records that describe devices, processors, artifacts, or facilities.

A resource record identifies one resource and describes its properties. Other records may refer to it using typed references. A device record, for example, may reference a memory-mapped register range, an interrupt allocation, and a DMA constraint resource.

A resource is not necessarily memory-addressable. The common model must allow resource kinds such as:

- CPU physical memory ranges;
- I/O port ranges or architecture-specific I/O spaces;
- interrupt vectors, lines, or controller allocations;
- DMA addressability windows and constraints;
- processor-local or platform-defined facilities;
- opaque platform resources whose semantics are defined by an extension.

The common core should standardize the concepts and relationships, not force every architecture to pretend that unlike resources share one address space.

### 4.2. Identity and extent

Every resource must have a stable identity within the handoff. Identity must not be inferred from its position in the record inventory.

A resource extent MUST use a typed locator. For a physical memory region this is a physical address range. For another resource it may be an address range in a named I/O space, a bounded identifier range, or an opaque locator defined by a platform extension.

An extent definition must establish:

- the locator or address-space kind;
- the base or start;
- the length or bounded end;
- the interpretation of units;
- applicable alignment and granularity constraints;
- whether the extent is contiguous;
- whether arithmetic overflow or an unrepresentable endpoint makes it invalid.

Resource ranges use the normative half-open interval convention: start is included and end is excluded. This makes length and adjacency unambiguous. The binary ABI MUST encode this convention unambiguously and define checked endpoint validation.

A resource with no meaningful contiguous extent must use a resource-specific locator rather than inventing an address range.

### 4.3. Resource kind versus attributes

Resource kind identifies the fundamental nature of the resource. Attributes describe properties that may coexist.

For memory, kind and attributes must be separate. For example, RAM is not itself a complete statement about cacheability, persistence, encryption, reliability, NUMA locality, or whether the range is currently available.

A producer must not use a single enumerated memory type to encode unrelated dimensions that may independently vary.

### 4.4. Description is not authority

The presence of a resource record does not grant permission to access the resource. A record may describe a range that is reserved for firmware, owned by a hypervisor, or visible only for diagnostic purposes.

Consumers must derive permission from the explicit ownership, access, and lifetime contract, together with the applicable architecture and platform rules. They must not infer permission from a resource's name, type, address, or the fact that it was included in the handoff.

## 5. Physical memory model

### 5.1. Canonical physical memory inventory

UBS should provide a normalized inventory of physical address ranges relevant to the kernel's initial memory-management decisions.

The inventory should describe all physical ranges that the producer can reliably classify within the scope of the selected conformance profile. It must explicitly communicate whether the inventory is exhaustive for that scope.

The model must permit systems where the producer cannot enumerate all physical memory, where memory is dynamically exposed, or where the platform restricts visibility. An incomplete map is not equivalent to a complete map with omitted ranges treated as free.

A consumer must treat unreported physical ranges as unavailable unless another applicable contract explicitly defines their status.

### 5.2. Memory classification

The common taxonomy should include semantic classifications at least equivalent to:

- **Usable RAM:** ordinary volatile memory that may be managed as general-purpose system memory when ownership and lifetime permit.
- **Reserved RAM:** RAM withheld from general allocation by firmware, platform policy, a hypervisor, or another owner.
- **Boot allocation:** RAM occupied or assigned to an object created for the current boot, such as the kernel image, boot stack, handoff data, modules, or temporary buffers.
- **Firmware-owned memory:** memory whose use or reclamation remains subject to firmware ownership or platform rules.
- **Persistent memory:** memory with persistence semantics that differ from ordinary volatile RAM.
- **Device memory / MMIO:** addressable regions used to access devices or platform registers; these are not ordinary RAM.
- **Unusable memory:** ranges known to be defective, inaccessible, or otherwise unsafe for ordinary use.
- **Special-purpose memory:** ranges with platform-defined semantics that do not fit the common categories and require an explicit definition or extension.

These are semantic categories, not necessarily the final ABI enumeration. A producer must not classify MMIO as usable RAM merely because it is mapped in the CPU physical address space.

### 5.3. Classification is not availability

Memory classification answers what a range represents. Availability answers whether and when a particular consumer may use it.

A range classified as RAM may be unavailable because it is reserved, allocated, shared under restrictions, or still owned by the producer. Conversely, a range may become available after a documented reclamation condition is met.

The consumer must evaluate classification together with ownership, access, lifetime, and reservation constraints. No single classification value may imply immediate allocatability.

### 5.4. Overlapping descriptions

The preferred canonical memory inventory is a non-overlapping partition of the physical address ranges covered by the inventory. Each address should resolve to one unambiguous effective description for the purposes of general memory management.

Some platforms expose overlapping views, aliases, encrypted and decrypted mappings, or nested reservations. These cannot be represented by silently emitting contradictory overlapping memory records.

Where overlapping descriptions are meaningful, the specification must represent the relationship explicitly, for example through a base region plus a typed subregion/reservation relationship or through an explicit alias relation. The effective semantics must be deterministic and independent of record order.

A producer must not rely on “most specific record wins”, last-record-wins, or undocumented priority rules. A consumer must reject contradictory overlaps that cannot be resolved under a defined rule.

### 5.5. Memory attributes

The common model should allow independently specified attributes where known and relevant, including:

- cacheability and memory type;
- CPU read, write, and execute restrictions;
- coherency properties;
- persistence and volatility;
- encryption or confidentiality state;
- reliability or known error status;
- NUMA or locality association;
- DMA visibility or device-access restrictions;
- alignment and granularity constraints;
- hot-plug or dynamic availability properties.

Not every producer can know or express every attribute. Unknown, unsupported, and not-applicable must remain distinguishable where the distinction affects safe interpretation.

The common model reports attributes; it does not prescribe how the kernel programs page tables, cache controllers, memory encryption, or device mappings.

### 5.6. Addressability

A physical range must be representable and addressable under the applicable architecture binding. The handoff must not assume that every physical address fits in the kernel's native pointer width.

The consumer must validate range arithmetic without overflow and must account for architecture-specific physical-address limits, translation state, and any platform-defined address restrictions.

A physical address is not a virtual address, a DMA address, or an offset into the handoff. Those address spaces must remain distinct.

## 6. Ownership and access

### 6.1. Ownership is explicit

Each resource MUST have an ownership state at the handoff boundary. The common ownership states are:

- **Producer-retained:** the boot environment or another named authority retains control; the kernel has no implied right to modify or reclaim it.
- **Transferred:** control is transferred to the kernel at handoff, subject to stated access and lifetime restrictions.
- **Shared:** ownership or control is shared under explicitly stated rules, including which parties may perform which operations.
- **Platform-managed:** control remains with firmware, a hypervisor, a service processor, or another platform authority; the kernel may have only the explicitly declared access.
- **Unassigned:** the resource is described but no ownership transfer or allocation is asserted.

The ABI MAY use different numeric encodings, but it MUST preserve these semantic distinctions.

A resource MAY have a current owner and a future owner. When ownership changes after the handoff boundary, the description MUST state the transfer event or condition, the responsible authority, and the point at which the consumer may rely on the new ownership state. Until that condition is satisfied, the current ownership and access rules remain in force.

### 6.2. Access rights are independent

Access permissions must be described independently from ownership. The model MUST support at least:

- read;
- write;
- execute;
- map or expose to a specified address space;
- allocate or suballocate;
- reclaim or release;
- device access / DMA, where applicable.

Not every right applies to every resource kind. Permissions must be scoped to a resource and, where needed, to a consumer or access domain.

The absence of a permission is not permission. A consumer must not infer write or execute rights from read access, or infer CPU access from device visibility.

### 6.3. Sharing and conflicts

Shared resources require an explicit sharing policy. The policy must state whether access is read-only, coordinated, partitioned, or otherwise constrained.

Exclusive allocations must not overlap other exclusive allocations in a way that creates conflicting use. Shared physical memory may intentionally be referenced by multiple records, but all participants and access restrictions must be compatible.

The model must permit a hypervisor to retain ownership of machine memory while presenting a guest-physical memory inventory to a guest kernel. Guest-physical addresses must not be misrepresented as host physical addresses.

## 7. Lifetime and reclamation

### 7.1. Lifetime is a first-class property

Every resource whose availability may change must have an explicit lifetime contract. A consumer must know not only who owns a resource, but also when it may be modified or reclaimed.

The lifetime model must be event-based rather than tied to a particular bootloader implementation. The proposed lifecycle milestones are:

- **Handoff:** control has transferred and the consumer may begin validating the handoff.
- **Handoff consumed:** the consumer has completed parsing or copying the relevant metadata and no longer needs the original representation for that purpose.
- **Artifact consumed:** a particular supplied artifact is no longer needed by the consumer, according to that artifact's contract.
- **Subsystem initialized:** a specified kernel subsystem has completed the transition that permits release of a temporary resource.
- **Explicit release:** the consumer has performed a defined release action where the resource contract requires one.
- **Never reclaimable by kernel:** the resource remains reserved or owned outside the kernel for the duration of the relevant operating-system instance.

These are semantic events. The ABI may encode a lifetime class, a release condition, or a reference to a more detailed contract.

### 7.2. Reclamation classes

The common model should support at least the following reclamation behavior:

- **Permanent reservation:** not reclaimable by the kernel under the stated contract.
- **Kernel-lifetime allocation:** remains assigned to the kernel for its operating lifetime or until an explicit kernel-defined release.
- **Until handoff consumed:** may be reclaimed after the consumer has safely copied or finished reading the relevant handoff data.
- **Until artifact consumed:** may be reclaimed after the consumer has finished using the identified artifact.
- **Until subsystem initialized:** may be reclaimed only after the named subsystem or initialization phase has completed.
- **Explicitly releasable:** may be reclaimed only after a defined release protocol or condition.
- **Externally managed:** reclamation is controlled by an authority outside the kernel.

A producer must not use a vague “temporary” label without defining the event that ends the obligation.

### 7.3. Dependency-aware reclamation

A memory range may contain multiple objects or be referenced by multiple records. Its reclamation condition is the latest condition required by any live object or reference within the range.

The kernel must not reclaim a range merely because it has parsed one record if the same range still contains another required object, an artifact in use, or metadata needed later.

The logical model should allow one resource to be divided into independently reclaimable subranges when the producer can describe those extents safely. Otherwise, the whole resource must follow the most restrictive applicable lifetime.

### 7.4. Reclamation does not imply sanitization

Permission to reclaim a resource means it may be reused under the ownership contract. It does not guarantee that its previous contents have been erased.

Where confidentiality or data remanence matters, the contract must state any required clearing or sanitization behavior separately. The kernel must not assume that reclaimed memory is zero-filled unless that is an explicit guarantee.

## 8. Boot allocations and artifact placement

### 8.1. Boot allocations are resources

Every memory allocation that remains relevant at handoff must be represented or covered by a clearly defined resource description. Typical examples include:

- kernel image and segments;
- boot and transition stacks;
- handoff root, records, and referenced data;
- initial page tables or translation structures;
- modules and initial filesystem images;
- firmware tables or Device Tree data;
- framebuffer or early console buffers when memory-backed;
- temporary decompression or relocation buffers;
- memory reserved for platform or hypervisor use.

A producer must describe the actual occupied extent, not merely the preferred load address or original image file size.

### 8.2. Placement constraints

Where the kernel or another artifact has placement constraints, the producer should report the constraints that remain relevant after loading. Examples include alignment, maximum address, required addressability, segment permissions, and relationships between physical and virtual load locations.

The model must not require all loaders to use the same placement algorithm. A loader may choose any placement that satisfies the artifact and architecture contract, then report the resulting placement and constraints.

### 8.3. Image segments and gaps

An executable image may consist of multiple segments with different permissions and gaps. The memory model must not imply that the entire span between the lowest and highest segment is one uniformly occupied allocation unless it actually is.

The artifact description should be able to refer to its constituent memory resources or segments. Any gaps may be available for reuse only if they are separately described as available and do not contain required metadata or padding with defined semantics.

### 8.4. Relocation and decompression

A producer may load an image directly at its final location or use temporary staging and decompression buffers. UBS does not prescribe either approach.

At handoff, the producer must describe the final image placement and every temporary region that remains reserved. A staging buffer that has already been released need not remain in the handoff inventory, provided its memory is correctly represented as available and no remaining object depends on it.

## 9. Resource relationships and constraints

Resources may be related by:

- assignment to a device, processor, artifact, or facility;
- parent/subregion containment;
- aliasing or alternate address-space views;
- sharing between consumers;
- dependency on another resource;
- locality or proximity;
- allocation constraints such as alignment, boundary, or addressability.

Relationships must be typed and validated. A reference to a resource must not be interpreted as an allocation assignment unless the relationship explicitly says so.

The common model should permit resource constraints to be represented without requiring a complete general-purpose resource-allocation solver in every kernel. A simple consumer may ignore constraints irrelevant to resources it does not use; it may not ignore a constraint that governs a resource it intends to access or allocate.

## 10. Non-memory resources

The resource model extends beyond physical memory, but it must not flatten all resource types into a generic integer range.

### 10.1. I/O spaces

I/O port ranges and architecture-specific I/O spaces must identify their address-space kind. They must not be confused with CPU physical memory addresses.

### 10.2. Interrupt resources

Interrupt resources may describe an assigned interrupt, a permitted range, a controller input, or a routing relationship. The record must distinguish an allocated interrupt from a merely discoverable controller capability. Triggering, polarity, routing, and controller-specific details belong to the relevant platform or architecture definitions.

### 10.3. DMA resources

DMA constraints may describe addressability limits, segment boundaries, alignment, coherency, or an IOMMU translation domain. A DMA address must never be assumed equal to a CPU physical address.

A handoff may report DMA capabilities and constraints without claiming that a device is already configured for DMA or that the kernel has permission to start transfers.

### 10.4. Opaque platform resources

A platform may expose a resource whose semantics are not standardized by the common core. Such a resource must be namespaced, versioned, and marked with appropriate criticality. A portable consumer may ignore it only when it is non-critical and its absence does not invalidate a common guarantee.

## 11. Boot-model independence

UBS must define the state visible at handoff, not prescribe how the system arrived there. The same resource semantics must apply to the following models.

### 11.1. Firmware-mediated boot

A firmware boot service may supply an initial memory map and reserve regions. The producer normalizes the relevant facts, resolves temporary firmware allocations according to the firmware's exit or transition rules, and reports the ownership and lifetime that apply after handoff.

The common model must not expose firmware-specific descriptor numbers as universal memory semantics.

### 11.2. Native or custom bootloader

A custom loader may use its own allocator, fixed memory layout, or platform-specific discovery. It reports the final resource state and the guarantees it can make. It is not required to emulate UEFI services or data structures.

### 11.3. Chainloading

A chainloader may inherit allocations and reservations from a preceding loader. It must preserve any obligations that remain in force and must not claim ownership of inherited resources unless ownership is actually transferred.

The handoff must describe the effective state at the final kernel boundary, not merely the resources allocated by the last loader stage.

### 11.4. Kernel-to-kernel or kexec-style boot

A kernel acting as the next boot environment may reserve its own runtime memory while preparing a new kernel. The new handoff describes the memory and resources visible to the new kernel, including retained regions belonging to the previous kernel or platform.

UBS must not assume that firmware was re-entered or that a cold reset occurred. Any residual hardware state or retained resource ownership that affects the new kernel must be explicitly represented by the applicable binding or platform records.

### 11.5. Hypervisor and virtual-machine boot

A hypervisor may expose guest-physical memory and virtual devices. The guest handoff describes the guest's resource view and must identify the relevant address-space context. It must not imply that guest-physical addresses are host physical addresses or that the guest owns host resources.

Shared-memory regions and hypervisor-mediated devices require explicit sharing and access semantics.

### 11.6. Embedded, ROM, and fixed-layout boot

An embedded loader may use statically assigned memory regions and no dynamic allocator. It can still conform by describing the known ranges, fixed reservations, ownership, and lifetime.

UBS must not require heap allocation, filesystem support, firmware services, or dynamic resource discovery from the producer.

### 11.7. Direct boot and minimal environments

A minimal producer may supply only the mandatory common inventory and the resources needed for the selected profile. The common contract must permit a small implementation while making omissions and unknowns explicit.

A producer must not claim a complete inventory or a guarantee it cannot establish merely to satisfy a field-presence requirement.

## 12. Completeness, provenance, and normalization

The memory and resource inventory must communicate its scope and completeness. At minimum, the model must distinguish:

- complete for the declared physical-address scope;
- partial, with known omissions or limitations;
- unknown completeness;
- intentionally filtered by platform policy.

Where relevant, a record should identify whether information was reported by firmware, discovered by the loader, inherited from a previous stage, supplied by a hypervisor, fixed by platform design, or derived by normalization.

Provenance does not prove correctness. The consumer remains responsible for validation and must treat all handoff input as untrusted.

Normalization must preserve distinctions needed for safe use. If a source format cannot express ownership or lifetime, the producer must not invent those properties. It must report the uncertainty or apply an explicit platform rule that is independently defined.

When multiple sources disagree, the producer should resolve the conflict before handoff using documented platform authority rules. If it cannot resolve a contradiction that affects safety, it must mark the relevant information unusable or fail to produce a conforming handoff. Consumers must not resolve conflicts based on record order.

## 13. Validation and error handling

A consumer must validate the resource inventory before using it to initialize memory management or access devices.

Validation should include:

1. **Structural validation:** record bounds, resource identity uniqueness, locator encoding, and range arithmetic.
2. **Address-space validation:** every extent has a known address-space kind and valid interpretation for its resource type.
3. **Classification validation:** memory classifications and attributes are valid for the declared resource kind.
4. **Ownership validation:** ownership and access declarations are internally consistent.
5. **Lifetime validation:** reclamation conditions are recognized and do not contradict dependencies.
6. **Overlap validation:** exclusive extents do not conflict; intentional overlaps have explicit relationships and deterministic semantics.
7. **Reference validation:** every required device, artifact, or facility resource reference resolves to a compatible resource.
8. **Completeness validation:** the consumer does not interpret a partial map as exhaustive.
9. **Profile validation:** mandatory resource classes and guarantees for the selected conformance profile are present.

Malformed ranges, arithmetic overflow, duplicate identities, contradictory ownership, invalid critical references, or unresolved critical overlaps invalidate the affected handoff or mandatory resource set.

A consumer may ignore an unsupported non-critical resource description only if doing so cannot cause it to allocate, overwrite, or access an unsafe range. Unknown critical resource semantics require rejection.

The kernel must fail safely rather than guess. In particular, it must never treat an unclassified range as free RAM, infer ownership from a physical address, or reclaim a resource because a familiar loader usually releases it.

## 14. Conformance profiles and capability levels

A single common model should support producers with very different capabilities. Conformance should therefore be defined by explicit profiles rather than by assuming that every implementation has a full hardware inventory.

Profiles may specify:

- the minimum physical memory inventory required;
- whether the memory map must be exhaustive;
- required ownership and lifetime information;
- mandatory boot allocations that must be described;
- required non-memory resource classes;
- required completeness and provenance reporting;
- platform-specific constraints that affect safe startup.

A profile must state its assumptions and guarantees precisely. A minimal embedded profile may be valid with a fixed memory layout and a small set of resources. A general-purpose PC profile may require a more complete memory map and richer platform resource descriptions.

Profiles may add requirements but must not weaken the semantics of the common core. A consumer must be able to identify the profile and determine whether it supports the guarantees required by that profile.

## 15. Security considerations

The handoff is untrusted input, even when produced by firmware or a trusted loader. Resource metadata can cause catastrophic memory corruption if accepted without validation.

The consumer must:

- validate every range and length with overflow-safe arithmetic;
- avoid dereferencing unvalidated locations;
- verify that the handoff storage itself is readable and bounded;
- reject contradictory ownership or access claims;
- never infer that described memory is safe to execute;
- avoid assuming reclaimed memory is zeroed;
- distinguish guest-visible resources from machine resources;
- apply architecture-specific rules for memory encryption, cacheability, and device access;
- treat security claims and resource permissions as separate concepts.

A malicious or defective producer may deliberately describe kernel memory as free, omit reservations, or claim access to platform-owned resources. Consumers must validate internal consistency and honor only the guarantees defined by the selected contract and platform binding.

## 16. Relationship to other UBS documents

- The [Handoff Data Model](handoff-data-model.md) defines record identity, references, criticality, provenance, and snapshot validation.
- Architecture bindings define physical address interpretation, CPU entry state, translation, cache, and coherency requirements.
- Device and platform models define device identity and the meaning of resource assignments.
- Artifact definitions identify the content and purpose of supplied objects; this document defines the resource semantics of their storage.
- Security definitions describe trust evidence and policy context; resource ownership does not itself establish trust.

No document may silently override the ownership, access, or lifetime semantics defined here.

## 17. Semantic decisions closed for CHP

The following decisions are settled at the semantic level. Their numeric tags, exact field encodings, and finite ABI limits remain wire-format work.

1. **Resource identity and multiplicity:** each resource has one unique handoff-local identity. A resource description may identify one resource with one or more explicitly typed extents/locators where its resource kind requires them. One resource may back multiple records; metadata records do not imply separate allocations.
2. **Address spaces:** every address-bearing extent identifies exactly one address-space kind. The common vocabulary distinguishes host/platform physical, guest-physical, CPU-virtual, device/DMA, I/O-space, and handoff-relative locations. Platform-defined spaces require a namespaced definition. No conversion or equivalence is implicit.
3. **Range convention:** memory and range-based resource extents are half-open intervals [base, end). Empty or overflowing extents are invalid. The ABI must encode a bounded extent without relying on unchecked base-plus-length arithmetic.
4. **Inventory model:** the inventory descriptor declares scope and completeness. A producer may provide a partial inventory, but every allocatable range and every resource needed for mandatory CHP guarantees must be fully described. Omitted or unclassified physical ranges are unavailable for general allocation. A complete inventory is complete only for its explicitly named scope.
5. **Memory normalization and overlap:** for each declared address-space view, the effective allocatable memory map must be unambiguous. A producer should emit a non-overlapping normalized partition for ordinary memory classification. Intentional aliases, containment, overlays, or subregion reservations are represented as explicit typed relationships; record order and implicit priority never resolve conflicts. Contradictory overlaps are invalid.
6. **Classification and availability:** memory kind/classification, attributes, ownership, access, and lifetime are independent dimensions. No classification alone grants allocation or access.
7. **Ownership and access:** ownership disposition and consumer access rights are independent. The common semantic states are producer-retained, transferred, shared, platform-managed, and unassigned. Access rights are explicit and scoped; absent rights grant no permission. A producer cannot promise transfer or release beyond its authority.
8. **Lifetime and reclamation:** each resource has a defined lifetime/reclamation condition or an explicit permanent/external-management disposition. When multiple live objects share backing storage, the most restrictive applicable release condition governs the whole extent unless independently reclaimable subextents are described.
9. **Resource kinds:** the common model distinguishes CPU memory, MMIO/device memory, I/O-space, interrupt resources, DMA constraints/windows, and namespaced opaque platform resources. A typed locator is required where a conventional address range is not meaningful. Device assignment or mere description does not itself grant authority.
10. **Guest and DMA isolation:** guest-physical addresses describe only the guest-visible physical view and do not imply host placement, host ownership, or host DMA reachability. DMA addresses are never assumed equal to CPU physical addresses.

These rules are normative semantic decisions for CHP resources. The ABI may choose compact encodings but MUST preserve every distinction above.

## 18. Design summary

The UBS Memory and Resource Model is based on one rule: **a resource is usable only when its identity, extent, kind, ownership, access rights, and lifetime make that use valid**.

Memory classification alone is never sufficient to establish availability. A resource record is descriptive, not an authorization token. Reclamation is an explicit lifecycle transition, not an assumption based on loader convention.

By standardizing these semantics while leaving discovery and allocation strategies implementation-defined, UBS can remain interoperable across firmware types, loaders, architectures, hypervisors, and operating-system boot models.

## 19. Normative CHP resource requirements

The mandatory subset is fixed by [CHP Mandatory Semantic Schema](chp-mandatory-semantic-schema.md).

- **UBS-MEM-001:** Every resource satisfying a mandatory CHP guarantee MUST have a unique identity, kind, typed extent/locator, ownership, access rights, and lifetime/reclamation rule.
- **UBS-MEM-002:** Every extent MUST identify its address space. Host-physical, guest-physical, CPU-virtual, device/DMA, I/O, and handoff-relative addresses MUST NOT be interchanged.
- **UBS-MEM-003:** Memory extents use half-open semantic intervals [base, end); the ABI MUST encode this unambiguously and consumers MUST use checked arithmetic.
- **UBS-MEM-004:** Inventory scope and completeness MUST be declared. Partial/unknown inventories MUST NOT be treated as exhaustive.
- **UBS-MEM-005:** Unreported or unclassified physical ranges MUST be unavailable for general allocation unless another identified trusted contract establishes their status.
- **UBS-MEM-006:** A range MUST NOT be offered as allocatable unless its full extent, RAM classification, address space, ownership transfer, access, and lifetime authorize allocation.
- **UBS-MEM-007:** Producers MUST account for kernel, active stack, handoff storage, active translation structures, and required artifact extents.
- **UBS-MEM-008:** Ownership, access, and lifetime are independent; absent/unknown permission MUST NOT mean permission.
- **UBS-MEM-009:** Overlaps MUST have explicit compatible aliasing, containment, or sharing semantics; record order MUST NOT resolve conflicts.
- **UBS-MEM-010:** A producer MUST NOT promise transfer or reclamation without authority to do so.
- **UBS-MEM-011:** Reclamation MUST wait until every object/reference backed by an extent meets its release condition; reclamation does not imply sanitization.
- **UBS-MEM-012:** Guest-physical ranges MUST NOT imply host placement, host ownership, or DMA reachability.
- **UBS-MEM-013:** Non-memory resources MUST use typed resource-specific locators, not fabricated CPU physical ranges.
- **UBS-MEM-014:** Consumers MUST validate extent, address space, ownership, access, lifetime, overlaps, and profile before adopting resources.
