# Unified Boot Specification (UBS)

**Status:** Draft specification architecture; semantic models and Core Handoff Profile are not yet a frozen binary ABI  
**Scope:** Loader-to-kernel handoff contract  
**Intended consumer:** Auren and other kernels that choose to implement UBS

## 1. Purpose

The Unified Boot Specification defines a stable, implementation-independent contract between a boot environment and an operating-system kernel. Its purpose is to make the kernel independent of the bootloader, firmware interface, platform discovery mechanism, and the particular route by which control reaches the kernel.

UBS specifies the information and guarantees that must exist at the handoff boundary. It does not prescribe how a bootloader obtains that information, how it loads an image, or how a kernel implements its subsystems.

A UBS-compliant boot environment may be based on firmware, a boot manager, a hypervisor, a chain of loaders, or a purpose-built platform startup environment. These differences must not leak into the common kernel-facing contract.

UBS is intended to be usable beyond Veldan OS. Auren is an initial consumer, not the definition of the standard.

The component that produces the UBS handoff need not be the upstream bootloader. A native loader, UEFI application/kernel stub, second-stage loader, hypervisor entry stage, or kernel-linked early entry shim may act as the producer. A kernel-linked shim must run under the source protocol before the canonical UBS consumer entry and must establish the selected architecture entry contract; ordinary post-entry kernel code cannot retroactively repair the source entry state.

## 2. Design goals

UBS is guided by the following goals:

- **Boot-environment independence.** The kernel must not need to identify or call the bootloader that transferred control to it.
- **Firmware independence.** Firmware-specific services and native discovery formats must not be mandatory kernel interfaces after handoff.
- **Architecture separation.** Common boot information must have the same meaning across processor architectures. Only the minimum entry and processor-state contract may be architecture-specific.
- **Explicit guarantees.** A property is guaranteed only when the specification says so and the handoff reports it. The kernel must not infer unreported capabilities.
- **Resource clarity.** Address spaces, resource ownership, access rights, and data lifetimes must be unambiguous.
- **Extensibility.** New information must be addable without silently changing the meaning of existing information.
- **Validation.** The receiver must be able to establish whether the handoff is structurally valid and whether required information is present.
- **Minimality.** The boot environment provides a description of the initial system state; it does not become a general-purpose hardware-management layer.

## 3. Scope and non-goals

UBS covers the boundary between the boot environment and the kernel. It describes:

- the identity and compatibility of the handoff contract;
- the initial execution state and entry requirements;
- physical memory and reserved resources;
- processor presence, topology, and initial state;
- devices and platform resources known at handoff;
- boot images, modules, and other supplied artifacts;
- optional firmware-native information;
- security and boot-integrity evidence;
- the lifetime and ownership of handoff data;
- extension and compatibility rules;
- conformance expectations for producers and consumers.

UBS does **not** define:

- a bootloader implementation, boot menu, image-loading algorithm, or disk format;
- a universal executable or kernel image format;
- a runtime driver API or a replacement for device drivers;
- a universal interrupt, timer, power-management, or device-control API;
- the kernel's memory manager, scheduler, virtual filesystem, or service architecture;
- a requirement that every device be initialized by the boot environment;
- a requirement that all processor architectures enter the kernel in an identical hardware mode.

Runtime hardware operation belongs to the kernel's own platform and driver architecture. UBS supplies initial facts and constraints needed to establish that architecture.

## 4. Conceptual architecture

UBS has a common contract and architecture-specific bindings.

### 4.1. Common contract

The common contract defines the meaning of boot information independently of processor instruction set and firmware. It covers system identity, memory resources, boot artifacts, processor inventory, device descriptions, security evidence, and data lifetime.

The common contract must not contain assumptions that are true only for one processor family or one firmware implementation.

### 4.2. Architecture binding

An architecture binding defines the minimum processor-specific conditions required to enter a kernel using UBS. It describes the execution privilege or exception level, register-based handoff convention, stack requirements, address-translation state, cache and coherency expectations, interrupt state, and other architecture-defined preconditions.

The initial architecture-binding design for [x86_64, AArch64, and RISC-V64](ubs/architecture-bindings.md) defines the semantic entry contracts and identifies the register-level and platform-specific details that remain deferred to later ABI supplements.

A binding must state which conditions are guaranteed, which are merely reported, and which remain the kernel's responsibility. It must not imply that all architectures share the same execution mode or translation configuration.

