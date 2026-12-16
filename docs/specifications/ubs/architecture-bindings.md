# UBS Architecture Bindings

## 1. Purpose

This document defines the architecture-specific portion of the Unified Boot Specification (UBS) for:

- x86_64;
- AArch64;
- RISC-V64.

An architecture binding specifies the processor state and entry conditions required to transfer control to a UBS consumer. It complements, but does not redefine, the common UBS handoff, memory, processor, device, artifact, and security models.

The purpose of an architecture binding is to make architecture-dependent facts explicit while keeping common kernel initialization independent of the bootloader and firmware implementation.

This document is a logical architecture contract. It does not yet freeze register assignments, binary structures, calling conventions, page-table formats, trampoline code, or secondary-processor startup protocols. Those details require architecture-specific ABI specifications and conformance tests.

## 2. Design principles

### 2.1. Common semantics, architecture-specific mechanics

The common UBS models define what a memory region, processor, device, artifact, or security claim means. An architecture binding defines how those objects are represented or constrained by a particular processor architecture.

Architecture-specific records must reference canonical common-model objects rather than create competing descriptions of the same resource.

### 2.2. Explicit entry profiles

A binding may define multiple entry profiles when an architecture supports materially different initial states. A producer must identify the profile it uses. A consumer must reject an unsupported mandatory profile rather than guessing the state.

A profile distinguishes:

- guaranteed conditions established by the producer;
- reported conditions that the producer observed but did not establish;
- conditions the consumer must establish before relying on them;
- conditions that are unknown or not applicable.

### 2.3. No implicit firmware dependency

An architecture binding must not require firmware runtime services after handoff. Firmware tables and native platform descriptions may be passed as opaque supplemental artifacts under the common models.

### 2.4. Physical and virtual address separation

Every address-bearing field must identify its address space and interpretation. A physical address, kernel virtual address, device DMA address, I/O address, and offset within a handoff object are distinct types of value.

The architecture binding must describe the address translation state at entry and the addressability limits that apply to the handoff and referenced resources.

### 2.5. No universal register snapshot

UBS does not require a complete snapshot of every architectural register. It specifies only the state necessary to establish a safe and deterministic kernel entry. Additional register state may be supplied through explicitly versioned architecture extensions when a real use case requires it.

## 3. Architecture binding structure

Each architecture binding should define the following areas:

1. Architecture identity and binding revision.
2. Supported execution modes and privilege levels.
3. Entry point interpretation and control-transfer requirements.
4. Handoff-root discovery convention.
5. Stack requirements and ownership.
6. General-purpose register guarantees and clobber rules.
7. Address translation and memory protection state.
8. Cache, coherency, and memory-ordering requirements.
9. Interrupt and exception state.
10. Floating-point, vector, and optional execution-unit state.
11. Processor identity and boot-processor correlation.
12. Secondary-processor inventory and startup readiness.
13. Timer, interrupt-controller, and platform-facility constraints.
14. Architecture-specific resource and security metadata.
15. Validation requirements and failure behavior.

The candidate encodings and register conventions are proposed in [UBS Binary ABI Design](abi-design.md): RDI for x86_64 root, X0 for AArch64 root, and a0/a1 for RISC-V64 root/hart identity. These remain draft values until architecture-manual review, independent interoperability tests, and ABI freeze; semantic requirements in this document remain normative.

## 4. Common entry contract

Regardless of architecture, a UBS producer must satisfy the following common requirements before transferring control:

- The selected kernel entry point is valid for the declared architecture and execution profile.
- The handoff root and all data required for initial validation are accessible under the declared address-translation state.
- The initial stack is valid, sufficiently sized, correctly aligned for the architecture and calling convention, and described as a resource.
- The boot processor is identified unambiguously and correlated with the common Processor Model.
- The producer has stopped modifying the handoff snapshot and any data declared immutable.
- Memory regions occupied by the kernel, stack, handoff, page tables, modules, and platform data are described with correct ownership and lifetime.
- The processor is in a documented privilege state with no hidden dependency on a bootloader callback.
- Interrupt and exception behavior is documented sufficiently for the kernel to establish its own handlers safely.
- Cache and coherency guarantees required to read the handoff and execute the kernel are satisfied.
- Any architecture-specific mandatory extension is identified and validated before entry.

