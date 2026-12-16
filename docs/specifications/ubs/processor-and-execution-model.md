# UBS Processor and Execution Model

**Status:** Normative semantic model for CHP-referenced concepts; binary ABI deferred
**Scope:** Processor inventory, topology, boot-processor identity, initial execution state, and secondary-processor readiness  
**Parent specification:** [Unified Boot Specification](../ubs.md)  
**Related documents:** [Handoff Data Model](handoff-data-model.md), [Memory and Resource Model](memory-and-resource-model.md)  
**Normative status:** Not frozen; this document defines logical semantics, not register-level entry rules or a binary ABI

## 1. Purpose

This document defines how a UBS producer describes the processors visible to the operating system at handoff and the execution conditions under which the kernel begins running.

It covers:

- identification of the processor executing the handoff;
- inventory and identity of other processors;
- processor topology and relationships;
- processor availability and startup state;
- execution state guaranteed at the handoff boundary;
- the distinction between processors already executing, quiescent, disabled, or awaiting an explicit startup protocol;
- the relationship between common processor records and architecture-specific entry bindings.

The model must work across firmware-mediated boot, custom loaders, chainloading, kernel-to-kernel boot, hypervisors, embedded systems, and platforms with fixed or dynamically discovered processor topology.

UBS describes the state that the consumer can rely on. It does not require every loader to discover every processor, start all processors, or use one universal secondary-processor startup mechanism.

## 2. Design principles

1. **One explicit boot processor.** The processor that receives control is identified unambiguously by the architecture binding and correlated with the common processor inventory whenever the platform can provide that correlation.
2. **Identity is not topology.** Hardware identifiers, logical indices, package/core/thread relationships, and operating-system CPU numbers are distinct concepts.
3. **Topology may be partial.** A producer reports the topology it can establish and declares completeness; it must not fabricate a symmetric or uniform topology.
4. **State is explicit.** Presence, enablement, operational availability, current execution, and startup readiness are separate properties.
5. **Common semantics, native mechanisms.** The common model describes processor state and guarantees. Architecture bindings define register state, interrupt masking, exception levels, privilege modes, hart identifiers, and startup mechanisms.
6. **No implicit startup promise.** Describing a processor does not imply that the kernel can start it or that it will respond to a particular mechanism.
7. **No assumptions about numbering.** Record order, firmware enumeration order, hardware IDs, and OS logical IDs must not be conflated.
8. **Snapshot consistency.** The inventory describes one coherent observation at handoff, while explicitly allowing dynamic state to change after transfer.
9. **Safe minimal conformance.** A small loader may describe only the boot processor and the guarantees required by its conformance profile.
10. **Extensible topology.** New processor classes and topology relationships can be added without changing the meaning of existing common fields.

## 3. Scope and terminology

- **Processor:** An independently schedulable hardware execution unit as defined by the applicable architecture binding. The exact granularity may differ between architectures.
- **Boot processor:** The processor executing the handoff entry path and transferring control to the kernel.
- **Secondary processor:** A processor in the inventory other than the boot processor.
- **Hardware identifier:** An architecture- or platform-defined identifier used to address or identify a processor.
- **Logical processor identity:** A stable identity within the handoff, independent of hardware enumeration order.
- **Topology:** Relationships among processors, such as package, cluster, die, core, thread, or locality domain.
- **Execution context:** The processor state relevant to entering the kernel, including privilege level, execution mode, address translation, interrupt state, and architecture-defined control state.
- **Startup protocol:** A platform- or architecture-defined mechanism by which a processor transitions from a non-running state into an execution context.
- **Producer:** The boot environment constructing the handoff.
- **Consumer:** The kernel receiving and validating the handoff.

The specification must avoid using “CPU” ambiguously where it could mean a package, a core, a hardware thread, or a logical operating-system processor.

## 4. Processor inventory

### 4.1. Processor records

Each processor known to the producer should be represented by a Processor record, subject to the selected conformance profile.

A processor record should identify:

- a handoff-local processor identity;
- processor class or execution-unit kind;
- architecture and compatible processor ISA profile where known;
- hardware identifier and its namespace;
- current operational and startup state;
- topology relationships, if known;
- capabilities relevant to the kernel's initial execution;
- any startup or control resource references required by the declared contract.

A record describes one processor instance. It must not combine several independently schedulable processors into one record merely because they share a core, cluster, or package.

### 4.2. Inventory completeness

The processor inventory must declare its completeness and scope. At minimum, it should distinguish:

- **complete:** all processors within the declared platform or guest scope are represented;
- **partial:** one or more processors or topology elements may be omitted;
- **unknown:** the producer cannot establish whether the inventory is exhaustive;
- **filtered:** processors have been intentionally excluded by platform policy or the selected profile.

A complete inventory must define what “all processors” means. It may mean all processors assigned to a guest, all processors currently enabled by firmware, or all processors in a platform-defined scope. These scopes are not interchangeable.

A consumer must not interpret an omitted processor as nonexistent or permanently disabled unless the inventory's completeness and scope make that conclusion valid.

### 4.3. Processor classes

The common model should permit at least these semantic classes where applicable:

- general-purpose application processor;
- efficiency or performance core, where the architecture exposes such a distinction;
- real-time or deterministic processor;
- management or service processor;
- auxiliary processor with a platform-defined role;
- virtual processor presented by a hypervisor;
- other namespaced processor classes.

The common core should not require a particular heterogeneous-core taxonomy. Platform- or architecture-specific records may provide additional details.

A processor that is not available for general kernel scheduling may still be relevant to platform description. Its class and availability must make that distinction explicit.

## 5. Processor identity

### 5.1. Handoff-local identity

Every Processor record must have an identity unique within the handoff. This identity is used for cross-record references and must remain stable for the lifetime of the handoff.

It must not be derived from record order. It need not remain stable across boots.

### 5.2. Hardware identifiers

A hardware identifier must always be paired with an identifier namespace or architecture binding. An unqualified integer is insufficient because different architectures and platforms use different identifier spaces and scopes.

The model must distinguish at least:

- handoff-local identity;
- architecture-defined hardware ID;
- platform-defined processor ID;
- optional firmware enumeration index;
- optional OS logical index, if the producer has a reason to provide one.

The producer must not assume these values are interchangeable.

Hardware IDs may be sparse, non-zero-based, or wider than a conventional integer used by a particular firmware interface. Consumers must not use a hardware ID as an array index unless the relevant binding explicitly guarantees that interpretation.

### 5.3. Identity stability and reuse

A hardware identifier identifies a processor according to its namespace's rules. If the platform can hot-remove and later reuse identifiers, the handoff describes the identity at the snapshot boundary only.

A consumer must not assume that a hardware identifier is globally unique across machines, guests, boots, or time.

### 5.4. Boot processor correlation

Exactly one processor must be identified as the boot processor for a normal single-entry handoff. The architecture binding defines how the running processor is identified at entry.

Where a common Processor record exists for that processor, the handoff root or a defined reference must correlate the boot entry context with that record.

If the architecture or minimal profile cannot provide a reliable inventory record, the binding must still define the boot processor identity sufficiently for the kernel to validate the entry context. It must not invent a hardware ID.

Multi-entry or multi-processor handoff is outside the initial common model unless a future profile explicitly defines synchronization and root ownership semantics.

## 6. Processor topology

### 6.1. Topology as relationships

Topology must be represented as explicit relationships, not inferred from adjacent records or arithmetic on hardware IDs.

The model should support relationships such as:

- package or socket membership;
- die or chiplet membership;
- cluster membership;
- core membership;
- hardware-thread or sibling relationships;
- cache-sharing domains;
- NUMA or memory-locality domains;
- architecture-specific execution clusters.

Not all relationships apply to every architecture. A producer reports only relationships it can establish.

### 6.2. Hierarchy is not universal