Architecture bindings are deliberately narrow. They describe the mechanics and initial processor state at the entry boundary; they do not redefine the semantics of common UBS data.

### 4.3. Platform information

Platform-specific facts that cannot be represented in the common model may be supplied as explicitly identified supplemental information. Such information must not be required for the kernel to interpret the common contract, and its absence must not invalidate an otherwise conforming handoff unless a selected conformance requirement explicitly makes it mandatory.

## 5. Handoff model

A UBS handoff represents a consistent snapshot of the information that the boot environment makes available to the kernel at the moment control is transferred.

The producer is responsible for preparing and validating the handoff before transfer. The consumer is responsible for validating the received information before relying on it.

The handoff must identify its contract revision and the extent of the data it contains. Its internal organization must permit the consumer to distinguish mandatory information from optional information and to safely skip information it does not understand.

The handoff is descriptive, not an ongoing service channel. Once control has been transferred, the kernel must not need to call back into the bootloader to obtain ordinary system information or to complete basic initialization.

The handoff data must remain readable for the lifetime promised by the producer. The kernel may preserve, copy, or normalize the information into its own internal representation. It must not assume that the original handoff storage can be reclaimed until its lifetime has explicitly ended.

## 6. System description

The handoff should provide a platform-neutral description of the system as it is presented to the kernel. This includes the platform identity where known, relevant system characteristics, the selected boot context, and the capabilities or limitations that affect early initialization.

Unknown information must be represented as unknown or unavailable rather than filled with guessed values. The producer should distinguish information that is absent, unsupported, inaccessible, or intentionally withheld where that distinction is meaningful.

The description is not intended to be a complete inventory of every hardware feature. It is the set of facts needed to interpret the initial environment and safely begin kernel initialization.

## 7. Memory model

Memory information is a core requirement of UBS. The kernel must receive a normalized description of physical memory and the regions that are unavailable, reserved, occupied, or subject to special constraints.

The memory description must distinguish at least the following conceptual cases:

- memory that may be managed as general-purpose physical memory;
- memory occupied by the kernel image or other boot artifacts;
- memory occupied by handoff data;
- memory reserved by the platform or firmware;
- memory-mapped device regions;
- memory with special persistence, reliability, or access properties;
- memory that is unusable or known to be defective.

A memory region's purpose, attributes, ownership, and lifetime are separate properties. A region must not be treated as generally available merely because it is RAM. The description must make clear whether the kernel may reclaim a region immediately, only after consuming specified information, or never during normal operation.

The model must account for physical address ranges and must not conflate physical addresses with virtual addresses, offsets within the handoff data, or device-visible addresses. Address-width and addressability constraints must be explicit.

Where memory has cacheability, access, execution, encryption, persistence, NUMA, or device-access restrictions relevant to safe use, those restrictions should be represented. The common model must allow such attributes without requiring every platform to support every attribute.

Overlapping regions must have defined semantics. A producer must not emit contradictory descriptions that leave ownership or permitted use ambiguous. The consumer must validate ranges, boundaries, and consistency before using them.

## 8. Processor inventory and initial processor state

UBS must provide enough processor information for the kernel to understand which processing units exist and which are available for kernel use. Where known, the description should include topology and relationships such as packages, cores, hardware threads, cache domains, and locality domains.

Processor presence and processor readiness are different facts. The handoff must not imply that every reported processor is already executing kernel code or is immediately usable.

The architecture binding defines the state of the processor that enters the kernel. The common processor description reports the other processing units and any known startup constraints.

The contract must leave room for systems in which secondary processors are already running, are held in a platform-defined waiting state, or require kernel-controlled startup. It must describe relevant facts without prescribing one universal secondary-processor startup mechanism. After handoff, the kernel must be able to continue processor management without depending on bootloader services.

## 9. Device and platform-resource description

UBS should provide a normalized description of devices and the relationships between them. A graph-oriented model is preferred conceptually because real systems contain buses, bridges, parent-child relationships, shared resources, and dependencies that cannot always be represented accurately as a flat list.

A device description may include its identity, class, location in the device hierarchy, resource assignments, capabilities, operational state, and constraints relevant to the kernel.

Resources may include memory-mapped regions, I/O resources, interrupt resources, DMA constraints, address-translation relationships, and other platform-defined allocations. The description must distinguish a resource's existence from permission to use it and from the device being initialized or operational.

