# x86_64 Entry ABI Cross-Review

**Review status:** Partial; one critical contradiction corrected  
**Reviewed supplement:** x86_64 Entry ABI Supplement 0.1, updated to 0.2  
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
- Intel 64 and IA-32 Architectures Software Developer's Manual, CR4.MCE definition: https://cdrdv2-public.intel.com/874240/325462-090-sdm-vol-1-2abcd-3abcd-4.pdf
- AMD64 Architecture Programmer's Manual, Volume 2, CR4.MCE definition: https://www.scs.stanford.edu/~zyedidia/docs/x86/amd-manual.pdf

## 2. UEFI ExitBootServices review

The supplement's central requirements are consistent with UEFI 2.11: the loader obtains the current memory map and passes its matching MapKey to ExitBootServices; after success, Boot Services and device-handle protocols are unavailable. The specification also warns that the map may change between GetMemoryMap and ExitBootServices, and a failed first attempt may leave firmware in a partially shut-down state.

Implementation consequence:
- Keep the interval between final GetMemoryMap and ExitBootServices minimal and perform no allocation or protocol operation in it.
- Handle EFI_INVALID_PARAMETER by reacquiring the map and retrying in accordance with UEFI's restrictions after the first attempt.
- Do not call Boot Services or device-handle protocols after a successful ExitBootServices.
- Preserve EFI runtime memory descriptors even though Runtime Services are outside this initial UBS profile.

Source: UEFI Specification 2.11, Boot Services / ExitBootServices: https://uefi.org/specs/UEFI/2.11/07_Services_Boot_Services.html

## 3. Remaining mandatory review

The following items have not yet received a complete register-by-register and vendor-by-vendor sign-off. They remain ABI freeze blockers:

1. CR0 fixed/reserved bits and exact writable mask across supported Intel and AMD generations.
2. CR3 address-field decoding, PCID/PWT/PCD handling, MAXPHYADDR, and platform memory-encryption C-bit treatment.
3. CR4 feature availability and transition preconditions for PCIDE, LA57, SMEP, and SMAP.
4. EFER defined-bit differences and writable/read-only behavior across Intel and AMD.
5. CPUID topology leaf validity and the legacy/x2APIC identity fallback under all supported APIC modes.
6. PAT/MTRR consistency, reserved encodings, and effective memory-type calculation.
7. Descriptor-table, null-SS, TR, IDT gate, and exception-delivery corner cases.
8. Debug-register, CET, PKRU/PKRS, and other hidden-state requirements.
9. UEFI x64 calling convention and post-ExitBootServices transition sequence on real firmware.
10. Actual first-instruction verification of RDI, RSP, RFLAGS, CR state, descriptor state, and #MC/NMI gates in QEMU/OVMF and hardware.

## 4. Decision

The CR4.MCE contradiction is corrected in supplement 0.2. This removes one critical internal inconsistency but does not approve ABI freeze or prove hardware conformance. The next gate is a complete manual review followed by compile-time assertions, negative/positive conformance fixtures, and emulator execution tests.