The common model must not require every system to fit a fixed package → die → cluster → core → thread tree. Some architectures expose flat processor identifiers, asymmetric clusters, chiplet arrangements, or topology that does not map cleanly to that hierarchy.

The logical model should therefore support typed topology domains and typed membership/relationship edges. A platform may provide a hierarchical view as a convenience, but the common semantics must not depend on it.

### 6.3. Topology completeness

Each topology description must declare whether it is complete for its stated scope. Unknown topology is not equivalent to a single shared domain.

A consumer may use partial topology for optimization only where the relevant relationship is known. It must not make correctness or isolation decisions based on inferred relationships.

### 6.4. Cache and locality topology

Cache-sharing and memory-locality relationships are useful but distinct from execution topology. They should be expressed through separate typed domains or references.

The processor model may reference NUMA or locality domains described by the memory/resource model or a future platform topology document. It must not duplicate memory ranges or redefine their ownership.

### 6.5. Heterogeneous processors

The model must permit processors with different capabilities, performance classes, ISA extensions, or operational roles.

A system-wide capability summary must not imply that every processor supports every listed feature. Per-processor capabilities remain authoritative for processor-specific scheduling and execution decisions.

A consumer must validate that code it schedules on a processor is compatible with that processor's capabilities. The model does not define the kernel's scheduling policy.

## 7. Processor state and availability

### 7.1. Independent state dimensions

A single “enabled” boolean is insufficient. The model must distinguish at least:

- **presence:** whether the processor is known to exist in the declared inventory scope;
- **platform enablement:** whether platform policy or firmware has enabled it;
- **operational availability:** whether the kernel is permitted to use it;
- **execution state:** whether it is currently executing, halted, parked, or in another defined state;
- **startup readiness:** whether a defined startup protocol can be used by the consumer;
- **ownership/control:** whether the kernel, firmware, hypervisor, or another authority controls its startup and execution.

These properties may be represented as separate fields or a defined state machine, but their semantics must remain independent.

### 7.2. Proposed execution states

The common vocabulary should support semantic states equivalent to:

- **Running:** executing instructions at the handoff boundary or during the defined observation.
- **Waiting:** not executing kernel work and waiting in a defined state or protocol.
- **Parked:** held in a platform-defined quiescent state, with a documented transition requirement.
- **Halted:** stopped in an architecture-defined or platform-defined halted state.
- **Disabled:** not enabled for execution under the current platform configuration.
- **Unavailable:** known but not usable by the consumer under the current contract.
- **Unknown:** producer cannot establish the current state.

The final ABI may encode these states differently. The producer must not report “Waiting” unless it can describe the wait condition or the applicable binding defines it precisely.

### 7.3. Availability states

Operational availability should be represented separately from execution state. A processor may be running firmware code but not available to the kernel, or halted but available for the kernel to start through a defined protocol.

A processor may be:

- available for kernel use immediately;
- available after a specified startup operation;
- reserved for platform or service use;
- unavailable under current policy;
- of unknown availability.

Availability must not be inferred from presence or from a processor's hardware ID.

### 7.4. Dynamic changes

The handoff inventory is a snapshot. Processor state may change after handoff due to platform events, hot-plug, power management, or hypervisor policy.

The producer must identify whether a state is a guaranteed handoff condition, a best-effort observation, or a capability/possibility. A consumer must not treat a transient observation as a permanent guarantee.

Dynamic processor management after handoff belongs to kernel/platform runtime interfaces, not to the immutable handoff itself.

## 8. Initial execution context

### 8.1. Common execution guarantees

The common model defines which categories of execution state must be documented. It does not prescribe the actual register values.

For the boot processor, the architecture binding must define at least:

- current execution mode and privilege level;
- endianness where it can vary;
- address translation state and the address space in which the entry point executes;
- relevant memory protection state;
- interrupt and exception delivery state;
- stack pointer validity and alignment requirements;
- required processor control state;
- cache and coherency guarantees relevant to instruction and data access;
- floating-point/vector state guarantees or restrictions;
- the location and interpretation of the handoff root;
- any required transition restrictions or preserved state.