The producer must not transfer control in a state that contradicts the selected profile. The consumer must not infer a guarantee merely because it is common on a particular firmware or bootloader.

## 5. x86_64 binding

### 5.1. Execution environment

The x86_64 binding targets 64-bit mode with the processor executing in IA-32e long mode. The binding must identify the active privilege level and relevant control-state properties.

The initial interoperable profile requires IA-32e long mode with paging enabled. IA-32e mode is not a valid entry state with paging disabled; a transition that temporarily changes paging belongs to a separately specified pre-entry protocol and is not a UBS kernel-entry profile.

The binding must describe the active translation context sufficiently for the kernel to determine the mapping assumptions that apply to the entry point, stack, handoff root, and referenced data. The exact relationship between the kernel image's link address, runtime virtual address, physical load address, and active mappings must be explicit.

### 5.2. Privilege and control state

The initial profile requires entry at CPL 0 with RFLAGS exactly 0x2 (architectural fixed bit 1 set and every other flag clear). This includes IF=0 and DF=0. Entry at another privilege level is not part of the initial x86_64 UBS profile and requires a separate profile with explicit transition semantics.

The binding must describe or guarantee relevant state including:

- IA-32e mode active;
- paging active and the active translation root;
- physical-address width and relevant addressability constraints;
- NX capability and whether execute-disable enforcement is active;
- control-register state that affects memory protection or execution;
- descriptor-table and segment assumptions needed by the kernel's entry code;
- whether protection mechanisms such as SMEP, SMAP, or related facilities are enabled;
- whether PCID or other translation features affect the active context.

A feature being supported by the processor is not the same as that feature being enabled. Capability and active-state reporting must remain separate. For both initial x86_64 profiles the producer MUST enter with CET/shadow-stack disabled (CR4.CET clear and IA32_U_CET/IA32_S_CET zero where implemented), protection keys disabled (CR4.PKE/PKS clear, PKRU/PKRS zero where implemented), FS_BASE/GS_BASE/KERNEL_GS_BASE zero, DR0-DR3 zero, and DR7 zero. DR6 status causes MUST be cleared while architecturally fixed bits retain their required values. These constraints are part of the baseline profile, not optional recommendations. A future profile that enables any such facility must explicitly describe its state and kernel obligations. For encrypted-memory systems, the platform binding must define how encryption attributes affect physical addresses and RDR extents; host-private encryption metadata must never be exposed to a guest.

### 5.3. Entry point and handoff discovery

The entry point is a 64-bit instruction address interpreted under the declared paging profile.

The x86_64 entry supplement assigns RDI to the handoff root. The boot processor identity is reported in BPIR and MUST match the APIC ID obtained using the registered CPUID topology/ID selection rule, with the x2APIC MSR fallback defined by the ABI design.

The transfer is a non-returning jump with no return address or synthetic call frame. RDI, RSP, RIP, RFLAGS, and the EPD-described control/descriptor state are defined; all other general-purpose registers are unspecified. At the first kernel instruction RFLAGS MUST equal 0x2 and RSP MUST be 16-byte aligned. The complete field layout and state invariants are specified by the [x86_64 Entry ABI Supplement](x86_64-entry-abi.md).

### 5.4. Stack

The stack must be writable and mapped. The candidate ABI requires a 16-byte-aligned RSP at the first kernel instruction and defines a non-returning jump with no return address or synthetic call frame.

The stack resource must be described in the Memory and Resource Model. A kernel must not assume that a bootloader-owned stack can be reclaimed or repurposed unless ownership has been transferred.

### 5.5. Interrupts and exceptions

The initial interoperable profile requires maskable external interrupts disabled at entry (the architectural IF state). This does not mask NMI, machine-check conditions, or other non-maskable events. A producer must not promise that NMI cannot occur; it must describe any platform-specific NMI routing or handling constraints that it can establish. The kernel must provide a safe early path for architecturally possible non-maskable events before relying on normal interrupt infrastructure.

