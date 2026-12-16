# UBS Device and Platform Model

**Status:** Normative semantic model for CHP-referenced concepts; binary ABI deferred
**Scope:** Logical description of devices, platform topology, and early-boot facilities transferred to the kernel  
**Parent specification:** [Unified Boot Specification](../ubs.md)  
**Normative status:** Not yet frozen; this document defines proposed semantics, not a binary ABI

## 1. Purpose

This document defines how a UBS handoff describes the devices and platform facilities known at the transfer boundary. It establishes common semantics for device identity, topology, discovery completeness, operational state, dependencies, resource assignments, and early-boot facilities.

The model is intended to work across firmware-mediated systems, custom loaders, chainloaded environments, kernel-to-kernel boot, virtual machines, and embedded platforms. It does not require a particular bus, firmware interface, device enumeration strategy, or runtime driver architecture.

UBS describes platform facts and producer guarantees. It is not a device-driver API, a runtime device-management protocol, or a replacement for ACPI, Device Tree, PCI configuration mechanisms, or other native platform descriptions.

## 2. Design principles

1. **Describe facts, not driver policy.** A record reports identity, topology, resources, state, and constraints; it does not prescribe a driver implementation.
2. **Graph semantics.** Devices and facilities may have multiple relationships. The common model must not require every platform to fit a strict parent-child tree.
3. **Independent state dimensions.** Presence, discovery, configuration, operational state, availability, ownership, and access authority are distinct.
4. **Explicit completeness.** An inventory is exhaustive only when the producer says so and defines its scope.
5. **Typed relationships.** Parentage, bus attachment, dependency, resource assignment, and functional association must not be conflated.
6. **Shared resource semantics.** Resource ownership, access, sharing, and lifetime are defined by the Memory and Resource Model, not duplicated in device records.
7. **Native description preservation.** ACPI, Device Tree, and platform-specific data may supplement normalized records without silently contradicting them.
8. **Boot-model neutrality.** No common semantic may depend on UEFI, a particular firmware service, or a particular loader.
9. **Safe uncertainty.** Unknown, unsupported, inaccessible, and intentionally omitted information remain distinguishable.
10. **Immutable handoff snapshot.** Records describe the producer's observations and guarantees at handoff; dynamic changes belong to runtime interfaces.

## 3. Conceptual model

The platform description consists of:

- **Device records**, representing discoverable hardware or virtual devices.
- **Platform facility records**, representing system-wide or processor-associated facilities needed during early initialization.
- **Relationship references**, connecting devices, facilities, processors, resources, and other records.
- **Native description references**, identifying ACPI tables, Device Tree blobs, or other platform payloads.
- **Inventory metadata**, describing discovery scope, completeness, provenance, and limitations.

The logical model is a graph. A device may be attached to a bus, depend on a clock, use an interrupt controller, share a resource, and be associated with a processor or locality domain. Those are different relationships and may have different cardinalities.

A record's physical position or enumeration order must never imply topology or dependency.

## 4. Device identity

### 4.1. Handoff-local identity

Every Device record must have a unique identity within the handoff. This identity is stable for the lifetime of the snapshot and is the target of common UBS references.

Handoff-local identity is not required to remain stable across boots. It must not be derived solely from enumeration order, a display name, or a physical address.

### 4.2. Hardware and platform identifiers

A device may expose one or more identifiers from different namespaces, including:

- bus-specific identifiers, such as vendor/device and subsystem identifiers;
- firmware path or handle;
- ACPI namespace path or hardware identifier;
- Device Tree compatible strings and node path;
- architecture- or SoC-specific peripheral identifier;
- hypervisor-defined virtual-device identifier;
- platform-assigned stable identifier.

Every identifier must carry or imply its namespace and interpretation rules. Identical byte strings from different namespaces are not equivalent.

A producer must preserve identifiers as reported where practical. Normalization must not erase the original namespace or make a firmware-local handle appear globally stable.

### 4.3. Device class and function

A record may declare one or more class or function descriptors. A class is descriptive metadata, not a guarantee that a particular driver exists.

The common taxonomy should support broad categories such as:

- processor-associated and interrupt infrastructure;
- timers and clocks;
- buses and bridges;
- storage controllers and storage devices;
- network controllers;
- display and graphics devices;
- input devices;
- serial and console devices;
- memory controllers and memory devices;
- DMA engines and IOMMU units;
- power, reset, and thermal controllers;
- security and cryptographic devices;
- virtual and paravirtual devices;
- platform-specific or unknown devices.