The binding must state whether a property is guaranteed, required to be established by the kernel, unspecified, or not applicable.

### 8.2. No universal register snapshot

The common Processor record must not attempt to serialize every CPU register. Register-level state is architecture-specific, may contain sensitive or volatile implementation details, and is not a portable boot contract.

Architecture bindings define only the minimum state needed for safe entry and any optional state that a profile explicitly requires.

If a producer supplies an optional register-state payload, it must be namespaced, versioned, bounded, and explicitly marked as supplemental. A portable consumer may ignore it only when it is non-critical.

### 8.3. Stack and entry resources

The boot processor's active stack is a resource and must be described by the architecture binding or resource model where its extent and ownership are relevant.

The binding must define whether the kernel may continue using the incoming stack, must switch stacks immediately, or may do either. If the incoming stack has a limited lifetime, the relevant resource record must define its reclamation condition.

The entry point and handoff root must be accessible under the documented translation and privilege state. A producer must not assume that a physical address is directly dereferenceable as a virtual pointer.

### 8.4. Interrupts and exceptions

The binding must specify the initial interrupt/exception delivery state and any vectors, trap tables, or exception-level configuration that the kernel must establish before enabling delivery.

“Interrupts disabled” must be defined precisely for the architecture and relevant interrupt classes. Masking one class must not be described as a universal guarantee that no asynchronous event can occur.

The common model does not define interrupt-controller programming or routing; those belong to the platform/facility model.

### 8.5. Memory ordering and coherency

The binding must define the required instruction/data visibility and cache-maintenance guarantees for the handoff. It must state whether the producer has made the handoff data and loaded kernel image visible to the boot processor and, where relevant, other processors.

A consumer must not assume that cache coherency or memory ordering is identical across architectures. The kernel may need architecture-specific barriers or cache maintenance before relying on data written by another processor or device.

### 8.6. Floating-point and vector state

The binding must state whether floating-point, SIMD, and vector facilities are enabled, disabled, trapped, or otherwise constrained at entry. It must also define whether their register contents are unspecified.

The kernel must not rely on incoming floating-point or vector register contents unless a specific binding guarantees them. A minimal producer should be allowed to leave these facilities disabled if the binding defines that state and the kernel can enable them safely.

## 9. Secondary-processor startup model

### 9.1. Startup is not universal

Different systems start secondary processors through different mechanisms: firmware calls, platform mailboxes, interrupt-controller protocols, hypervisor interfaces, architecture-defined spin tables, or processors that are already running.

UBS must not define one universal “start CPU” operation in the common core.

Instead, the handoff describes each processor's readiness and identifies the startup contract or facility that applies. The architecture/platform binding defines the actual mechanism, ordering, required resources, and failure behavior.

### 9.2. Startup readiness classes

The common model should support at least:

- **Already running:** the processor is executing and its execution context is described by the applicable contract.
- **Kernel-startable:** the kernel may initiate startup using a referenced, documented mechanism.
- **Platform-startable:** startup is controlled by firmware, a hypervisor, or another platform authority; the kernel must use the declared interface.
- **Externally managed:** the processor's state is managed outside the kernel and no direct startup permission is granted.
- **Not startable:** the processor cannot be started under the current handoff contract.
- **Unknown:** producer cannot establish startup readiness.

A processor may be halted yet kernel-startable, or waiting yet platform-startable. Startup readiness must not be inferred from execution state.

### 9.3. Startup contract reference

If the kernel is expected or permitted to start a secondary processor, the handoff must identify the applicable startup contract. This may be an architecture binding rule, a platform facility record, a hypervisor interface, or a namespaced extension.

The contract must define:

- which processor identities it applies to;
- the required startup state;
- the mechanism and authority allowed to invoke it;
- the required entry address and argument semantics;
- the required stack and handoff context;
- synchronization and memory-ordering requirements;
- how the target processor identifies itself;
- success, timeout, and failure semantics;
- whether startup is repeatable and whether a processor may be stopped again.