The producer must describe relevant pending-event or routing constraints when known. The initial profile requires all 32 exception vectors (0 through 31) to be valid present 64-bit gates with mapped executable targets and a valid early stack; IST use is forbidden. The IDT limit is at least 511 (512 bytes total) and IDTR_LIMIT+1 is a multiple of 16. NMI is delivered through vector 2. Machine-check exception delivery through vector 18 requires CPUID.01H:EDX.MCE=1 and CR4.MCE=1; the profile does not assert that every individual hardware error source or MCA reporting bank is enabled. The platform binding must identify any NMI/MCE authority outside the local IDT and guarantee its lifetime. The kernel must not interpret IF=0 as masking NMI or machine check. Any non-zero TR selector must identify a valid TSS descriptor. The kernel must install its own IDT and descriptor/TSS state before enabling external interrupts or relying on privilege transitions.

### 5.6. Descriptor tables and segmentation

Although 64-bit mode largely removes segmentation from ordinary address calculation, descriptor state remains relevant to privilege transitions, system calls, exceptions, and task-state mechanisms.

The candidate EPD layout defines GDTR/IDTR bases and limits, segment selectors, and TR_SELECTOR. The initial x86_64 profiles require a loaded 64-bit TSS (TR_SELECTOR=0x10), a normalized GDT (CS=0x08 and null SS/data selectors), a complete 32-entry 64-bit IDT, and dedicated TSS IST stacks for #DF, NMI, #MC, and #PF. The TSS descriptor must be busy after successful LTR; a null TR is invalid. The producer must map and report the GDT, IDT, TSS, entry stack, and all IST stacks with the required access and lifetime. CR4.FRED must be clear so IDT-based delivery remains authoritative. Guest profiles must additionally define any hypervisor-delivered exceptions such as #VE/#VC in a virtual-platform contract. The kernel must install its own GDT/IDT/TSS state and valid RSP0 before privilege transitions.

The kernel must not depend on undocumented selectors or descriptor contents.

### 5.7. Cache and memory ordering

The producer must ensure that kernel instructions and handoff data are visible to the boot processor under the declared cache-coherency model.

The binding must describe relevant cache mode and memory-type assumptions, including whether memory types are configured through MTRRs and/or page-table memory-type attributes, and any constraints that affect the initial mappings.

The kernel must establish its own cache and memory-type policy before relying on unreported defaults. Required serialization and ordering operations belong to the architecture implementation, not the common handoff model.

### 5.8. Floating-point and vector state

The initial profile must define whether x87, SSE, and AVX-family state is enabled and whether control registers permit their use. The conservative initial contract should require the kernel to initialize the relevant control state and establish its own policy before using these facilities.

The binding must distinguish processor capability, OS enablement, and actual initial register-state validity. It must not imply that extended state is initialized merely because the processor supports it.

### 5.9. Secondary processors

The common Processor Model describes each processor's presence, operational availability, execution state, and startup readiness.

The x86_64 binding must describe the hardware identity namespace used for processor correlation, including APIC identifiers where available. It must not assume that APIC IDs are dense or equal to logical processor indices.

Secondary startup may use platform firmware, INIT/SIPI-based mechanisms, or another platform-defined mechanism. The common binding must describe which processors are already running, parked, kernel-startable, platform-startable, or unavailable. Exact startup vectors, mailbox formats, and inter-processor state transitions belong in a separate x86_64 processor-startup specification.

### 5.10. Validation

The consumer must validate long-mode and privilege assumptions, handoff accessibility, stack alignment and mapping, address-width constraints, and any mandatory control-state claims before using the handoff.

## 6. AArch64 binding

### 6.1. Execution environment

The AArch64 binding targets AArch64 execution state. The entry profile must identify the exception level at which the kernel begins execution.

The initial design should define a primary profile for entry at EL1 and an optional profile for entry at EL2. EL3 entry is not part of the initial interoperable profile and requires a dedicated platform-security and firmware transition contract.

A producer must not leave the kernel to infer its current exception level from assumptions about a particular firmware implementation.

### 6.2. Exception level and security state

The binding must identify:

- current exception level;
- security state (where exposed and meaningful to the execution environment);
- whether the kernel is executing as a host, guest, or under another virtualization context;
- relevant exception-routing controls;
- whether lower or higher exception levels remain available to the kernel;
- whether the kernel is expected to manage EL2 or rely on a hypervisor.