The boot environment is not required to enumerate every device or to initialize devices on behalf of the kernel. It must accurately describe the resources and devices it does report, and it should communicate the completeness and provenance of the information where those affect interpretation.

UBS does not standardize device-driver behavior. Device-specific initialization, discovery beyond the supplied information, runtime power management, interrupt handling, and normal device operation remain responsibilities of the kernel and its drivers.

## 10. Interrupt, timer, and platform facilities

The handoff should describe the interrupt and timing facilities that are relevant to early kernel startup. It may identify available controllers, timer sources, routing information, addressable resources, and constraints needed to establish the kernel's own interrupt and timekeeping subsystems.

The information is descriptive. UBS does not prescribe a universal interrupt-controller programming interface, timer API, or runtime event-delivery mechanism.

A producer must distinguish between a facility that is present, one that has been configured into a usable initial state, and one that is merely discoverable. Any assumptions about interrupt masking, pending state, routing, or timer state at entry belong in the applicable architecture or platform binding.

## 11. Boot artifacts and supplied data

The boot environment may provide the kernel with additional artifacts required or useful during early initialization. These may include an initial filesystem image, system configuration, auxiliary modules, firmware payloads, diagnostic data, or other explicitly identified objects.

Each artifact must be described sufficiently for the kernel to identify its purpose, locate its contents, determine its size, understand its ownership and lifetime, and establish any integrity information that is provided.

The contract must distinguish artifacts required for the selected boot environment from optional artifacts. Names and descriptive metadata must not be treated as proof of authenticity.

The kernel must be able to ignore optional artifact types it does not recognize. It must not silently ignore an artifact explicitly declared essential to the selected boot contract.

## 12. Firmware-native information

A boot environment may provide original platform description data, such as firmware tables or hardware-description documents, when normalization into the common UBS model would lose relevant information.

Such data is supplemental and opaque to the common contract. It must be identified by format and accompanied by clear size, location, ownership, and lifetime information.

The presence of native data must not make a particular firmware interface mandatory. A kernel that relies on a native format is choosing an additional platform-specific dependency; that dependency is outside the portable core of UBS.

Where the producer can normalize a fact into the common model, the normalized representation should be preferred for common kernel operation. Native data may supplement it, but must not silently contradict it.

## 13. Security and boot integrity

UBS must distinguish reported boot status from verifiable evidence of trust. A simple assertion that an image is trusted is not, by itself, proof that the kernel can rely on.

The handoff may carry information about image verification, measured boot, the chain of components involved in loading, the identity of trust authorities, cryptographic measurements, and available hardware-backed evidence.

Security information must identify what was measured or verified, by which authority or mechanism, and the scope of the claim. Missing evidence must not be interpreted as successful verification.

The kernel's trust policy remains a kernel or system policy decision. UBS transports evidence and context; it does not define a complete secure-boot policy or make an untrusted boot environment trustworthy merely by using the UBS format.

Sensitive material must not be exposed through the handoff without an explicit security requirement and a defined protection model. In particular, the specification must distinguish public verification material and measurements from secret key material.

## 14. Ownership, mutability, and lifetime

Every handoff resource must have an unambiguous ownership and lifetime contract.

The model must distinguish resources that remain controlled by the boot environment, resources shared under explicit rules, and resources whose ownership has been transferred to the kernel. It must also describe whether the kernel may modify a resource, whether it may reclaim it, and what event or condition ends its required lifetime.

Handoff metadata should be treated as immutable after transfer unless a specific part of the contract explicitly defines otherwise. A producer must not continue modifying data while the kernel is validating or consuming it.

The kernel must not reclaim memory merely because it has finished parsing one structure if other handoff records, modules, or referenced data still depend on that memory. Reclamation must follow the lifetime rules of each resource.

## 15. Compatibility and extensibility

UBS must support independent evolution of producers and consumers.

The specification must define a compatibility policy that distinguishes incompatible changes to the core contract from compatible additions. A consumer must be able to determine whether it understands the contract revision and whether all mandatory requirements are satisfied.

Optional information unknown to a consumer should be safely ignorable. Information declared mandatory for correct interpretation must cause the consumer to reject the handoff when it cannot be understood.

Extensions must be explicitly identifiable, independently interpretable, and unable to redefine the meaning of existing core concepts. An extension must document its dependencies, applicability, compatibility expectations, and failure behavior.