A bare hardware ID or mailbox address is not a complete startup contract.

### 9.4. Secondary entry context

The startup contract must define the state in which a secondary processor enters the kernel. It may differ from the boot processor's initial context.

The common model should identify whether the secondary processor receives:

- the same handoff root or a processor-specific context;
- a defined entry point;
- a processor identity or startup token;
- a stack or stack-allocation requirement;
- an architecture-specific argument convention.

These are semantic requirements. Actual register assignments and wake-up sequences belong to architecture/platform bindings.

### 9.5. Already-running secondary processors

Some environments may start several processors before transferring control. In that case, the producer must describe which processors are executing, their entry contexts, and how they are synchronized with the boot processor.

A profile that permits multiple processors to enter before kernel initialization must define a synchronization protocol and ownership of the handoff root. Without such a profile, the common contract assumes one boot processor enters the kernel and secondary processors do not independently execute kernel entry code.

### 9.6. Startup failure and partial systems

A processor that fails to start must not invalidate the entire handoff unless the selected profile requires that processor. The kernel may continue with the available processor set when the contract permits it.

The producer must not claim that a processor is guaranteed to start merely because a startup mechanism exists. It should distinguish a permitted attempt from a guaranteed transition.

## 10. Processor capabilities

### 10.1. Capability scope

Capabilities may be global, per-processor, or shared by a defined processor domain. The record must identify the scope.

A global capability summary is valid only when its semantics are explicit, such as “supported by every processor in this declared set” or “supported by at least one processor”. An unqualified global feature bitmap is ambiguous and must not be used.

### 10.2. Common capabilities

The common model may define architecture-neutral capability concepts where useful, but ISA features and control registers remain architecture-specific.

Examples of relevant capability categories include:

- instruction-set extensions;
- atomic-operation support;
- address translation capabilities;
- physical address width;
- virtualization support;
- cryptographic acceleration;
- floating-point and vector extensions;
- hardware memory protection;
- performance and power-management features.

The architecture binding defines feature identifiers and the exact meaning of each capability.

### 10.3. Heterogeneous feature sets

Where processors differ, capabilities must be reported per processor or per explicitly identified homogeneous domain.

A consumer must not schedule code requiring a feature on a processor that does not advertise it. A feature being present on the boot processor does not imply it exists on all secondary processors.

## 11. Relationship to memory and resources

Processor records may reference resources such as:

- per-processor stacks;
- startup mailboxes;
- interrupt-controller resources;
- processor-local timers;
- cache or coherency domains;
- power-control facilities;
- per-processor data areas.

These references must use the Resource model and must not duplicate resource ownership, access, or lifetime semantics.

A processor's existence does not imply that its startup resources are available to the kernel. A startup resource may remain platform-managed or require an explicit protocol.

Memory locality and NUMA associations should reference memory/topology domains rather than embedding an independent memory map in each Processor record.

## 12. Boot-model independence

### 12.1. Firmware-mediated boot

Firmware may enumerate processors and may leave secondary processors in platform-defined states. The producer normalizes processor identity and state into the common model while preserving architecture- or firmware-specific startup details in the applicable binding.

Firmware enumeration indices must not become universal processor identities.

### 12.2. Native or custom bootloader

A custom loader may use hardware discovery, static platform tables, or a fixed processor configuration. It reports only the identities, topology, and startup guarantees it can establish.

UBS does not require a custom loader to implement firmware CPU services.

### 12.3. Chainloading

A chainloader must preserve inherited processor constraints and startup ownership. It must not claim that secondary processors are available to the kernel if an earlier stage or firmware retains control.

### 12.4. Kernel-to-kernel or kexec-style boot

A kernel preparing another kernel may inherit processors in unusual states, including processors held in a rendezvous, parked, or platform-specific transition state.

The new handoff must describe the actual state and startup authority at the new boundary. It must not assume a cold reset or firmware initialization.

### 12.5. Hypervisor and virtual-machine boot