The availability of EL2, EL3, Secure state, or Realm-related features is platform-dependent. A capability must not be treated as an active execution context. The initial EL2 profiles are explicitly non-VHE: HCR_EL2.E2H=0 and HCR_EL2.TGE=0, with the non-VHE EL2 stage-1 regime. They do not support EL2&0/VHE semantics. EL2 stage-1 translation uses TTBR0_EL2; a profile must not assume an EL2 TTBR1 regime. HCR_EL2.VM must be clear and stage-2 translation inactive. The same control restrictions apply to EL2 MMU-off entry. Any future VHE or EL2&0 support requires a separate entry-profile ID and explicit translation/exception semantics.

### 6.3. Address translation

The entry profile must state whether the MMU is enabled and describe the translation regime active at entry.

For an MMU-enabled profile, the binding must provide enough information to establish:

- the active translation regime and granule size;
- the relevant translation control configuration;
- the address-size assumptions;
- the translation-table root or a precise statement that the kernel must replace the active regime before using its own mappings;
- whether the kernel image and handoff are mapped and with what access permissions;
- relevant cacheability and shareability attributes.

The candidate EPD layout represents the active translation regime, root address, granule, and every RDR resource backing the active translation structures. For x86_64 guest entry, PHYSICAL_ADDRESS_BITS is the guest-physical width exposed by the virtual CPU and supplied by the hypervisor/platform contract; host physical width and host page tables are not guest-visible. For AArch64 EL1 guest entry, GUEST_PHYSICAL_ADDRESS_BITS is the IPA width selected by stage-2 translation and supplied by a defined hypervisor/virtual-platform contract. It must not be inferred from TCR_EL1.IPS or obtained by attempting to read EL2-only VTCR_EL2. Guest-visible resources and stage-1 tables must fit within this IPA width; hypervisor-private stage-2 tables, controls, and host physical addresses remain outside the guest-visible handoff. The field is non-zero for the guest profile and zero outside guest entry. For bare-metal EL1 or EL2 entry, the selected profile describes the corresponding stage-1 regime. This description is sufficient to validate the entry mappings but does not require the consumer to adopt the producer's page tables; the kernel may establish its own translation regime after safely entering.

The initial interoperable design should favor an explicit MMU state and a kernel-owned transition path. A producer must not imply that its page tables are suitable for long-term kernel operation.

### 6.4. Entry point and handoff discovery

The entry point is an AArch64 instruction address interpreted under the declared translation regime.

The candidate ABI assigns X0 to the handoff root. BPIR identifies the executing processor by the registered MPIDR_EL1 affinity value. These assignments remain provisional until architecture-manual review and ABI freeze.

All other register contents are unspecified unless explicitly guaranteed.

### 6.5. Stack

The stack must be valid, writable, and mapped. The candidate ABI requires a 16-byte-aligned SP at the first kernel instruction, with SPSel selecting SP_ELx, and defines a non-returning transfer with no synthetic call frame; other general-purpose registers, including LR, are unspecified unless separately guaranteed.

The kernel must not rely on a firmware exception stack or an undocumented stack belonging to an earlier boot stage.

### 6.6. Exceptions and interrupts

The binding must define the expected DAIF mask state and describe relevant exception routing and vector-base assumptions.

The initial interoperable profile requires IRQ and FIQ to be masked at entry. DAIF masking does not disable synchronous exceptions, SError, or all debug events. All 16 architectural vector slots in the active 2 KiB VBAR_ELx table must contain valid branch/handler entries for the selected current-EL and SPx/SP0 groups, with executable mapped targets. The producer must document the routing of SError and debug exceptions, including any higher-EL authority that retains them; the kernel must establish safe vectors and stacks for every event that can reach the current EL.

The producer must provide a valid 2 KiB-aligned VBAR_ELx vector table with mapped executable handlers until the kernel installs its own vectors. DAIF masking does not prevent synchronous exceptions or all SError/debug events. The kernel must install its own vector table and exception stacks before unmasking exception classes; it must not depend on a firmware vector table remaining valid.

### 6.7. Cache, coherency, and barriers