Reserved space and future extension mechanisms must have defined rules. Producers must not assign private meanings to fields or extension identifiers in a way that can conflict with standardized use.

## 16. Validation and failure behavior

A UBS consumer must validate the handoff before using it to configure memory management, processor management, or device access.

Validation must cover the contract identity and revision, completeness of required information, bounds and sizes, references between records, address-space meaning, memory-map consistency, resource ownership, and the availability of any required extensions.

Malformed or contradictory critical information must result in a controlled boot failure. The kernel must not attempt to recover by guessing addresses, resource ownership, processor state, or security properties.

Optional information may be ignored only when doing so cannot invalidate a required guarantee or create an unsafe state. Diagnostic reporting should identify the category of failure without relying on services that may not yet be initialized.

## 17. Boot lifecycle

UBS describes a one-way transition from a boot environment to a kernel.

Conceptually, the lifecycle consists of preparation, information normalization, handoff validation by the producer, transfer of control, consumer validation, early kernel initialization, and eventual release of temporary boot resources.

The producer is responsible for leaving the machine in the state promised by the applicable binding and for ensuring that all referenced data is available at transfer. The consumer is responsible for validating the handoff and taking over the resources assigned to it.

After transfer, the kernel must not depend on bootloader callbacks or boot services for ordinary operation. Any retained firmware runtime facility is an explicit platform capability, not an implicit part of UBS, and must not be required by the portable core.

## 18. Conformance

Conformance must be defined in terms of observable guarantees rather than a particular implementation technique.

A conforming producer must provide all mandatory information required by the selected UBS profile and architecture binding, satisfy the entry-state contract, and accurately describe resource ownership and lifetime.

A conforming consumer must validate the handoff, respect the declared guarantees and limitations, handle unknown optional information safely, and reject unsupported mandatory requirements.

Future conformance profiles may describe different capability sets, but profiles must not weaken the meaning of the core contract or make an architecture-specific facility appear universally available.

Interoperability testing should verify both valid handoffs and malformed or adversarial inputs, including truncated data, invalid references, contradictory memory descriptions, unsupported mandatory extensions, and mismatched producer-consumer revisions.

## 19. Relationship to Veldan OS

Auren is expected to consume UBS through a small early-boot boundary. The kernel's general subsystems should depend on the normalized information exposed after that boundary, not on the identity or implementation of the loader.

Architecture-specific entry code belongs with the relevant platform support. The semantics of the common handoff belong to UBS. Device drivers remain in the driver subsystem, and runtime discovery or coordination belongs to the appropriate kernel and system facilities.

This separation is intended to let Veldan OS change bootloaders, firmware environments, and supported processor architectures without redesigning the common kernel subsystems.

The mandatory baseline is defined by the [UBS Core Handoff Profile](ubs/core-handoff-profile.md), which specifies minimum producer and consumer obligations while deliberately deferring binary encoding and exact register conventions to later ABI documents. The cross-document feasibility assessment and recommended adapter strategy are documented in the [UBS Implementation and Compatibility Review](ubs/implementation-and-compatibility-review.md). The editorial and engineering audit, including adapter-only integration criteria and remaining specification-quality blockers, is recorded in the [UBS Specification Quality and Feasibility Review](ubs/specification-quality-review.md). UBS is implementable, but the current documents remain design proposals until the binary ABI, architecture entry conventions, normative limits, and conformance tests are specified. The semantic baseline is now drafted in the Core Handoff Profile; it still requires review and stabilization before the wire ABI is frozen.

## 20. Open design areas

This document establishes the intended architecture, not a finalized wire format. The following areas require separate design work before UBS can be considered a complete normative standard:

- exact binary representation, alignment, and serialization rules;
- the formal memory-region taxonomy and attribute semantics;
- the complete processor topology and secondary-processor state model;
- device graph identity, resource relationships, and information provenance;
- architecture-specific ABI supplements, including exact register assignments, entry-state encodings, and secondary-processor startup protocols;
- precise handoff-data lifetime and reclamation rules;
- security evidence representation and trust semantics;
- extension governance and compatibility policy;
- additional capability profiles and a producer-consumer conformance test suite.

These topics must be specified before implementation-specific ABI definitions are introduced. Until then, this document should be read as the architectural intent and boundary of UBS, not as a frozen binary interface.


The mandatory CHP logical schemas and cross-object invariants are defined in [CHP Mandatory Semantic Schema](ubs/chp-mandatory-semantic-schema.md).