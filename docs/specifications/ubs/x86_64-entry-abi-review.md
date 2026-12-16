# x86_64 Entry ABI Cross-Review

**Review status:** Partial; CR0/CR3/CR4/EFER and descriptor/exception cross-review findings recorded; critical contract gaps corrected  
**Reviewed supplement:** x86_64 Entry ABI Supplement 0.1, updated through 0.5  
**Target profile:** `X86_64_LONG_MODE_CPL0_BARE_METAL`  
**Purpose:** Record externally verified architectural findings. This review is not a complete certification of the profile.

## 1. Confirmed finding — CR4.MCE contradicted the #MC contract

**Severity:** Critical

Supplement 0.1 required all CR4 bits other than PAE, LA57, PCIDE, SMEP, and SMAP to be zero. That implicitly forced CR4.MCE (bit 6) to zero. The same supplement required an early machine-check handler and stated that machine checks are delivered through vector 18.

Intel's SDM defines CR4.MCE as Machine-Check Enable: setting it enables the machine-check exception, and clearing it disables that exception. AMD's APM gives the same architectural behavior. Thus the previous profile disabled the very exception path it claimed to provide.

**Correction in supplement 0.2:**
- CR4.MCE MUST be 1.
- CPUID.01H:EDX.MCE (bit 7) MUST report machine-check exception support.
- The allowed non-zero CR4 bits are now PAE, MCE, LA57, PCIDE, SMEP, and SMAP, subject to the existing profile-specific conditions.
- The text distinguishes enabling architectural #MC delivery from enabling every individual machine-check reporting source/bank. The profile does not promise that every hardware fault source is configured to report.

Sources:
- Intel SDM Volume 3A, December 2024, CR4.MCE: https://cdrdv2-public.intel.com/843836/325384-sdm-vol-3abcd-dec-24.pdf
- AMD64 APM Volume 2, Revision 3.42, March 2024: https://www.amd.com/content/dam/amd/en/documents/processor-tech-docs/programmer-references/24593.pdf

## 2. CR0 reserved-bit semantics

AMD APM Volume 2, Section 3.1.1, distinguishes CR0[63:32] (MBZ) from low reserved fields at bits 28:19, 17, and 15:6, which are marked "do not change". It explicitly directs software to preserve the values observed on a prior CR0 read and not rely on those reserved values. Intel SDM Volume 3A states that reserved CR0 bits must be written as zero.

The common producer rule in supplement 0.3 is therefore conservative:
- CR0[63:32] MUST be zero.
- The producer MUST preserve the low reserved fields as read before changing CR0 and MUST NOT normalize them.
- The consumer MUST ignore those low reserved positions and validate only architecturally defined CR0 fields.
- No reserved bit may be treated as a capability or state indicator.

This avoids requiring an AMD producer to modify fields the AMD manual says not to change, while still complying with Intel's zero-write rule on Intel processors.

## 3. CR3 and LAM closure

The Intel SDM now defines CR3.LAM_U48 and CR3.LAM_U57 controls for user-pointer masking. The prior supplement described CR3 address and PCID decoding but did not exclude these newer CR3 controls. It also did not define a baseline value for CR3.PWT/PCD when PCIDE is clear.

Supplement 0.3 now requires:
- CR3.LAM_U48=0 and CR3.LAM_U57=0.
- CR4.LAM_SUP=0.
- CR3.PWT=0 and CR3.PCD=0 when PCIDE=0; CR3[11:5]=0 in that mode.
- PCID is preserved as CR3[11:0] only when PCIDE=1; enabling PCIDE must obey the architectural transition precondition that CR3[11:0] is zero at the transition.
- CR3 bit 63 is zero in the stored register snapshot; the MOV-to-CR3 no-flush input bit is not persistent register state.

These rules deliberately exclude Linear Address Masking from the first ABI profile so that the published canonical-address checks remain literal and deterministic.

## 4. Feature-state capability gates

Supplement 0.3 adds CPUID gates for any enabled optional translation feature:
- LA57 requires CPUID leaf 7 subleaf 0 ECX[16].
- PCID requires CPUID leaf 1 ECX[17].
- SMEP requires CPUID leaf 7 subleaf 0 EBX[7].
- SMAP requires CPUID leaf 7 subleaf 0 EBX[20].
- NXE requires extended CPUID leaf 0x80000001 EDX[20].
- Long mode requires extended CPUID leaf 0x80000001 EDX[29].

The producer must check maximum supported CPUID leaves before querying them. A disabled feature does not need to be supported; an enabled feature must be both supported and active. Vendor-specific feature enumeration must be followed where the architecture manuals define a vendor-specific qualification.

## 5. EFER vendor-defined fields

Intel's IA32_EFER baseline exposes SCE, LME, LMA, and NXE. AMD APM Volume 2 defines additional EFER controls, including SVME, LMSLE, FFXSR, TCE, and newer model-dependent controls. Supplement 0.3 explicitly requires all vendor-defined writable EFER feature bits outside LME/LMA/NXE to be zero for this baseline. LMA is hardware-maintained status and is observed, not enabled by software.