A hypervisor may expose virtual processors with guest-visible identifiers and topology. These identifiers are scoped to the guest and must not be represented as host hardware IDs.

A guest processor may be scheduled by the hypervisor rather than continuously executing on a dedicated physical core. The model must not imply physical-core exclusivity unless the hypervisor explicitly guarantees it.

Startup and hotplug operations may be hypervisor-mediated. Their contract must identify the relevant facility and authority.

### 12.6. Embedded and fixed-topology systems

A fixed-topology embedded system may describe a single processor or a small statically known set. It need not implement dynamic enumeration or a general-purpose topology discovery algorithm.

A single-processor system still uses the same boot-processor semantics. It simply has no secondary processor startup requirements.

### 12.7. Direct boot and minimal environments

A minimal producer may provide only the boot processor identity and mandatory execution guarantees required by the selected profile. It must declare the inventory scope and completeness accurately.

A consumer must not infer that the machine is single-processor merely because only one Processor record is supplied under a partial or unknown inventory.

## 13. Validation and error handling

A consumer must validate processor information before using it for scheduling, startup, or architecture initialization.

Validation should include:

1. **Identity validation:** handoff-local identities are unique; hardware identifiers have valid namespaces and are not ambiguously reused.
2. **Boot processor validation:** exactly one boot processor is identified for the single-entry profile and it correlates with the architecture entry context.
3. **Inventory validation:** record multiplicity, scope, completeness, and processor classes are valid.
4. **Topology validation:** all references resolve; relationships are type-compatible; contradictory cycles or impossible memberships are rejected where the topology type forbids them.
5. **State validation:** presence, availability, execution state, and startup readiness are not conflated or contradictory.
6. **Execution validation:** the architecture binding's mandatory entry guarantees are satisfied.
7. **Startup validation:** every claimed startup path resolves to a supported contract and required resources.
8. **Capability validation:** capability scope is explicit and feature identifiers are valid for the declared architecture.
9. **Resource validation:** referenced stacks, mailboxes, timers, and control resources satisfy the Memory and Resource Model.

Unknown non-critical topology or capability extensions may be ignored. Unknown critical startup or execution semantics must cause the consumer to reject the affected contract rather than guess.

The consumer must not start a processor using an undocumented mechanism, assume an unknown processor is disabled, or use an incomplete topology as a basis for security isolation.

## 14. Conformance profiles

Conformance profiles should define the minimum processor guarantees required for a class of systems. Profiles may include:

- **Single-processor profile:** one boot processor; no secondary startup contract required.
- **Static multiprocessor profile:** a fixed processor inventory and platform-defined startup semantics.
- **Dynamic multiprocessor profile:** processor inventory and availability may change under a defined runtime/platform contract.
- **Virtual processor profile:** guest-visible processor identity, topology, and hypervisor-mediated startup.
- **Heterogeneous processor profile:** per-processor capabilities and typed performance/efficiency domains.
- **Minimal embedded profile:** limited but explicit boot-processor information and fixed topology.

These are proposed profile categories, not final identifiers. A profile may combine categories where their guarantees are compatible.

Profiles may add mandatory information but must not weaken the common semantics. A consumer must be able to determine whether it supports the declared profile.

## 15. Security considerations

Processor metadata influences code execution, interrupt handling, scheduling, and isolation. It must be treated as untrusted input.

The consumer must:

- validate all processor identities and references;
- avoid using hardware IDs as unchecked array indices;
- verify the boot processor against the architecture entry contract;
- not assume all processors share the boot processor's ISA capabilities;
- not start processors through untrusted or undocumented resources;
- distinguish guest-visible processors from host processors;
- validate startup arguments, stacks, and entry addresses;
- establish required synchronization and memory ordering;
- avoid making security decisions from incomplete topology;
- treat firmware and hypervisor claims as input subject to the selected trust model.

A malicious or defective producer could omit processors, duplicate IDs, claim unsupported capabilities, or direct startup to an unsafe entry point. The consumer must validate all claims before relying on them.

## 16. Relationship to other UBS documents