The taxonomy must be extensible and must not attempt to encode every vendor-specific function in the common core.

## 5. Device topology and relationships

### 5.1. No mandatory tree

The device topology is a directed, typed graph. A device can have multiple associations that do not represent containment.

The model should distinguish at least these relationship kinds:

- **Contained by:** physical or logical containment, such as a function within a controller.
- **Attached to:** connection to a bus, interconnect, or host bridge.
- **Parented by:** platform-defined hierarchy where parent semantics are meaningful.
- **Depends on:** a prerequisite such as a clock, reset controller, power domain, or firmware service.
- **Uses resource:** assignment or permitted use of a Resource record.
- **Interrupt routed through:** association with an interrupt controller or routing facility.
- **DMA translated by:** association with an IOMMU or DMA translation facility.
- **Coherent with:** membership in a cache-coherency or shareability domain.
- **Associated with processor/domain:** locality, affinity, or processor association.
- **Functionally associated with:** a relationship defined by a platform or device class.

Each relationship type must define direction, cardinality, whether cycles are valid, and the meaning of a missing target.

### 5.2. Buses and interconnects

Buses may be represented as devices, facilities, or topology records according to the relevant binding. The selected representation must be unambiguous and consistent within a profile.

Bus records may describe bus type, segment/domain identity, addressing properties, hierarchy, and enumeration scope. Bus-specific configuration mechanisms remain outside the common core.

A bus attachment does not imply that every device on the bus has been enumerated. Inventory completeness is declared separately.

### 5.3. Multiple views

A platform may expose several valid topology views: physical containment, bus connectivity, power domains, interrupt routing, IOMMU grouping, and locality. These views must not be collapsed into one parent pointer.

The model must allow multiple relationships between the same pair of records when their types differ.

## 6. Presence, discovery, configuration, and operational state

These properties are independent dimensions. A single enum must not combine them.

### 6.1. Presence

Presence describes whether the producer has evidence that the device exists in the described environment:

- **Present:** existence is established.
- **Absent:** absence is established within a defined scope.
- **Unknown:** presence cannot be determined.
- **Not applicable:** the record does not describe a physically or logically present device.

A virtual device may be Present even though no corresponding physical device is exposed to the guest.

### 6.2. Discovery condition

Discovery describes how the device entered the inventory:

- discovered and identified;
- declared by firmware or platform description;
- supplied by a hypervisor;
- statically declared by the platform profile;
- inherited from a preceding boot stage;
- partially identified;
- not enumerated, but referenced by another record.

Discovery provenance does not itself establish trust or operational readiness.

### 6.3. Configuration state

Configuration state describes what the producer knows about the device's configuration at handoff. It may include:

- unconfigured;
- configured by firmware;
- configured by an earlier loader;
- configured by a preceding kernel;
- configured by a hypervisor;
- partially configured;
- configuration unknown.

A configuration claim must identify the scope of the configuration and any settings that the kernel may rely upon. “Configured” must not mean merely that the device was detected.

### 6.4. Operational state

Operational state describes the observed or guaranteed function of the device:

- operational;
- operational with limitations;
- initialized but not operational;
- disabled;
- quiesced or stopped;
- failed;
- unknown;
- not applicable.

The producer must distinguish a guaranteed state from a best-effort observation. A device can be Present and Available while not operational, or operational but unavailable to the kernel.

### 6.5. Availability and authority

Availability describes whether the kernel is permitted and able to use the device under the handoff contract. Authority describes who controls configuration or access.

Possible authority classes include:

- kernel-controlled;
- kernel may claim after satisfying stated conditions;
- firmware/platform-managed;
- hypervisor-managed;
- shared under an explicit protocol;
- reserved for another execution environment;
- unavailable to the kernel;
- unknown.

Presence, operational state, or a resource reference alone does not grant the kernel authority to access or reconfigure a device.

## 7. Device resources

A device may refer to zero or more Resource records. Examples include:

- memory-mapped register ranges;
- port I/O ranges;
- interrupt vectors, lines, or controller inputs;
- DMA address ranges or channels;
- IOMMU contexts or mappings;
- configuration-space access windows;
- device-local memory;
- reset, clock, power, and control resources.

Resource references must use the common Resource model. Device records must not redefine ownership, access rights, sharing, address-space semantics, lifetime, or reclamation.