This is intentionally stricter than merely clearing the Intel-defined bits, and prevents an AMD producer from handing off with SVM or AMD-specific EFER behavior silently enabled.

## 6. PAT/MTRR and memory-encryption review

**Severity:** High; ABI-freeze blocker

The prior supplement reported IA32_PAT and a three-state MTRR flag, but that pair is not sufficient to derive the effective memory type of each resource. PAT contributes a per-mapping selector, while MTRRs or a virtual-platform mechanism contribute the physical-region type. The resulting type is the combination of both. PAT entries are 8-bit fields; the architecturally valid encodings are UC (0), WC (1), WT (4), WP (5), WB (6), and UC- (7), with 2 and 3 reserved. The power-up/reset PAT value is 0x0007040600070406, but a loader must report the actual MSR.

Supplement 0.4 now:
- requires valid PAT encodings and PAT entry 0 = WB;
- requires active page-table pages to have a known effective type and records that result per resource;
- requires one critical effective CACHE_POLICY per relevant memory/MMIO RDR, and requires RDR ranges to be split where effective type changes;
- prohibits conflicting cacheability aliases;
- makes clear that MTRR_STATE is status only, not an MTRR map;
- requires producers to calculate the effective type using vendor MTRR precedence/combination rules or the selected virtual-platform contract;
- permits omission of raw MTRR MSR snapshots only because per-resource effective cache policy is carried as the normative result.

The PAT selection depends on PWT/PCD and, for mapped pages, the PAT bit in the leaf mapping entry. Page-walk accesses also have their own PAT selection. Therefore, recording IA32_PAT without constraining page-table entries and without describing the effective result for each resource is insufficient. PAT entry 0 is required to be WB, but this does not force the effective page-table type to WB: when MTRRs are disabled, Intel specifies UC for physical memory, which takes precedence in the effective type. Intel explicitly warns that aliases of one physical page with different memory types are unsupported and may cause undefined behavior. AMD also documents undefined cases for certain MTRR overlaps and large pages crossing MTRR regions.

**Physical-address width correction:** PHYSICAL_ADDRESS_BITS now means the effective usable width of the address namespace represented by the handoff's physical locators, not the raw CPUID maximum. AMD SME/SEV reports the C-bit position in CPUID.8000001FH:EBX[5:0] and physical-address reduction in EBX[11:6]. Intel documents a reduction of MAXPHYADDR by IA32_TME_ACTIVATE[39:36] outside SEAM when TME is configured. These inputs must be applied before the producer emits the usable width.

**Encryption handoff limitation:** the current 128-byte x86 architecture-state block has no fields for C-bit/KeyID scheme, metadata bit positions, normalization, or reconstruction. RDR ENCRYPTION_STATE is only an enum and cannot carry that complete address-encoding contract. Supplement 0.4 therefore explicitly fails closed when encryption/KeyID address encoding is active unless a registered platform binding and machine-readable handoff representation supply the complete rule. This is a deliberate scope limit, not an assumption that encrypted systems do not exist.

Sources:
- Intel SDM Vol. 3A, February 2026, paging/memory types and TME/MAXPHYADDR: https://cdrdv2-public.intel.com/874249/253668-090-sdm-vol-3a.pdf
- Intel SDM combined Volumes, PAT entry encodings and reset value: https://cdrdv2-public.intel.com/825743/325462-sdm-vol-1-2abcd-3abcd-4.pdf
- Linux kernel documentation, AMD SME/SEV C-bit and physical-address reduction: https://docs.kernel.org/6.14/arch/x86/amd-memory-encryption.html
- AMD64 APM Vol. 2, Publication 24593: https://www.amd.com/content/dam/amd/en/documents/processor-tech-docs/programmer-references/24593.pdf

## 7. UEFI ExitBootServices review

The supplement's central requirements are consistent with UEFI 2.11: the loader obtains the current memory map and passes its matching MapKey to ExitBootServices; after success, Boot Services and device-handle protocols are unavailable. The specification also warns that the map may change between GetMemoryMap and ExitBootServices, and a failed first attempt may leave firmware in a partially shut-down state.

Implementation consequence:
- Keep the interval between final GetMemoryMap and ExitBootServices minimal and perform no allocation or protocol operation in it.
- Handle EFI_INVALID_PARAMETER by reacquiring the map and retrying in accordance with UEFI's restrictions after the first attempt.
- Do not call Boot Services or device-handle protocols after a successful ExitBootServices.
- Preserve EFI runtime memory descriptors even though Runtime Services are outside this initial UBS profile.

Source: UEFI Specification 2.11, Boot Services / ExitBootServices: https://uefi.org/specs/UEFI/2.11/07_Services_Boot_Services.html

## 8. GDT, IDT, TSS, and early exception review

**Severity:** Critical; the previous baseline contained a normative error.

The previous revision allowed TR_SELECTOR=0 and explicitly prohibited IST use. This is not a valid general IA-32e baseline: Intel requires at least one 64-bit TSS after activating IA-32e mode and requires LTR to load TR. Hardware task switching is disabled, but the TSS remains architecturally required and supplies RSPn, ISTn, and the I/O-map base. AMD documents the same long-mode TSS and IST mechanisms.