- The [Handoff Data Model](handoff-data-model.md) defines record identity, references, criticality, provenance, and snapshot consistency.
- The [Memory and Resource Model](memory-and-resource-model.md) defines stack and startup-resource ownership, access, and lifetime.
- Architecture bindings define exact processor IDs, entry modes, register state, interrupt state, translation, cache, and secondary startup mechanics.
- Device and platform models define interrupt controllers, timers, power facilities, and other processor-associated hardware.
- Security definitions describe trust evidence and policy; a processor capability declaration is not proof of trust.

No architecture binding may silently change the common meaning of boot processor, availability, startup readiness, or inventory completeness.

## 17. Semantic decisions closed for CHP

The processor model is closed at the logical-semantic level as follows:

1. The executing boot processor is mandatory and is identified by an opaque architecture/platform-defined hardware identity namespace and value. It is not identified by a dense inventory index.
2. A complete processor inventory and processor topology are optional. Any supplied inventory MUST declare its scope and completeness; omission MUST NOT imply that no other processors exist.
3. Processor presence, discovery, online/running state, availability, capability, and startup readiness are independent dimensions.
4. The initial execution contract describes only the processor that enters the canonical CHP consumer. It does not require a universal register snapshot.
5. Secondary-processor startup is outside baseline CHP. It may be advertised only through a separately selected, versioned capability/profile that defines the mechanism, entry state, resources, ownership, synchronization, and failure behavior.
6. Architecture-specific processor identifiers and execution state are defined by the applicable architecture binding. A producer MUST NOT substitute firmware enumeration order for the executing processor identity.
7. Optional processor and topology records MUST NOT weaken or replace the mandatory boot-processor identity or the architecture entry profile.

Exact field encodings, identifier widths, numeric capability tags, register assignments, and secondary-startup wire structures remain ABI or extension work.

## 18. Design summary

The UBS Processor and Execution Model separates processor identity, topology, availability, execution state, startup readiness, and initial execution context.

The common contract tells the kernel what processors are known, which processor entered the kernel, what state is guaranteed, and what startup options are contractually available. Architecture and platform bindings define how those guarantees are implemented.

This separation allows one UBS consumer model to work across different processor architectures, firmware environments, bootloaders, hypervisors, and operating-system startup strategies without pretending that their low-level mechanisms are identical.

## 19. Normative CHP processor and entry requirements

The mandatory boot-processor and entry schemas are defined in [CHP Mandatory Semantic Schema](chp-mandatory-semantic-schema.md).

- **UBS-CPU-001:** Every CHP handoff MUST identify exactly one boot processor executing the CHP consumer entry.
- **UBS-CPU-002:** Its identifier MUST use an architecture-defined namespace/scope and MUST NOT be assumed to be a dense logical index.
- **UBS-CPU-003:** If an inventory is supplied, exactly one entry MUST match the boot identity; a full processor inventory is not mandatory in baseline CHP.
- **UBS-CPU-004:** Actual entry state MUST satisfy the selected architecture profile; descriptive processor data cannot substitute for the machine-state transition.
- **UBS-CPU-005:** Presence, enablement, availability, execution state, startup readiness, and ownership MUST remain independent dimensions.
- **UBS-CPU-006:** Presence MUST NOT imply startability. Secondary startup requires a defined startup contract or an unknown/unavailable state.
- **UBS-CPU-007:** A partial inventory MUST NOT be interpreted as exhaustive; omitted processors are not thereby absent or disabled.
- **UBS-CPU-008:** Topology MUST use explicit identities and relationship types; universal package/core/thread hierarchy MUST NOT be inferred.
- **UBS-CPU-009:** Heterogeneous capabilities MUST be scoped to the processor/class where observed and MUST NOT be generalized to all processors.
- **UBS-CPU-010:** No universal register snapshot is implied; initial state is defined by the architecture binding.
- **UBS-CPU-011:** If secondary processors are advertised as kernel-startable, startup mechanism, entry state, resources, ownership, and failure semantics MUST be specified.
