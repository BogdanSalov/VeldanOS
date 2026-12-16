# UBS Implementation and Compatibility Review

**Status:** Engineering feasibility review (non-normative)  
**Applies to:** Current UBS core and model documents  
**Purpose:** Assess whether UBS can be implemented by real kernels, bootloaders, firmware environments, hypervisors, and platforms.

## 1. Executive assessment

UBS is technically implementable as a loader-to-kernel contract. None of its central concepts requires a new hardware feature: typed handoff records, normalized memory maps, processor inventories, device descriptions, artifact references, and security evidence can be constructed by software running in existing boot environments.

However, the current UBS corpus defines a **normative semantic CHP baseline plus an unfrozen candidate binary ABI**. ABI design draft 0.3 proposes common framing, all seven core wire layouts, finite parser limits, cross-record rules, and initial architecture entry-state blocks. The remaining interoperability blockers are registry/profile freeze, architecture-manual verification, canonical error categories, golden fixtures, and independent producer/consumer implementations. Two independently developed binary implementations cannot yet claim interoperability from the draft alone.

The practical path is to define a small mandatory core, an exact binary ABI, and import adapters for existing boot protocols. The adapter does not have to be part of the upstream bootloader: it may be an early entry shim linked into the kernel image or a separate second-stage loader. The source loader must be modified only when no downstream stage can obtain mandatory inputs or establish the required final entry state. Optional records and capability profiles then allow richer platforms without making the base contract impossible for simple loaders.

The review distinguishes three claims:

- **Conceptually implementable:** the model can be represented by software.
- **Implementable with an adapter:** a source protocol provides enough information, or the adapter can establish missing guarantees through its own actions, before the final CHP entry.
- **Requires source-loader/platform change:** mandatory information or authority is unavailable to every downstream stage, or the source transfer state cannot be bridged by an adapter.
- **Not derivable from the source environment:** a producer cannot truthfully provide a guarantee or inventory that the source loader/platform never exposed. Such information must remain unknown, unavailable, or absent.

UBS must never require a producer to fabricate facts to achieve conformance.

## 2. Main findings

### 2.1. No fundamental architectural blocker

The common data model is compatible with x86_64, AArch64, and RISC-V64. The three architecture families provide ways to establish a defined entry point, stack, privilege state, address-translation state, and processor identity. Their differences belong in architecture bindings and platform profiles.

The same common handoff can be used by firmware-mediated, native-loader, chainloaded, kernel-to-kernel, hypervisor, and embedded boot flows, provided each producer declares the address-space view and authority boundaries correctly.

### 2.2. Candidate ABI exists; independent interoperability is not yet established

ABI design draft 0.3 now proposes a complete common root and record framing, fixed and variable layouts for all seven CHP core records (BCR, EPD, BPIR, MRID, RDR, KAD, RAD), candidate identifiers and enumerations, bounded parser limits, cross-record invariants, and x86_64/AArch64/RISC-V64 entry-state blocks. The layouts are sufficiently detailed to begin a reference parser and fixture generator, but they remain draft proposals rather than a frozen interoperability contract.

The remaining blockers for independent implementations are:

1. Review and freeze all common and extension registries, including profile, architecture, source protocol, producer, processor namespace, resource, artifact, relationship, and transition-contract identifiers.
2. Complete architecture-manual review of entry registers, control-state encodings, address translation, cache/coherency, exception vectors, and stack rules for all initial profiles.
3. Resolve remaining schema edge cases and verify every fixed/variable extent, offset, count, reserved field, and cross-record reference with mechanical layout checks.
4. Define canonical parser error categories and producer/consumer failure reporting.
5. Publish language-neutral golden binary fixtures and malformed-input vectors for every core record and architecture profile.
6. Implement a reference Rust parser/validator and a producer-side builder, then test them independently.
7. Verify at least two independently implemented producer/consumer pairs on emulation and real hardware before claiming interoperability.

These are normal specification and verification work items, not evidence that UBS is infeasible.

### 2.3. Do not require complete hardware discovery

A bootloader often has only a partial view of devices, processor topology, security state, or platform facilities. A hypervisor guest sees virtual resources rather than host hardware. A minimal embedded loader may know only a fixed memory map and a console.