A device may have a resource that is described but not assigned to the kernel. A resource may be shared by multiple devices or consumers only where the resource definition and platform rules explicitly allow it.

A producer must not encode a device register address as an ordinary CPU pointer unless the applicable address-space semantics explicitly establish that interpretation.

## 8. Platform facilities

Facilities are early-boot capabilities or hardware services that may be system-wide, processor-local, or associated with a device. A facility may be represented by a dedicated Facility record or by a Device record with a facility role. The profile must define the choice consistently.

The common model should cover at least the following facility classes.

### 8.1. Interrupt infrastructure

Interrupt facility descriptions may identify:

- interrupt controller instances and their hierarchy;
- supported interrupt classes and domains;
- routing or parent-controller relationships;
- processor affinity or target constraints;
- interrupt translation relationships;
- initial enablement or masking guarantees;
- required firmware or hypervisor mediation.

The description does not define a universal interrupt programming API. Architecture and platform bindings define register semantics, initialization sequence, vector conventions, and controller-specific behavior.

A record must distinguish controller presence from the kernel's authority to program it. If interrupt delivery is masked at entry, the exact scope and architecture-specific meaning must be specified by the binding.

### 8.2. Timers and clocks

Timer and clock facilities may describe:

- counter source and frequency;
- width and wrap behavior;
- monotonicity and stability guarantees;
- per-processor or system-wide scope;
- interrupt or event-delivery association;
- power-state and virtualization constraints;
- whether the source is readable, programmable, or firmware-mediated.

A frequency value must identify its units and validity. An unknown frequency must not be represented as zero or as a guessed nominal value.

The common model does not choose the kernel's clocksource or scheduler timer. It reports available sources and their guarantees.

### 8.3. DMA and IOMMU

DMA-related descriptions may identify:

- DMA-capable devices and engines;
- IOMMU instances and translation domains;
- device-to-IOMMU associations;
- address width and constraints;
- translation or bypass state;
- isolation guarantees and limitations;
- pre-established mappings and their ownership;
- coherency properties and required cache maintenance.

A CPU physical address must never be assumed to equal a device-visible DMA address. A producer must not claim DMA isolation merely because an IOMMU is present.

Mappings and domains are resources with explicit ownership and lifetime. If the kernel cannot safely modify or invalidate them at handoff, that restriction must be stated.

### 8.4. Power and reset

Power and reset facilities may describe domains, controllers, dependencies, supported operations, and current state where known.

The handoff must identify whether control is available to the kernel, remains with firmware or a hypervisor, or requires a platform-specific protocol. A device being powered on does not imply that the kernel may power-cycle it.

### 8.5. Console and early output

A console facility may identify an early output or input path, its device association, access method, resource references, and validity lifetime.

A console description is optional unless a conformance profile requires it. The kernel must not assume that firmware console services remain callable after handoff unless a binding explicitly guarantees them.

### 8.6. Storage, boot media, and network boot

The model may describe devices and facilities involved in loading the kernel or supplying boot artifacts. It must distinguish the device from the artifact already loaded into memory.

A boot device's presence does not imply that its firmware boot service remains available. If a loader retains access or control, that fact and its lifetime must be explicit.

### 8.7. Security and trusted hardware facilities

Security-related devices and facilities may be identified, including hardware roots of trust, secure monitors, cryptographic engines, and measurement interfaces.

Their presence is not proof that a boot chain is trusted or that a security operation succeeded. Evidence, measurements, and verification claims belong to the Security model and must be linked explicitly.

## 9. Dependencies and initialization ordering

A device may depend on another device or facility for power, clocks, reset, interconnect, interrupts, DMA translation, or other prerequisites.

Dependencies must be typed and directed. A dependency edge must state whether it is:

- a hard prerequisite for operation;
- a prerequisite only for a particular function;
- an ordering constraint;
- an optional association;
- a platform-managed dependency that the kernel cannot directly control.

The model may expose dependency groups or ordering constraints, but it must not require a single global initialization order. Cycles must be explicitly classified: a cycle that is invalid for a particular dependency type must be rejected; a valid coordinated dependency must carry a defined resolution contract.

A record may report that a device is already initialized. It must also state which aspects are initialized and whether the state is guaranteed to persist after handoff.

UBS does not prescribe driver probing, binding, deferred probing, or runtime dependency management.

## 10. Boot-criticality

A device or facility may be marked as relevant to a selected boot profile, for example:

- required to continue kernel initialization;
- required for a declared boot artifact or root storage path;
- required for early console or diagnostics;
- required only for a declared platform feature;
- optional;
- not required by the current profile.

Boot-criticality is contextual. A network controller may be critical for network boot but irrelevant after the kernel image and required artifacts have been loaded.

A criticality declaration must identify the condition and scope. It must not be interpreted as a generic security trust level.

If a required device or facility is absent, unavailable, or inconsistent with its required contract, the consumer must fail the affected profile requirement or use an explicitly permitted fallback. It must not silently assume the requirement is satisfied.

## 11. Native platform descriptions

### 11.1. Purpose

Native descriptions preserve information that is too detailed, platform-specific, or evolving to normalize fully in the common model. Examples include ACPI tables, Device Tree blobs, firmware-specific configuration data, and hypervisor-provided platform descriptions.

A native description is represented as a bounded external data object using the Handoff and Resource models. Its record must identify format, revision or compatibility information where available, address-space interpretation, extent, ownership, access, lifetime, and provenance.

### 11.2. Relationship to normalized records

Normalized UBS records provide common semantics for properties required by the selected profile. Native descriptions supplement them.

A native description must not silently override a normalized property. Where both describe the same property, the applicable binding must define the authoritative source and conflict behavior.

If the producer cannot reconcile a conflict, it must report the conflict or mark the affected property unknown. It must not choose a value silently.

### 11.3. ACPI

An ACPI payload may be supplied as native firmware data. UBS may additionally normalize selected properties such as device identity, topology, interrupt routing, or power relationships.

The existence of ACPI data does not require the kernel to use ACPI as its only platform interface. The kernel may consume normalized records, native ACPI, or both according to its supported profile.

### 11.4. Device Tree

A Device Tree blob may be supplied as native platform data. UBS may normalize selected nodes and properties into common records while preserving the original blob.

The common model must not require a tree-shaped device graph merely because the source format is a tree. Device Tree phandles and paths remain identifiers within the Device Tree namespace unless explicitly mapped to UBS record identities.

### 11.5. Other and virtual platform data

A custom loader, embedded platform, or hypervisor may provide a different native description. Such data must be identified through a namespaced format descriptor and must follow the same bounds, ownership, lifetime, and compatibility rules.

## 12. Discovery scope and completeness

A device inventory must declare its scope and completeness independently.

The model should support at least:

- **Complete within declared scope:** all devices in the stated scope are represented.
- **Partial:** known devices are represented, but others may be omitted.
- **Filtered:** records are intentionally limited by a declared filter or policy.
- **Unknown:** the producer cannot establish completeness.
- **Not performed:** no meaningful discovery was attempted.

Scope may be the entire guest-visible platform, a bus segment, a device class, a set of firmware-described devices, or a fixed embedded platform.

A complete inventory of one bus does not imply a complete inventory of the whole platform. A filtered list must identify the filter when that affects interpretation.

A consumer must not infer device absence from omission unless the relevant inventory is complete for the applicable scope.

## 13. Provenance and information quality

Device and facility properties may originate from hardware discovery, firmware, a preceding loader, a preceding kernel, a hypervisor, static platform data, or producer normalization.

Where relevant, records should distinguish:

- directly observed;
- declared by firmware;
- declared by hypervisor;
- inherited from an earlier boot stage;
- statically configured by platform profile;
- derived or normalized;
- unknown or inaccessible.

Provenance is not trust. A firmware assertion remains an input claim unless validated under the applicable security policy.

A producer should preserve contradictory source observations rather than inventing a single confident value. The record definition must specify how conflicting values are represented and whether they invalidate the record.

## 14. Boot-model independence

### 14.1. Firmware-mediated boot

A firmware-mediated producer may use ACPI, Device Tree, bus enumeration, or firmware protocols. It reports normalized facts and retains native data where needed. The kernel is not required to continue using boot services.

### 14.2. Native or custom loader

A custom loader may use static platform tables, direct hardware discovery, or a platform-specific configuration. UBS requires truthful completeness and provenance, not a particular discovery mechanism.

### 14.3. Chainloading

A chainloader must preserve inherited device ownership, reservations, configuration constraints, and native-data lifetimes. It must not claim that firmware-owned devices are kernel-controlled merely because it can describe them.

### 14.4. Kernel-to-kernel boot

