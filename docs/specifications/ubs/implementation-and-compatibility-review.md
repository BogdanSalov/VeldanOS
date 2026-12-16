# UBS Implementation and Compatibility Review

**Status:** Design review and implementation guidance  
**Applies to:** Current UBS core and model documents  
**Purpose:** Assess whether UBS can be implemented by real kernels, bootloaders, firmware environments, hypervisors, and platforms.

## 1. Executive assessment

UBS is technically implementable as a loader-to-kernel contract. None of its central concepts requires a new hardware feature: typed handoff records, normalized memory maps, processor inventories, device descriptions, artifact references, and security evidence can be constructed by software running in existing boot environments.

However, the current UBS documents are **semantic design proposals, not yet an implementable interoperability standard**. They intentionally defer the binary representation, exact entry-register conventions, mandatory core record set, error codes, and concrete architecture/platform profiles. Two independently developed implementations cannot yet exchange a handoff based on the documents alone.

The practical path is to define a small mandatory core, an exact binary ABI, and a set of import adapters for existing boot protocols. Optional records and capability profiles then allow richer platforms without making the base contract impossible for simple loaders.

The review distinguishes three claims:

- **Conceptually implementable:** the model can be represented by software.
- **Implementable with an adapter or loader change:** an existing boot protocol provides enough source data, but a conversion stage is required.
- **Not derivable from the source environment:** a producer cannot truthfully provide a guarantee or inventory that the source loader/platform never exposed. Such information must remain unknown, unavailable, or absent.

UBS must never require a producer to fabricate facts to achieve conformance.

## 2. Main findings

### 2.1. No fundamental architectural blocker

The common data model is compatible with x86_64, AArch64, and RISC-V64. The three architecture families provide ways to establish a defined entry point, stack, privilege state, address-translation state, and processor identity. Their differences belong in architecture bindings and platform profiles.

The same common handoff can be used by firmware-mediated, native-loader, chainloaded, kernel-to-kernel, hypervisor, and embedded boot flows, provided each producer declares the address-space view and authority boundaries correctly.

### 2.2. The current documents cannot yet be implemented interoperably

The following are still missing and are blockers for independent implementations:

1. Binary root/header layout and magic/identity validation.
2. Byte order, integer widths, alignment, padding, and structure-size rules.
3. Record framing, enumeration, duplicate handling, and unknown-version behavior.
4. Exact reference encoding and address-space identifiers.
5. Exact core record schemas and field-level requiredness.
6. Mandatory core profile and profile negotiation/identification.
7. Exact architecture entry registers, clobbers, stack rules, and initial-state guarantees.
8. Defined error categories and required producer/consumer failure behavior.
9. Maximum sizes, counts, nesting, and resource budgets for untrusted input.
10. A test corpus and independent producer/consumer interoperability tests.

These are normal specification work items, not evidence that UBS is infeasible.

### 2.3. Do not require complete hardware discovery

A bootloader often has only a partial view of devices, processor topology, security state, or platform facilities. A hypervisor guest sees virtual resources rather than host hardware. A minimal embedded loader may know only a fixed memory map and a console.

The core must require accurate descriptions of the information needed to enter the kernel, not a complete inventory of every device or every hardware capability. Completeness is always scoped. Unknown, unsupported, unavailable, withheld, and not-discovered states must remain distinguishable where the producer can know the difference.

### 2.4. Do not require every producer to implement every security feature

A legacy loader may not verify modules, measure the boot chain, or expose a trust-anchor database. It can still produce a basic UBS handoff, but it must not claim verified boot or measured boot. Security conformance must be an optional, explicit profile layered over the core.

### 2.5. Avoid an all-or-nothing feature model

A consumer should be able to boot with a minimal valid profile even when optional facilities are absent. A mandatory record that the consumer cannot interpret is a conformance failure; an optional unsupported facility is not automatically a reason to reject the whole boot.

## 3. Compatibility with existing boot environments

The following assessment describes realistic integration paths. It does not claim that every listed implementation already emits UBS.

| Existing environment or protocol | Realistic UBS integration | Important limitations |
|---|---|---|
| UEFI firmware | A UBS-aware loader, EFI application, or kernel stub builds the handoff before ExitBootServices or the final transfer. | UEFI itself does not define UBS. Runtime services are not part of the portable core. Memory-map key and ExitBootServices sequencing must be handled by the producer. |
| GRUB 2 / Multiboot2 | A GRUB module/patch or a small second-stage adapter translates Multiboot2 tags and firmware data into UBS records. | Existing Multiboot2 information is not a complete UBS inventory. Missing fields remain unknown; a stock GRUB configuration is not automatically a UBS producer. |
| Limine boot protocol | A kernel-side compatibility shim or loader-side adapter translates the Limine response structures into UBS records. | The adapter must preserve source lifetimes and semantics. It must not invent security, topology, or resource-authority guarantees. |
| Linux x86 boot protocol | A Linux-protocol entry adapter translates setup/header parameters, memory map, command line, initrd, and relevant firmware data. | This protocol is architecture- and version-specific. Its information set does not cover every UBS model. |
| Linux arm64 Image boot | An arm64 adapter translates the documented entry state, Device Tree, initrd, and platform facts. | The exact entry requirements must match the applicable Linux arm64 boot protocol revision; no UEFI assumption is valid for all arm64 systems. |
| Linux RISC-V boot conventions | An adapter translates hart identity, Device Tree, and documented entry state into UBS. | SBI availability and privilege mode are platform/profile properties, not universal assumptions. |
| U-Boot | A U-Boot command, EFI application, or board-specific handoff stage builds UBS using the board's memory map and Device Tree/platform data. | Board-specific resources, DMA/coherency, and secondary-hart startup may require platform-specific bindings. |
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

The recommended order is:

1. Freeze common terminology and required/optional/unknown semantics.
2. Define the minimal Core Handoff Profile.
3. Define the binary root, record framing, identifiers, references, byte order, alignment, and limits.
4. Define mandatory core record schemas.
5. Define x86_64, AArch64, and RISC-V64 entry ABI supplements.
6. Define platform profiles for UEFI, Device Tree, ACPI, Multiboot2, Limine, Linux boot protocols, U-Boot, PVH, and kexec.
7. Implement a reference parser and validator in Rust.
8. Build fixtures and fuzz tests for malformed handoffs.
9. Implement one producer and one consumer independently and test interoperability.
10. Promote only tested portions from design proposal to normative status.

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

UBS is feasible and can support existing loaders and platforms through adapters or native producer implementations. It cannot be made universally available by documentation alone: existing loaders must be extended or paired with a shim, and some source environments cannot provide every optional fact.

The right goal is not “every loader reports everything.” The right goal is “every conforming producer reports a bounded, truthful minimum contract, and richer producers add explicitly declared capabilities.” With that constraint, UBS can be implemented incrementally without tying Auren or another kernel to one bootloader, firmware interface, or architecture.