The core must require accurate descriptions of the information needed to enter the kernel, not a complete inventory of every device or every hardware capability. Completeness is always scoped. Unknown, unsupported, unavailable, withheld, and not-discovered states must remain distinguishable where the producer can know the difference.

### 2.4. Do not require every producer to implement every security feature

A legacy loader may not verify modules, measure the boot chain, or expose a trust-anchor database. It can still produce a basic UBS handoff, but it must not claim verified boot or measured boot. Security conformance must be an optional, explicit profile layered over the core.

### 2.5. Avoid an all-or-nothing feature model

A consumer should be able to boot with a minimal valid profile even when optional facilities are absent. A mandatory record that the consumer cannot interpret is a conformance failure; an optional unsupported facility is not automatically a reason to reject the whole boot.

## 3. Compatibility with existing boot environments

The following assessment describes realistic integration paths. It does not claim that every listed implementation already emits UBS. Unless otherwise stated, the adapter may be a kernel-linked early entry shim; changing the upstream loader is not the default requirement.

| Existing environment or protocol | Realistic UBS integration | Important limitations |
|---|---|---|
| UEFI | A kernel EFI stub or separate EFI application builds CHP while Boot Services are available, obtains the final memory map, and performs the final ExitBootServices transition before entering the CHP consumer. | No firmware or GRUB change is needed when the EFI stub owns this transition. It must use the current MapKey and memory-map descriptor size, preserve its allocations, and make no Boot Services calls after successful ExitBootServices. A post-ExitBootServices shim cannot call GetMemoryMap or recover lost boot-service data. |
| GRUB 2 / Multiboot2 | A kernel-linked Multiboot2 entry shim or second-stage loader translates the tags, establishes a new stack and handoff storage, and transfers to the CHP consumer. | GRUB need not be patched if the selected Multiboot2 mode supplies enough data. The shim must bridge the exact source machine state: legacy Multiboot2 entry and EFI amd64 entry are not the same. A shim cannot invent reservations or guarantees absent from the tags/platform. |
| Limine boot protocol | A kernel-linked early entry shim translates requested Limine responses and enters the canonical CHP consumer. | Normally no Limine source change is needed if the selected protocol revision exposes the required data. The shim must honor that revision's pointer/HHDM semantics, mapping guarantees, response lifetime, and bootloader-reclaimable memory rules. |
| Linux x86 boot protocol | A Linux-protocol entry adapter translates setup/header parameters, memory map, command line, initrd, and relevant firmware data. | This protocol is architecture- and version-specific. Its information set does not cover every UBS model. |
| Linux arm64 Image boot | An arm64 adapter translates the documented entry state, Device Tree, initrd, and platform facts. | The exact entry requirements must match the applicable Linux arm64 boot protocol revision; no UEFI assumption is valid for all arm64 systems. |
| Linux RISC-V boot conventions | An adapter translates hart identity, Device Tree, and documented entry state into UBS. | SBI availability and privilege mode are platform/profile properties, not universal assumptions. |
| U-Boot | A kernel-linked shim or second-stage loader builds CHP from the board data exposed at entry; alternatively U-Boot can emit CHP natively. | No U-Boot change is needed if the shim can access sufficient memory/platform data and establish the entry state. Otherwise the board port or U-Boot command must be extended. Board-specific reservations and coherency cannot be inferred from a generic U-Boot version. |
| coreboot payloads | A payload adapter consumes coreboot tables and platform data and emits UBS. | Only data actually supplied by the firmware can be normalized. Payload-specific resources and ownership must be preserved. |
| PVH / Xen and other hypervisors | A hypervisor-specific entry adapter builds a guest-scoped UBS handoff. | Addresses are guest-physical or guest-virtual as explicitly declared. Host physical addresses and host device authority must not leak into the guest contract. |
| kexec / kernel-to-kernel | The outgoing kernel constructs a fresh handoff from its current resource state and transfers control to the next kernel. | It must describe inherited devices, memory, interrupt, and firmware state; it cannot assume a hardware reset or firmware reinitialization. |
| Embedded ROM / fixed-layout loader | A small static handoff generator emits the minimal profile and fixed platform records. | Dynamic discovery and cryptographic evidence are optional unless the platform profile requires them. |

### 3.1. Compatibility rule