Supplement 0.5 corrects this and defines a deterministic producer contract:
- normalized GDT layout: null descriptor at 0, flat accessed 64-bit code descriptor at selector 0x08, 16-byte TSS descriptor at selector 0x10;
- LTR must execute successfully, and the TSS descriptor must be busy (type 0xB) at handoff;
- fixed null SS/DS/ES/FS/GS and null LDTR; FS/GS bases remain zero;
- exact 104-byte TSS layout, exact 0x67 limit, I/O map base 0x68, RSP0 set to the entry stack top;
- dedicated IST stacks for #DF, NMI, #MC, and #PF, with gate IST assignments 1, 2, 3, and 4 respectively;
- all 32 architectural exception entries are 16-byte present DPL0 64-bit interrupt gates (TYPE=0xE), with canonical mapped executable targets;
- handlers are terminal assembly stubs, do not return, do not inspect error-code-dependent frames, do not use FP/SIMD, and do not call firmware or perform port I/O;
- CR4.FRED must remain clear, because FRED changes event-delivery semantics and makes the IDT-only contract incomplete.

The 64-bit interrupt frame is aligned by hardware to 16 bytes in IA-32e mode; SS:RSP is pushed unconditionally. The TSS I/O-map base at 0x68 with a 0x67 limit means no I/O bitmap is present: this denies I/O to CPL>IOPL, but CPL0 with IOPL=0 remains permitted by the CPL<=IOPL rule. The fatal non-returning handler design deliberately avoids depending on the vector-specific error-code frame layout. The kernel must install its own TSS and RSP0 before a privilege transition, and an explicit bitmap policy before granting any lower-privilege port-I/O access.

The GDT and IDT must be readable and mapped; the TSS must be readable; the entry and IST stacks must be writable. Each object and stack has explicit RDR coverage and lifetime through replacement by Auren. For the GUEST profile, hypervisor-delivered exceptions such as #VE and #VC require an additional virtual-platform contract and cannot be silently treated as ordinary fatal bare-metal exceptions. The busy TSS descriptor and actual TR selector are checked, so merely writing a descriptor without executing LTR is insufficient.

Sources:
- Intel SDM Vol. 3A, current combined manuals, IA-32e TSS requirement and format: https://cdrdv2-public.intel.com/874248/325384-090-sdm-vol-3abcd.pdf
- Intel SDM, 64-bit IDT gate layout and frame alignment: https://cdrdv2-public.intel.com/835781/325462-sdm-vol-1-2abcd-3abcd.pdf
- AMD64 APM Vol. 2, long-mode IDT, IST, TSS, and interrupt frames: https://www.amd.com/content/dam/amd/en/documents/processor-tech-docs/programmer-references/24593.pdf
- Intel FRED Specification, CR4.FRED enabling and IDT semantic replacement: https://cdrdv2-public.intel.com/678938/346446-flexible-return-and-event-delivery.pdf

## 9. Remaining mandatory review

The following items have not yet received a complete register-by-register and vendor-by-vendor sign-off. They remain ABI freeze blockers:

1. Verify the CR0 reserved-field preservation rule against additional AMD and Intel processor generations and errata.
2. Verify CR3 physical-address and encryption-bit decoding for AMD SME/SEV and Intel TME/TDX configurations; the generic profile still requires an explicit platform binding for encryption metadata.
3. Add vendor-specific CPUID qualification fixtures for LA57, PCID, SMEP, SMAP, NX, and long mode.
4. Verify the full current AMD EFER field inventory and Intel EFER model-specific extensions against supported processor generations; future vendor-defined bits remain excluded unless explicitly added to a new profile revision.
5. CPUID topology leaf validity and the legacy/x2APIC identity fallback under all supported APIC modes.
6. Validate the CACHE_POLICY registry values and vendor-specific effective-type calculation against Intel and AMD MTRR/PAT combination tables, including all supported generations and virtualized cases.
7. Independently verify the normalized GDT/TSS/IDT descriptor byte encodings and the selected IST stack policy against additional Intel/AMD generations and errata.
8. Debug-register, CET, PKRU/PKRS, and other hidden-state requirements.
9. UEFI x64 calling convention and post-ExitBootServices transition sequence on real firmware.
10. Actual first-instruction verification of RDI, RSP, RFLAGS, CR state, descriptor state, and #MC/NMI gates in QEMU/OVMF and hardware.

## 10. Decision

The CR4.MCE contradiction is corrected in supplement 0.2. Supplement 0.4 closes the semantic gap between raw PAT/MTRR state and per-resource effective cache policy, and defines a fail-closed boundary for encrypted-address metadata. Supplement 0.5 corrects the missing mandatory long-mode TSS/LTR requirement and defines exact GDT, TSS, IDT, IST, and FRED-disabled entry semantics. These corrections do not approve ABI freeze or prove hardware conformance. The next gate is a complete manual review followed by compile-time assertions, negative/positive conformance fixtures, and emulator execution tests.