The producer must ensure that instruction and data visibility requirements are satisfied before transfer. The binding must describe the cache-maintenance and coherency assumptions under which the kernel image and handoff are safe to consume.

The binding must distinguish hardware cache-coherency capability from the actual coherency state of the participating processing elements and devices.

Where the platform has non-coherent DMA agents, the device and resource models must describe the relevant constraints. The architecture binding must not imply that CPU cache coherency automatically provides DMA coherency.

### 6.8. Floating-point and SIMD state

The binding must describe the availability and enablement of FP/SIMD facilities and relevant access-control state. The initial conservative profile requires the kernel to establish its own FP/SIMD policy before use. Capability, access permission, trap configuration, and validity of saved register state are separate properties.

Optional extensions such as SVE and SME must be represented as capabilities with explicit vector-length or state-management constraints where applicable. Their presence must not be inferred from the base AArch64 identity.

### 6.9. Secondary processors

Processor identity should use the platform's AArch64 hardware identity, normally the affinity information exposed by the architecture, while preserving the namespace and width defined by the platform binding.

The common Processor Model determines readiness categories. AArch64-specific startup mechanisms, PSCI use, spin-table release, firmware-mediated startup, and platform mailboxes belong to platform bindings and a separate processor-startup contract.

If PSCI or another firmware service is required to start secondary processors, that dependency must be explicit and must not be represented as a generic guarantee that every UBS system provides firmware calls.

### 6.10. Validation

The consumer must validate the exception level, translation regime, addressability, stack, interrupt mask assumptions, and required cache/coherency guarantees before accessing handoff data or enabling secondary processors.

## 7. RISC-V64 binding

### 7.1. Execution environment

The RISC-V64 binding targets RV64 execution. The entry profile must identify the current privilege mode and the implemented architectural extensions that affect the entry contract.

The initial interoperable profile should target supervisor-mode kernel entry (S-mode). Machine-mode (M-mode) entry may be supported by a separate profile for kernels that intentionally own machine-level platform control. A hypervisor guest profile must identify the virtualization state and the applicable supervisor execution context.

A producer must not assume that all RISC-V systems expose the same privilege modes or extension set.

### 7.2. Privilege and execution state

The binding must describe:

- current privilege mode;
- whether the kernel is executing in a virtualized guest context;
- relevant delegation and trap-routing state;
- implemented ISA extensions required by the kernel image;
- XLEN and supported address-translation modes;
- relevant control and status register state that affects memory access, exceptions, or execution.

The kernel must distinguish implemented capabilities from enabled state. An extension being present in hardware does not prove that the execution environment has enabled or permitted its use.

### 7.3. Address translation

For S-mode entry, the binding must identify the active `satp` mode and translation context. The supported translation modes must be compatible with the declared RV64 platform profile.

The producer must describe whether paging is active, the relevant address-space root, and the mapping assumptions for the kernel image, stack, and handoff. If translation is disabled, the physical-address interpretation and transition requirements must be explicit.

The kernel must not assume that the producer's page tables are suitable for its own address-space management. A kernel-owned translation transition must be possible under the selected profile.

### 7.4. Entry point and handoff discovery

The entry point is an instruction address interpreted under the declared privilege and translation state.

The candidate ABI assigns a0 to the handoff root and a1 to the boot hart ID. a1 MUST equal BPIR.identifier_value. These assignments are provisional until architecture-manual and platform-protocol review.

Only a0 and a1 are defined inputs for the initial RISC-V profiles. The transfer is a non-returning jump with no return address; all other registers are unspecified unless the selected profile explicitly defines them.

### 7.5. Stack

The stack must be valid, writable, and mapped. The candidate ABI requires a 16-byte-aligned SP at the first kernel instruction. The stack resource and ownership are described by the EPD and RDR; the kernel must not assume the stack is per-hart unless its platform profile says so.

The kernel must not reuse a firmware or boot-stage stack without an explicit ownership transfer.

### 7.6. Traps and interrupts

The binding must describe relevant `sstatus`, `sie`, `sip`, `stvec`, delegation, and virtualization assumptions that affect entry. For M-mode profiles, the corresponding machine-level state must be specified separately.