An existing boot protocol is an input source, not an implicit UBS implementation. A producer may translate it directly, use a shim, or be modified to emit UBS. The translation must preserve the source protocol's actual guarantees and limitations.

A compatibility adapter must not silently:
- turn guest-physical addresses into host physical addresses;
- turn a partial inventory into a complete inventory;
- treat a firmware assertion as verified security evidence;
- treat a device's presence as permission to access its registers;
- assume that a boot service remains callable after handoff;
- reclaim memory whose ownership or lifetime is not known.


### 3.2. Where the adapter runs and when a loader change is necessary

The compatibility decision MUST be made for a specific source protocol revision, architecture, platform, and boot configuration. The loader's product name alone is not evidence of compatibility.

A kernel-linked adapter is valid only when the kernel image contains an entry shim that is entered under the source protocol's documented machine state. That shim executes before the canonical CHP consumer. It may allocate a new stack and handoff buffer, translate source records, identify the executing processor, install temporary mappings, and transition to the CHP entry profile. The shim is not the ordinary post-entry kernel parser; it is part of the producer side of the boundary.

The following decision rule applies:

1. If the source protocol provides all mandatory facts and the adapter can preserve their lifetimes, a kernel-linked shim is sufficient; no upstream loader change is required.
2. If a mandatory guarantee can be established by an action under the adapter's control (for example, allocating a new stack or constructing a new bounded handoff), the shim may establish and document that guarantee.
3. If a mandatory fact is absent but can be obtained from an independent platform interface still available to the adapter, the adapter may use that interface and record its provenance.
4. If a mandatory fact or authority is unavailable after the source handoff (for example, a firmware reservation omitted from all accessible maps, or a final memory map that can no longer be queried), a later shim cannot reconstruct it. The source loader, an earlier stage, or the platform integration must be changed, or the boot path is not CHP-conforming.
5. If the source entry state cannot be safely bridged by the shim (for example, the adapter cannot execute in the available mode or cannot access its own image and inputs), a loader/platform change or a different source protocol is required.

#### UEFI

A UEFI application or kernel EFI stub is the natural producer because it runs before the successful ExitBootServices transition. It can allocate its handoff and stack, obtain the current memory map, and perform the final transition using the corresponding MapKey. The memory-map buffer and descriptor stride must be retained and interpreted according to the UEFI revision. After successful ExitBootServices, the CHP consumer must not depend on Boot Services. A kernel shim that is entered only after another component has already exited Boot Services cannot recover information that was not preserved.

#### GRUB 2 / Multiboot2

Multiboot2 passes a bounded information structure and tags, including optional memory-map and module data. The source entry contract varies by target and mode; the Multiboot2 specification defines distinct machine-state requirements, including an EFI amd64 path. A kernel entry shim can consume the relevant variant and transition to a common CHP entry profile. This avoids patching GRUB when all mandatory facts can be established from the Multiboot2 information and platform interfaces still available. A GRUB patch/module or an earlier second stage is necessary only when required data or authority is otherwise inaccessible.

#### Limine

Limine is explicitly request/response based and defines architecture calling conventions, address mapping rules, response structures, and bootloader-reclaimable memory. A kernel shim can translate those responses. It must be written for the selected Limine base revision: address mappings and pointer semantics change between revisions. It must not reclaim response memory until it has copied or finished using it.

#### U-Boot and board-specific loaders

A shim is sufficient where the board's memory map, Device Tree or equivalent platform description, and required entry state are available to the loaded image. If board firmware hides mandatory reservations or requires a transition that the kernel shim cannot perform, the board port or U-Boot path must be extended. This is a platform-specific limitation, not a universal requirement to fork U-Boot.

## 4. Platform and architecture feasibility

### 4.1. x86_64

UEFI, legacy BIOS-mediated loaders, Multiboot2, Limine, PVH, and kexec-style environments can all support a UBS producer or adapter. The producer must establish a valid 64-bit entry state and provide a physical/virtual address interpretation that matches the selected profile.

The initial profile should use long mode with paging enabled. IA-32e long mode cannot be treated as a valid entry state with paging disabled; the architecture binding must not advertise such a combination as an ordinary profile.