A kernel preparing another kernel must describe the actual device state at the new handoff boundary. Devices may remain initialized, quiesced, assigned, or controlled by the preceding kernel or platform. The new kernel must not assume a reset or firmware reinitialization unless guaranteed.

### 14.5. Hypervisor and virtual machines

A guest inventory describes guest-visible virtual devices and facilities. It must not imply that a virtual device corresponds one-to-one with a physical host device.

The hypervisor may retain control over interrupts, DMA, power, clocks, and device lifecycle. Guest-visible authority and capabilities must be explicit. Host topology and identifiers must not leak into guest identity namespaces unless intentionally exposed.

### 14.6. Embedded and fixed-layout platforms

A fixed platform may provide a static set of device and facility records. Dynamic discovery is not required. The profile must still define the scope, completeness, resource semantics, and control authority.

### 14.7. Direct and minimal boot

A minimal handoff may contain only devices and facilities required by its profile. It must explicitly mark the inventory partial or scoped; the kernel must not interpret omission as platform-wide absence.

## 15. Validation

A consumer must validate device and platform records before using them for hardware access, interrupt setup, DMA, power control, or security decisions.

Validation should include:

1. **Identity:** handoff-local identities are unique; external identifiers have explicit namespaces.
2. **Record structure:** type, revision, extent, multiplicity, and criticality are valid.
3. **References:** every required target resolves and has a compatible record type.
4. **Topology:** relationship direction, cardinality, and cycle rules are respected.
5. **State consistency:** presence, configuration, operational state, availability, and authority are not conflated or contradictory.
6. **Inventory scope:** completeness claims are internally consistent and limited to their declared scope.
7. **Resources:** every resource reference resolves and satisfies ownership, access, address-space, sharing, and lifetime constraints.
8. **Dependencies:** required dependencies resolve and their constraints are satisfiable or explicitly platform-managed.
9. **Facilities:** interrupt, timer, DMA, IOMMU, power, reset, and console descriptions conform to the applicable binding.
10. **Native data:** payloads are bounded, correctly identified, and retained for their declared lifetime.
11. **Cross-model consistency:** processor, memory, resource, device, and security records do not make incompatible claims.
12. **Criticality:** unknown critical semantics cause rejection of the affected contract; unknown non-critical records may be skipped only when safe.

The consumer must not access a device solely because it appears in the inventory. It must establish that the relevant resource and authority contracts permit the intended operation.

## 16. Security considerations

Device descriptions are untrusted input. Incorrect or malicious metadata can cause unsafe MMIO, interrupt misconfiguration, DMA exposure, privilege-boundary violations, or denial of service.

The consumer must:

- bounds-check every record and native payload before access;
- validate address spaces and resource extents before mapping or programming hardware;
- never treat a device identifier or hardware address as a trusted pointer;
- verify ownership and access authority before touching a resource;
- distinguish CPU addresses from DMA addresses;
- validate IOMMU and DMA claims rather than inferring isolation from device presence;
- avoid programming firmware- or hypervisor-managed facilities without an explicit contract;
- validate interrupt routing and processor targets;
- treat incomplete inventories as incomplete for isolation and security policy;
- preserve the distinction between provenance and trust;
- avoid assuming that a device is safe because firmware initialized it;
- reject unknown critical semantics rather than guessing.

A producer must not claim a security property merely because a related device or facility is present. Security claims and evidence belong to the dedicated Security model.

## 17. Relationship to other UBS models

- The [Handoff Data Model](handoff-data-model.md) defines record identity, references, criticality, provenance, and snapshot consistency.
- The [Memory and Resource Model](memory-and-resource-model.md) defines resource extent, address spaces, ownership, access, sharing, lifetime, and reclamation.
- The [Processor and Execution Model](processor-and-execution-model.md) defines processor identity, topology, entry state, and secondary startup readiness.
- Architecture bindings define architecture-specific device access, interrupt semantics, address translation, coherency, and entry constraints.
- Platform bindings define bus-specific identifiers, controller behavior, native description interpretation, and platform-specific facilities.
- The Security model defines trust, verification, measurement, and policy; device presence is not security evidence.

The Device and Platform Model must not duplicate resource semantics or redefine processor state. Cross-model relationships must use typed references.

## 18. Proposed conformance profiles

The following profile categories are proposed; they are not final identifiers:

- **Minimal platform profile:** only mandatory platform facts and resources needed to enter the kernel.
- **Firmware-described profile:** normalized records plus one or more native firmware descriptions.
- **Enumerated platform profile:** declared device inventory with explicit discovery scope and completeness.
- **Embedded fixed-platform profile:** statically declared devices and facilities with fixed topology.
- **Virtual platform profile:** guest-visible devices and hypervisor-mediated facilities.
- **Multiprocessor platform profile:** device/facility associations and interrupt/timer relationships for multiple processors.
- **DMA-isolated profile:** explicit IOMMU/DMA domain and mapping guarantees required by the profile.

Profiles may combine compatible categories. A profile may add mandatory records and stronger guarantees but must not weaken common semantics.

## 19. Semantic decisions closed for CHP

The device and platform model is closed at the logical-semantic level as follows:

1. Device identity is handoff-local and namespaced. Hardware identifiers retain their source namespace and scope; names and enumeration order are not identities.
2. Device topology is a typed graph, not a universally assumed tree. Relationship direction and endpoint types are explicit. Topology relationships may describe cycles where the underlying platform topology requires them; dependency/initialization-order relationships MUST be acyclic unless a defined extension supplies another resolution model.
3. Presence, discovery completeness, configuration, operational state, availability, and authority remain independent.
4. A device description is not a resource grant. Assigned resources are referenced explicitly and their ownership/access/lifetime are governed by the resource model.
5. Platform facilities (timer, interrupt controller, console, DMA/IOMMU, power/reset, storage/network, and similar capabilities) are guaranteed only when their operational preconditions, authority, access, and lifetime are explicitly stated.
6. ACPI, Device Tree, hypervisor descriptions, and other native platform data remain typed opaque/native payloads with bounded locations and explicit address-space, access, ownership, and lifetime. They supplement normalized records and do not silently override conflicting mandatory facts.
7. Inventory completeness is scoped. Empty, unavailable, unknown, and not-discovered inventories remain distinguishable.
8. Device/platform discovery and full enumeration are optional in baseline CHP. A minimal conforming producer need not enumerate devices or expose optional platform facilities.

Exact numeric class identifiers, relationship tags, namespace registries, native-format identifiers, and binary payload layouts remain ABI or extension work.

## 20. Design summary

The UBS Device and Platform Model describes the platform as a typed graph of devices, facilities, resources, and relationships. It separates existence, discovery, configuration, operational state, availability, and authority; makes inventory completeness explicit; and preserves native platform descriptions without making them the sole source of truth.

This gives a kernel a portable, verifiable account of the environment at handoff while leaving bus enumeration, driver binding, device programming, and runtime management to architecture bindings, platform bindings, and the operating system itself.

## 21. Normative device and platform requirements

The mandatory CHP subset and cross-object invariants are defined in [CHP Mandatory Semantic Schema](chp-mandatory-semantic-schema.md). Device, facility, and native platform descriptions are optional in baseline CHP. When supplied:

- **UBS-DEV-001:** Device identity MUST be unique within the handoff; ambiguous hardware identifiers MUST include namespace/scope.
- **UBS-DEV-002:** Topology MUST use explicit typed relationships; consumers MUST NOT assume one universal tree or infer parentage from order.
- **UBS-DEV-003:** Presence, discovery completeness, configuration, operational state, availability, and authority MUST remain independent.
- **UBS-DEV-004:** Assigned/usable device resources MUST be referenced explicitly; a device description alone MUST NOT grant access.
- **UBS-DEV-005:** Sharing and conflicts MUST follow the resource model; contradictory exclusive assignments MUST be rejected.
- **UBS-DEV-006:** A facility is guaranteed only when required configuration, access, authority, and lifetime are established; discovery alone is insufficient.
- **UBS-DEV-007:** Observed, configured, operational, and guaranteed states MUST NOT be conflated.
- **UBS-DEV-008:** Dependencies/order MUST be explicit when relevant; undefined dependency cycles MUST be rejected.
- **UBS-DEV-009:** ACPI, Device Tree, hypervisor, and other native data MUST identify format, bounded extent, address space, access, ownership, and lifetime; it supplements normalized records.
- **UBS-DEV-010:** Conflict between native and normalized data on a mandatory property MUST be rejected unless a profile defines an unambiguous authority rule.
- **UBS-DEV-011:** Inventory scope/completeness MUST be stated; empty, unavailable, and undiscovered inventories MUST be distinguishable.
- **UBS-DEV-012:** Timer, interrupt controller, console, DMA/IOMMU, power/reset, or storage/network facilities MUST NOT be assumed absent an explicit guarantee.