The initial S-mode profile MUST require sstatus.SIE clear and sie=0 at entry; the initial M-mode profile MUST require mstatus.MIE clear and mie=0. S-mode entry requires V=0 and is not a VS-mode guest entry, but the RISC-V H extension may be implemented and the kernel may execute in HS-mode; H-extension presence alone does not make the handoff a guest. A VS-mode guest requires a separately registered profile. The producer must report the actual delegation state (medeleg/mideleg) together with explicit CSR-implementation flags; a zero CSR value is a valid observation and must not be confused with an unimplemented CSR. It must document whether relevant events are delegated to the current privilege level or remain routed to a higher privilege/platform authority. For S-mode, medeleg/mideleg are machine-level CSRs and cannot be read by S-mode code: an M-mode producer or other machine-privileged component must capture their actual values before mret and transport them unchanged to the S-mode producer. An S-mode-only shim must not fabricate zero or claim this profile without that captured state. The EPD DELEGATION_OBSERVATION_STATE, DELEGATION_SOURCE_CLASS, DELEGATION_SOURCE_REGISTRY_ID, and DELEGATION_SOURCE_ID fields identify how and by whom the values were observed; the BCR still identifies the immediate handoff producer. These fields are descriptive and do not confer trust. If the platform cannot provide the values, it must use a separately registered profile with an explicit alternative delegation contract. For M-mode entry, mstatus.MPRV MUST be zero and mstatus.MPP MUST equal M (3), preventing inherited lower-privilege effective data accesses. The platform binding must guarantee PMP/PMA access to all mandatory kernel, stack, handoff, and trap-handler resources; for S-mode this guarantee must be established by the M-mode authority when PMP controls access.

The producer must provide a valid Direct-mode stvec/mtvec base with a mapped executable synchronous-exception handler until the kernel installs its own trap vector. The base must be 4-byte aligned and executable. In the initial profiles, SIE/MIE and the individual current-level interrupt-enable register (sie/mie) are zero; pending bits may remain set but must not be delivered before the kernel installs its trap policy. Global interrupt masking does not prevent synchronous exceptions or all platform-routed events. Delegated events must have a valid current-level handler; non-delegated events must have an identified higher-level/platform authority with a valid handler and resource-lifetime contract. A platform NMI facility, if implemented, is not masked by SIE/MIE and must be handled by the machine/platform authority; the binding must state whether NMI can reach the current privilege level and identify the handler and its lifetime. The producer must not claim that clearing SIE/MIE disables NMI or every platform event. The kernel must establish its own trap vector and interrupt policy before enabling interrupts; it must not depend on a firmware trap handler unless an explicit platform service profile requires it.

### 7.7. Memory ordering and cache coherence

The base RISC-V architecture defines memory-ordering primitives but does not require every implementation to have identical cache topology or device-coherency behavior.

The binding must describe the platform's coherency assumptions, including whether CPU harts observe coherent memory and whether DMA agents are coherent. Platform-specific cache-management operations and I/O ordering requirements belong in platform bindings.

The producer must ensure that the kernel image and handoff writes are visible to the boot hart before transfer. The kernel must use the appropriate architectural fences and platform mechanisms when establishing its own memory and device access policy.

### 7.8. Floating-point and vector state

The binding must describe the implemented and enabled state of floating-point and vector extensions, including relevant status fields and context-management expectations. In particular, extension presence, current privilege-level access, and whether the initial register state is valid for use must be reported separately.

The initial conservative profile requires FS and VS status fields to be Off (0) for every implemented F/D/V extension at entry; absent extensions have zero corresponding status fields. The kernel must establish its own policy and initialize state before using optional floating-point or vector facilities. Vector length and state size must be represented as capabilities where the vector extension is available.

### 7.9. Hart identity and secondary harts

RISC-V processor identity is based on hart identifiers in the platform-defined namespace. Hart IDs must not be assumed dense, zero-based, or interchangeable with kernel logical CPU indices.

The boot hart must be identified and correlated with the common Processor Model. The handoff should describe the hart-ID namespace and any platform constraints on valid identifiers.

Secondary-hart startup may use SBI, a platform-specific mechanism, a firmware-mediated protocol, or an implementation-defined release mechanism. The common model describes readiness; the platform binding describes the actual startup authority and mechanism.