The producer can provide an APIC hardware identity where available, but APIC identifiers are not dense logical CPU indices. NMI cannot be masked by the ordinary IF flag and must not be promised absent at entry. Firmware tables and ACPI are optional native data, not a requirement of the architecture binding.

### 4.2. AArch64

UEFI, U-Boot, Linux arm64-style entry, hypervisor guests, and fixed embedded loaders can support UBS. EL1 and EL2 are distinct profiles. The producer must accurately describe the current exception level, security/virtualization context, MMU state, cacheability, and exception routing.

PSCI is not a universal property of AArch64. It is a platform service and must be declared as such. Device Tree and ACPI are alternative or complementary platform-description sources; neither should be universally mandatory in the common core.

### 4.3. RISC-V64

S-mode, M-mode, and virtualized entry environments can be represented as separate profiles. SBI is common in many systems but is not guaranteed by the ISA and must be declared by the platform profile. Hart IDs are opaque hardware identifiers and need not be dense.

A producer may use a Device Tree, ACPI, static platform data, or a hypervisor description. The common model must not require one of these sources universally.

### 4.4. Address-space views

The same field must never ambiguously mean physical, guest-physical, virtual, DMA, I/O, or handoff-relative address. In a virtual machine, guest-physical memory is the kernel's physical memory view; it is not host physical memory. This distinction must be encoded in the ABI and resource model.

## 5. Corrections and clarifications required in the current documents

The following changes are required before the design is promoted:

1. Remove the x86_64 suggestion of a long-mode entry with paging disabled. IA-32e mode requires paging enabled.
2. State that x86 NMI is not masked by clearing IF. The entry contract can mask ordinary maskable interrupts but must describe NMI separately.
3. On AArch64, distinguish IRQ/FIQ masking from synchronous exceptions, SError, and debug exceptions. DAIF does not mean that every exception is disabled.
4. Distinguish CPU cache coherency from DMA coherency on every architecture.
5. Define the boot processor identity as an opaque architecture/platform namespace value, never as a dense index.
6. Clarify that a handoff snapshot is immutable metadata, not a claim that the hardware itself is static.
7. Define a minimal mandatory core profile so a small embedded loader can conform without device enumeration or measured boot.
8. Define memory inventory scope and completeness. Unreported physical-address holes must not become usable RAM by inference.
9. Define how overlapping reservations and aliases are represented. A normalized non-overlapping inventory is useful, but aliases and distinct address-space views cannot be erased.
10. Define a common failure model and resource limits before parsing untrusted handoff data.
11. Correct the top-level specifications index so its Markdown links and punctuation are valid.
12. Clarify that firmware runtime services, SBI, PSCI, and hypervisor calls are optional declared platform facilities, not common UBS callbacks.

## 6. Recommended conformance structure

UBS should avoid one monolithic profile that requires every feature. A practical structure is:

### 6.1. Core handoff profile

Mandatory for every UBS implementation:

- recognizable, versioned, bounded handoff root;
- architecture and entry-profile identity;
- system/boot context sufficient to interpret the handoff;
- boot processor identity;
- memory inventory sufficient to protect the kernel, handoff, stack, and supplied artifacts;
- explicit location/address-space semantics;
- explicit ownership and lifetime for every referenced object;
- bounded artifact description for required boot payloads;
- defined producer/consumer failure behavior.

The core profile does not require complete device enumeration, Secure Boot, Measured Boot, a firmware runtime interface, or a secondary-processor startup service.

### 6.2. Optional capability profiles

Profiles may add:
- firmware-native descriptions (ACPI, Device Tree, or another namespaced format);
- complete or scoped device inventory;
- multiprocessor topology and startup capabilities;
- interrupt and timer facility descriptions;
- DMA/IOMMU isolation descriptions;
- verified boot and artifact authentication;
- measured boot and attestation evidence;
- confidential-computing and protected-memory evidence;
- platform-specific runtime services.

A profile must identify its mandatory records, guarantees, limitations, and failure behavior. Profiles may compose only where their requirements do not conflict.

## 7. Minimum kernel implementation architecture

A kernel implementation should separate UBS processing into stages:

1. **Entry shim:** captures architecture-defined handoff inputs without dereferencing untrusted pointers.
2. **Root validator:** validates magic, version, total bounds, alignment, and basic framing.
3. **Record parser:** parses records using bounded arithmetic and resource limits.
4. **Reference resolver:** validates identities, target types, and address-space semantics.
5. **Semantic validator:** checks memory, processor, device, artifact, and security invariants.
6. **Normalizer:** converts accepted records into kernel-owned internal structures.
7. **Resource takeover:** applies ownership and lifetime rules and only then releases reclaimable boot memory.
8. **Platform bring-up:** initializes the kernel's own memory, exception, interrupt, timer, and processor subsystems.

No stage may trust an address merely because it appears in a record. All reads must be bounded by the root or an independently validated resource extent.

## 8. Minimum producer implementation architecture

A loader adapter should:

1. collect only information available from its source environment;
2. normalize source facts without discarding their provenance;
3. mark inventories complete only within a defensible declared scope;
4. construct a fresh immutable handoff snapshot;
5. describe all referenced memory and payload lifetimes;
6. establish the selected architecture entry profile;
7. ensure referenced data is readable at entry;
8. transfer control without requiring an undocumented callback.

A minimal producer can use static tables. It does not need a general device-discovery framework.

## 9. Security and robustness requirements

The binary ABI must define hard upper bounds or profile-defined limits for:
- total handoff size;
- record count;
- individual record size;
- reference count;
- string and metadata length;
- artifact count and total payload size where relevant;
- segment count;
- extension nesting or indirection depth;
- parser work and allocation budgets.

The consumer must reject integer overflow, out-of-bounds references, invalid alignment, duplicate identities, malformed lengths, cyclic references where prohibited, and unsupported critical semantics. It must not allocate unbounded memory based on producer-controlled counts.

A checksum can detect accidental corruption but is not authentication. Cryptographic integrity of the handoff requires a precisely defined byte coverage and a trusted key or platform mechanism. This must remain an optional security profile, not a prerequisite for the basic handoff.

## 10. Implementation roadmap

The recommended order from the current repository state is:

1. Complete the cross-document and mechanical audit of ABI design draft 0.3; reconcile every remaining mismatch with the normative CHP semantic documents.
2. Freeze common and extension registries, the root/profile revision rules, and all seven core record layouts.
3. Complete architecture-manual review and freeze the initial x86_64, AArch64, and RISC-V64 entry profiles.
4. Define canonical parser error categories and publish language-neutral golden fixtures, including malformed-input cases.
5. Implement the reference Rust no_std parser/validator and producer-side handoff builder with compile-time layout assertions.
6. Implement a minimal producer/adapter and validate the complete path under emulation for x86_64, then AArch64 and RISC-V64.
7. Build a second independent producer or consumer and verify cross-implementation interoperability.
8. Define platform adapter profiles for UEFI, Multiboot2, Limine, U-Boot, coreboot, PVH, kexec, and embedded boot.
9. Keep the semantic baseline normative; claim binary interoperability only after independent conformance testing.

## 11. Acceptance criteria for implementability

UBS should not be declared implementation-ready until:

- a producer can construct a handoff using only normative field definitions;
- a consumer can parse it without shared implementation code;
- all integer and address arithmetic is bounded and specified;
- every mandatory field has one unambiguous meaning;
- every referenced object has an address-space, extent, ownership, and lifetime contract;
- architecture entry requirements can be established on real hardware or a defined virtual platform;
- unknown optional records can be skipped safely;
- unknown critical records fail deterministically;
- compatibility adapters do not fabricate unavailable facts;
- a conformance suite verifies both valid and malformed examples.

## 12. Final conclusion

UBS is feasible and can support existing loaders and platforms through adapters or native producer implementations. Modifying an upstream loader is not generally required: a kernel-linked early entry shim or second-stage adapter is sufficient whenever it can obtain the mandatory inputs, preserve their lifetimes, and establish the canonical entry state. A source-loader or platform change is required only when a mandatory fact or authority is unavailable to every downstream stage, or when the source entry state cannot be bridged. Optional information remains optional, and no adapter may fabricate missing facts.

The right goal is not “every loader reports everything.” The right goal is “every conforming producer reports a bounded, truthful minimum contract, and richer producers add explicitly declared capabilities.” With that constraint, UBS can be implemented incrementally without tying Auren or another kernel to one bootloader, firmware interface, or architecture.