A generic UBS consumer must not assume that SBI is available unless the selected platform profile explicitly declares it.

### 7.10. ISA profile and memory-access baseline

The UBS ISA_PROFILE_ID registry is distinct from RISC-V architectural encodings: 1 RV64I_M_MODE_BASE, 2 RV64I_S_MODE_BASE, 3 RVA20S64, 4 RVA22S64, 5 RVA23S64, 6 RVA20U64, 7 RVA22U64, and 8 RVA23U64. The S64 and U64 families MUST NOT be interchanged. S-mode kernel entry must use the baseline S-mode value or an S-capable RVA profile; U-profile values do not guarantee supervisor mode or supervisor extensions. M-mode entry must use the M-mode baseline or a separately registered M-mode profile.

For the initial M-mode profile, mstatus.MPRV must be zero and mstatus.MPP must be M (3). The platform binding must guarantee that PMP/PMA permissions permit access to every mandatory kernel, handoff, stack, translation, and trap-handler resource. An RDR declaration alone does not override PMP/PMA denial. For S-mode entry, the M-mode authority must establish the corresponding PMP permissions and retain them until the kernel has installed its own memory-protection policy.

### 7.11. Validation

The consumer must validate privilege mode, translation mode, addressability, stack alignment, interrupt and delegation assumptions, required ISA extensions, and the boot-hart identity before relying on the handoff.

## 8. Cross-architecture comparison

The following table summarizes semantic correspondences. It does not imply that the mechanisms are interchangeable.

| Concern | x86_64 | AArch64 | RISC-V64 |
|---|---|---|---|
| Primary privilege description | CPL and long-mode state | Exception level and security state | U/S/M privilege mode and virtualization state |
| Translation control | CR0/CR3/CR4 and EFER-related state | Translation regime and translation control registers | satp and, where applicable, virtualization translation state |
| Boot processor identity | Platform/APIC identity | Architecture affinity identity | Hart ID |
| Interrupt masking | IF and non-maskable event constraints | DAIF and exception routing | sstatus/sie and delegation state |
| Exception entry | IDT and descriptor state | VBAR_ELx and exception-level routing | stvec/mtvec and delegation |
| Secondary startup | Platform/APIC startup mechanisms | PSCI, spin-table, or platform mechanism | SBI or platform mechanism |
| Optional vector state | SSE/AVX families | FP/SIMD, SVE, SME | F/D/V and other extensions |

## 9. Architecture-to-common-model mapping

Architecture bindings must preserve the common model's semantics:

- **Handoff Data Model:** architecture binding identity, entry profile, handoff-root reference, and architecture-specific records are typed and versioned records with explicit criticality.
- **Memory and Resource Model:** page tables, stacks, handoff storage, kernel image, firmware tables, and device regions are canonical resources with physical extents, ownership, access rights, and lifetime.
- **Processor and Execution Model:** hardware processor identifiers remain in their native namespace; boot-processor correlation and startup readiness are explicit.
- **Device and Platform Model:** interrupt controllers, timers, IOMMUs, coherency domains, and startup facilities are platform resources, not universal architecture assumptions.
- **Artifacts and Boot Modules Model:** image format, load address, relocation, and payload representation remain artifact properties; architecture binding describes only execution compatibility and entry state.
- **Security and Trust Model:** architecture security capabilities and active state are distinct; platform evidence retains its provenance and trust scope.

## 10. Platform bindings versus architecture bindings

An architecture binding describes processor-defined behavior. A platform binding describes how a particular machine or virtual platform realizes that behavior.

Examples of platform-specific concerns include:

- ACPI or Device Tree discovery;
- interrupt-controller implementation and routing;
- timer hardware and clock sources;
- IOMMU topology and DMA coherency;
- power, reset, and secondary-processor release mechanisms;
- firmware services and their availability;
- physical address map and memory encryption;
- platform-specific security processors and measurement facilities.

A platform binding may refine an architecture binding but must not contradict its guarantees. It must identify the platform profile and the source of each guarantee.

A device or facility being architecturally possible does not mean that it exists on a particular platform.

## 11. Conformance and validation

A producer claiming conformance to an architecture binding must:

1. identify the architecture and binding revision;
2. select a supported entry profile;
3. satisfy all mandatory entry-state requirements of that profile;
4. provide the required boot-processor and handoff-root information;
5. describe address translation and stack state;
6. accurately report optional capabilities and active control state;
7. provide the common resource ownership and lifetime guarantees;
8. avoid relying on undocumented firmware or loader services after transfer.

A consumer claiming conformance must:

1. validate architecture identity and binding revision;
2. reject unsupported mandatory entry profiles;
3. validate all required handoff references and memory ranges;
4. establish its own exception, interrupt, memory, and processor-management state;
5. avoid using optional architectural extensions before validating and enabling them;
6. respect the distinction between capability, configured state, and active state;
7. avoid assuming dense hardware processor identifiers;
8. handle unknown optional architecture records according to the common extension rules.

Conformance testing must include both valid and adversarial inputs: unsupported profiles, inconsistent translation claims, inaccessible handoff regions, invalid stacks, unknown processor identifiers, contradictory capability/state reports, and malformed architecture-specific records.

## 12. Remaining architecture ABI decisions

The ABI design document now proposes common root-register conventions, boot-processor correlation, entry-profile identifiers, stack alignment, and fixed architecture-state wire blocks for x86_64, AArch64, and RISC-V64. These are candidate ABI 1.0 definitions, not frozen architecture contracts.

The following work remains before those candidate definitions can be frozen:

- verify every encoded register and bit interpretation against the applicable architecture manuals and supported revision baseline;
- finalize profile-specific register clobber/preservation rules and the exact state that must be initialized by the kernel;
- finalize physical/virtual address-width, page-table coverage, memory-type, cache-maintenance, and serialization constraints for each profile;
- define optional debug, performance-monitoring, and extension-state handling where a supported profile needs it;
- define secondary-processor startup interfaces and mailbox formats;
- define platform-specific interrupt routing, firmware services, and interactions with platform ABIs.

These details must be based on architecture manuals and platform standards and validated with independent producer and consumer implementations. They must not be guessed from one bootloader.

## 13. Status

This document defines the normative architecture-specific semantic requirements for x86_64, AArch64, and RISC-V64 CHP entry. Candidate wire encodings and entry profiles are proposed in [UBS Binary ABI Design](abi-design.md), but they are not frozen. The ABI MUST preserve every semantic requirement in this document.

## 14. Normative architecture-binding requirements

The common entry descriptor is defined in [CHP Mandatory Semantic Schema](chp-mandatory-semantic-schema.md).

- **UBS-ARCH-001:** Every CHP handoff MUST select exactly one supported architecture binding and entry-profile revision.
- **UBS-ARCH-002:** A binding MUST define root-passing convention, entry semantics, stack, privilege/mode, translation, and required initial control/register state.
- **UBS-ARCH-003:** The binding MUST define address-space interpretation of the root and entry references; dereference MUST wait until access/translation conditions are satisfied.
- **UBS-ARCH-004:** Cache maintenance, coherency, barriers, and instruction synchronization required for handoff data/code MUST be specified.
- **UBS-ARCH-005:** Interrupt/exception guarantees MUST enumerate masked, enabled, and still-possible event classes; one mask bit MUST NOT imply all events are masked.
- **UBS-ARCH-006:** FP/SIMD/vector presence, permission/trap state, and initial-state validity MUST be distinct.
- **UBS-ARCH-007:** The binding MUST define executing-processor identification and correlation with the mandatory boot identity.
- **UBS-ARCH-008:** The producer MUST establish actual machine state before transfer; metadata cannot waive a failed precondition.
- **UBS-ARCH-009:** Secondary startup is optional unless separately profiled; if advertised, mechanism, state, resources, ownership, synchronization, and failure behavior MUST be defined.
- **UBS-ARCH-010:** Architecture-specific exceptions to generic assumptions MUST be explicit for x86_64, AArch64, and RISC-V64.
- **UBS-ARCH-011:** Entry conformance MUST be tested on the actual entry path, not inferred from metadata alone.
- **UBS-ARCH-012:** Exact registers, encodings, and transition sequences remain ABI supplement requirements; independent binary interoperability MUST NOT be claimed before they are frozen.
