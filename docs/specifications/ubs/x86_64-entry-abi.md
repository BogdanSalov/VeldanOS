# UBS x86_64 Entry ABI Supplement

**Document version:** 0.5  
**Status:** Implementation baseline; not yet an independently interoperable frozen ABI  
**Parent ABI:** UBS Binary ABI Design, draft 0.6  
**Architecture binding:** x86_64, binding revision candidate 1  
**Initial implementation target:** `X86_64_LONG_MODE_CPL0_BARE_METAL`

## 1. Purpose and scope

This supplement closes the x86_64 wire representation and first-kernel-instruction contract needed by the initial UEFI producer. It supplements the common UBS root, record framing, seven core record schemas, and semantic rules; it does not redefine them.

The initial UEFI loader implements only the bare-metal profile. Document revision 0.2 corrects the CR4.MCE requirement discovered during the Intel/AMD cross-review. The guest profile shares the register-block layout but additionally requires a virtual-platform contract for guest-physical width, guest-visible address spaces, APIC identity, and any virtualized NMI/platform routing. A bare-metal producer MUST NOT emit the guest profile, and a guest producer MUST NOT claim the bare-metal profile.

This supplement is versioned separately because the parent ABI remains draft 0.6. It is not a claim that all x86-64 implementations or platforms are interoperable.

## 2. Common wire prerequisites

The common wire format remains little-endian. The root header is 72 bytes, each common record header is 24 bytes, and every record begins at an 8-byte-aligned root-relative offset. No native Rust/C layout or implicit padding is part of the wire contract.

The mandatory Entry Profile Descriptor (EPD) has:
- common payload: record offsets [24,160), 136 bytes;
- architecture-state block: record offsets [160,288), exactly 128 bytes;
- minimum record size: 288 bytes.

For x86_64, `architecture_state_kind = 1` and `architecture_state_size = 128`. The architecture-state block is encoded as the following fixed byte layout. All multi-byte values are little-endian.

| Block offset | Record offset | Size | Field | Encoding |
|---:|---:|---:|---|---|
| 0 | 160 | 8 | CR0 | Raw value read from CR0 at entry |
| 8 | 168 | 8 | CR3 | Raw value read from CR3 at entry |
| 16 | 176 | 8 | CR4 | Raw value read from CR4 at entry |
| 24 | 184 | 8 | EFER | Raw IA32_EFER value at entry |
| 32 | 192 | 8 | RFLAGS | RFLAGS value at entry |
| 40 | 200 | 8 | GDTR_BASE | Base loaded in GDTR |
| 48 | 208 | 8 | IDTR_BASE | Base loaded in IDTR |
| 56 | 216 | 2 | GDTR_LIMIT | Limit loaded in GDTR |
| 58 | 218 | 2 | IDTR_LIMIT | Limit loaded in IDTR |
| 60 | 220 | 2 | CS_SELECTOR | Visible CS selector |
| 62 | 222 | 2 | SS_SELECTOR | Visible SS selector |
| 64 | 224 | 2 | DS_SELECTOR | Visible DS selector |
| 66 | 226 | 2 | ES_SELECTOR | Visible ES selector |
| 68 | 228 | 2 | FS_SELECTOR | Visible FS selector |
| 70 | 230 | 2 | GS_SELECTOR | Visible GS selector |
| 72 | 232 | 2 | TR_SELECTOR | Visible task-register selector |
| 74 | 234 | 2 | PAGING_MODE | 1 = four-level; 2 = five-level |
| 76 | 236 | 1 | PHYSICAL_ADDRESS_BITS | Effective usable physical/guest-physical address width, excluding platform-reserved encryption/KeyID metadata bits |
| 77 | 237 | 1 | LINEAR_ADDRESS_BITS | Effective linear-address width |
| 78 | 238 | 2 | NX_STATE | 1 = unavailable or disabled; 2 = enabled |
| 80 | 240 | 2 | SMEP_STATE | 1 = unavailable or disabled; 2 = enabled |
| 82 | 242 | 2 | SMAP_STATE | 1 = unavailable or disabled; 2 = enabled |
| 84 | 244 | 2 | PCID_STATE | 1 = disabled; 2 = enabled |
| 86 | 246 | 2 | MTRR_STATE | 1 = disabled; 2 = enabled; 3 = not applicable |
| 88 | 248 | 2 | NMI_ROUTING_STATE | 1 = architectural local delivery; 2 = registered platform route |
| 90 | 250 | 8 | PAT_MSR | Raw IA32_PAT value |
| 98 | 258 | 30 | RESERVED | All bytes MUST be zero |

A producer MUST write every field above, including fields whose state is represented by an enum. Reserved bytes MUST be zero. A consumer MUST reject non-zero reserved bytes, invalid enum values, and contradictions between raw registers and decoded state fields.

The EPD common fields and architecture block MUST describe the state at the first instruction at KAD.entry_address, not an earlier state observed while the loader was executing.

## 3. Profile identity and common EPD fields

The initial profile identifiers remain:
- `0x00010001`: `X86_64_LONG_MODE_CPL0_BARE_METAL`;
- `0x00010002`: `X86_64_LONG_MODE_CPL0_GUEST`.

Both require:
- `architecture_id = X86_64` (candidate value 1);
- architecture-binding revision 1;
- `execution_mode = IA32E_LONG_MODE`;
- `privilege_level = 0`;
- `translation_state = ENABLED`;
- little-endian execution;
- common `address_width_bits = LINEAR_ADDRESS_BITS`;
- `interrupt_state = PROFILE_MASKED_SOURCES`;
- `exception_state = PROFILE_DEFINED_EARLY_EXCEPTION_STATE`;
- `fp_state = NOT_READY_KERNEL_MUST_INITIALIZE`;
- `vector_state = NOT_READY_KERNEL_MUST_INITIALIZE`.

Profile 0x00010001 requires BCR execution_environment BARE_METAL. Profile 0x00010002 requires GUEST. The producer MUST NOT choose a profile based solely on firmware type or a CPUID hypervisor-present bit; it must establish the execution environment from its boot/platform contract.

## 3.1. Boot processor identity

BPIR MUST identify the executing logical processor in the x86 APIC-ID namespace. The producer MUST select the ID as follows:

1. Check CPUID.00H:EAX for the maximum supported basic leaf.
2. If leaf 0x1F is supported and subleaf 0 reports both a non-zero level type (ECX[15:8]) and non-zero logical-processor count (EBX[15:0]), use EDX from that subleaf as the 32-bit x2APIC ID.
3. Otherwise, if leaf 0x0B is supported and subleaf 0 reports both fields non-zero, use EDX from that subleaf.
4. Otherwise, if IA32_APIC_BASE indicates x2APIC mode, read IA32_X2APIC_APICID (MSR 0x802).
5. Otherwise, use CPUID.01H:EBX[31:24], zero-extended to 32 bits.

The resulting identifier MUST be unique within BPIR.scope_id. If the producer cannot establish uniqueness using the applicable platform/APIC contract, it MUST NOT claim this profile. The CPUID leaf-0x01 fallback is valid only when the processor is operating with the legacy 8-bit APIC-ID namespace; it MUST NOT be used as a substitute for a 32-bit x2APIC ID.

## 4. Control-register and flags invariants

### 4.1 CR0

At entry:
- PE (bit 0) MUST be 1;
- MP (bit 1) MUST be 1;
- EM (bit 2) MUST be 0;
- TS (bit 3) MUST be 0;
- ET (bit 4) MUST retain its architectural fixed value 1;
- NE (bit 5) MUST be 1;
- WP (bit 16) MUST be 1;
- AM (bit 18) MUST be 0;
- NW (bit 29) and CD (bit 30) MUST be 0;
- PG (bit 31) MUST be 1.

CR0[63:32] MUST be zero. For CR0 reserved fields in bits 31:0, the producer MUST preserve the values observed before modifying CR0; it MUST NOT attempt to normalize or rewrite those reserved fields. This accommodates the AMD64 rule that reserved CR0 fields at bits 28:19, 17, and 15:6 are not to be changed, while Intel requires reserved bits to be written as zero. A consumer MUST ignore those reserved low-bit positions when validating the snapshot and MUST validate only the defined CR0 fields listed above plus CR0[63:32]=0. The producer MUST NOT use a reserved CR0 bit as a feature indicator.

### 4.2 CR4

PAE (bit 5) MUST be 1, and CPUID.01H:EDX.PAE (bit 6) MUST report support. MCE (bit 6) MUST be 1, and the executing processor MUST report machine-check exception support through CPUID.01H:EDX.MCE (bit 7). LA57 (bit 12) MUST be 0 for four-level paging and 1 for five-level paging. PCIDE (bit 17) MUST agree with PCID_STATE. SMEP (bit 20) and SMAP (bit 21) MUST agree with their respective state fields. CET (bit 23), PKE (bit 22), and PKS (bit 24) MUST be 0 for both initial profiles.

For the initial baseline, every CR4 bit other than PAE, MCE, LA57, PCIDE, SMEP, and SMAP MUST be zero unless a future explicitly versioned profile defines it. In particular, CR4.LAM_SUP MUST be zero. If LA57=1, CPUID.(EAX=07H,ECX=0):ECX.LA57 (bit 16) MUST report support. If PCIDE=1, CPUID.01H:ECX.PCID (bit 17) MUST report support. If SMEP=1, CPUID.(EAX=07H,ECX=0):EBX.SMEP (bit 7) MUST report support. If SMAP=1, CPUID.(EAX=07H,ECX=0):EBX.SMAP (bit 20) MUST report support. The producer MUST check the maximum basic CPUID leaf before querying leaf 7 and MUST use the vendor-defined architectural feature enumeration for the executing CPU. A state field MUST NOT claim ENABLED merely because a CR4 bit can be read as set. In particular PGE, PSE, OSFXSR, OSXMMEXCPT, OSXSAVE, FSGSBASE, UMIP, VMXE, and SMXE are clear at entry. CR4.MCE=1 enables delivery of the architectural machine-check exception mechanism; it does not assert that every physical error source or MCA reporting bank is enabled. The kernel entry stub is responsible for enabling facilities it intends to use after establishing its own policy. This rule makes the raw CR4 value fully checkable rather than relying on an open-ended interpretation of unspecified bits.

### 4.3 EFER and NX

EFER.LME (bit 8) and EFER.LMA (bit 10) MUST be 1. NX_STATE MUST be 2 exactly when EFER.NXE (bit 11) is 1; otherwise NX_STATE MUST be 1. If EFER.NXE=1, CPUID.80000001H:EDX.NX (bit 20) MUST report support. EFER.SCE MUST be zero. For the initial baseline, every other vendor-defined writable EFER feature bit MUST be zero, including AMD-defined SVME, LMSLE, FFXSR, TCE, MCOMMIT, INTWB, UAIE, and AIBRSE where implemented. All architecturally reserved EFER bits MUST retain their architecturally defined read-as-zero or must-be-zero values. EFER.LMA is hardware-maintained status: the producer MUST observe it as 1 and MUST NOT claim to have independently enabled it by writing the LMA bit. EFER is reported as an actual register value, not as a list of processor capabilities.

### 4.4 RFLAGS

RFLAGS MUST equal `0x0000000000000002` at the first kernel instruction. Thus IF, TF, DF, NT, RF, VM, IOPL, AC, arithmetic status flags, and all other modifiable flags are clear; the architectural fixed bit 1 is set. This is stronger and less ambiguous than checking only a subset of flags.

The producer MUST establish this value after its last operation that can modify flags and immediately before the non-returning transfer, except for the transfer instruction itself, which does not modify RFLAGS.

## 5. Paging mode, CR3, and address widths

PAGING_MODE MUST be 1 or 2:
- 1 means four-level IA-32e paging, CR4.LA57=0, LINEAR_ADDRESS_BITS=48;
- 2 means five-level IA-32e paging, CR4.LA57=1, LINEAR_ADDRESS_BITS=57.

The processor/virtual CPU MUST support the selected mode. Four-level paging requires CPUID.80000001H:EDX.LM=1 and the architectural PAE capability; five-level paging additionally requires CPUID.(EAX=07H,ECX=0):ECX.LA57=1. The producer MUST check the maximum basic and extended CPUID leaves before querying them. The producer MUST derive the effective usable physical-address width for the active execution context, not copy the raw CPUID width blindly. CPUID.80000008H:EAX[7:0] is the architectural maximum-width input, subject to architecture-defined reductions and platform-reserved address metadata. On AMD systems where SME/SEV memory encryption is enabled, CPUID.8000001FH:EBX[11:6] reports the physical-address-width reduction associated with memory encryption; on Intel systems with TME configured, IA32_TME_ACTIVATE[39:36] reduces MAXPHYADDR outside SEAM. The producer MUST apply the relevant vendor rules and any selected platform contract before emitting PHYSICAL_ADDRESS_BITS. If the resulting width or address encoding cannot be established reliably, the producer MUST NOT claim this profile.

For the bare-metal profile, PHYSICAL_ADDRESS_BITS is the effective usable system physical-address width available to ordinary physical locators after excluding any address bits reserved for encryption/key metadata. It is not necessarily identical to CPUID.80000008H:EAX[7:0]. For the guest profile, it is the guest-physical width exposed to the guest; host-side reductions, KeyID fields, C-bits, and physical-address metadata MUST NOT be imported into the guest width. Every resource extent and page-table address in the relevant address space MUST fit the emitted width. Host physical addresses, host encryption metadata, and host page tables MUST NOT appear in a guest handoff.

CR3 is the raw register value read at entry. The translation root base is decoded from the CR3 physical-address field using the effective physical-address width and the selected paging mode. Low CR3 bits are control/PCID bits, not part of the root base. With PCIDE clear, CR3.PWT (bit 3) and CR3.PCD (bit 4) MUST both be zero in this baseline; CR3[11:5] MUST be zero. With PCIDE set, CR3[11:0] encode the active PCID and MUST be reported unchanged in raw CR3; the producer MUST have established PCIDE only after IA-32e mode was active and CR3[11:0] was zero, as required by the architectural transition rules. CR3 bit 63 is not part of the stored register state and MUST be zero. On processors implementing Intel Linear Address Masking, CR3.LAM_U48 (bit 62) and CR3.LAM_U57 (bit 61) MUST both be zero. CR4.LAM_SUP MUST also be zero; LAM is outside this baseline. The producer MUST validate all remaining reserved CR3 bits and MUST apply any registered platform encryption-bit rule before correlating the root with an RDR. A platform that uses an address encryption bit or KeyID bits MUST define how the metadata is represented in CR3 and paging-structure entries, how it is removed from normalized physical locators, and how the kernel reconstructs it for future mappings. The initial x86_64 profile MUST reject an active encryption/KeyID configuration unless a registered platform binding and corresponding handoff metadata explicitly provide this complete rule; the producer MUST NOT silently strip or expose the metadata.

The EPD translation_root_address MUST equal the decoded root base. translation_root_resource_id MUST identify the RDR covering the complete root table page. The translation_resources set MUST include every page-table page reachable from every active kernel-visible translation root, deduplicated by resource_id and sorted ascending as required by the common ABI. Every such table page MUST remain readable and mapped for the declared lifetime. The producer MUST NOT claim the profile if it cannot establish the complete active translation-resource set.

## 6. Decoded state fields

The following fields report active state, not capability:

- NX_STATE: 1 means NX enforcement is unavailable or disabled; 2 means EFER.NXE is enabled.
- SMEP_STATE: 1 means SMEP is unavailable or disabled; 2 means CR4.SMEP is enabled.
- SMAP_STATE: 1 means SMAP is unavailable or disabled; 2 means CR4.SMAP is enabled.
- PCID_STATE: 1 means CR4.PCIDE is clear; 2 means CR4.PCIDE is set.
- MTRR_STATE: 1 means MTRRs are supported but disabled by IA32_MTRR_DEF_TYPE.E; 2 means MTRRs are enabled; 3 means MTRRs are not applicable because the processor/virtual CPU does not expose the facility.
- NMI_ROUTING_STATE: 1 means an NMI accepted by the local processor is delivered through architectural vector 2; 2 means a selected registered platform contract defines additional or different source routing and its authority/lifetime.

Initial profiles MUST NOT use an unknown NMI-routing state. Value 1 does not assert that every physical NMI source on a platform is enabled or routed; it identifies the local architectural exception delivery. Any platform route that remains relevant to the kernel MUST be covered by a selected platform contract.

PAT_MSR is the actual IA32_PAT value. MTRR_STATE alone does not describe effective memory types. The producer MUST ensure that page-table PAT/PWT/PCD and platform MTRR configuration are mutually valid for all resources it exposes. RDR CACHE_POLICY attributes describe the effective type after combining the page-table PAT selection with the applicable MTRR or virtual-platform memory type. They are not a copy of the PAT entry or raw MTRR type. Any platform memory-encryption contract remains authoritative for address interpretation.


### 6.1. PAT, MTRRs, effective memory types, and encrypted addresses

The initial x86_64 profiles execute with IA-32e four-level or five-level paging; PAT is architecturally available in these paging modes. PAT_MSR MUST be read from IA32_PAT (MSR 0x277) at the final handoff state. It consists of eight independent 8-bit entries, with entry *i* in bits [8*i+7:8*i]. For each entry, bits [7:3] MUST be zero and the low three bits MUST use one of the defined memory-type encodings: 0 = UC, 1 = WC, 4 = WT, 5 = WP, 6 = WB, or 7 = UC-. Encodings 2 and 3 are invalid. The reset value is 0x0007040600070406, but a producer MUST report the actual value and MUST NOT assume reset defaults.

For the initial profile, PAT entry 0 MUST be WB. The producer MUST encode paging-structure references so that their page-walk PAT selection is entry 0 (including PCD=0 and PWT=0 in the relevant parent entries); the kernel MUST NOT assume that a raw PAT entry alone proves the effective type. The effective type of each active page-table page is still the combination of PAT entry 0 and the applicable MTRR/virtual-platform type, and MUST be represented by the corresponding RDR CACHE_POLICY. In particular, when MTRRs are disabled, the architectural MTRR result is UC for physical memory; the profile MUST NOT claim that PAT entry 0 overrides this. The producer MUST reject a PAT value with invalid entry encodings. If it changes IA32_PAT to establish the required PAT0 value, it MUST use the vendor-prescribed cache/TLB synchronization sequence on every relevant logical processor before relying on the new mapping types; if it cannot establish that synchronization, it MUST reject the profile rather than assume the write is immediately coherent.

MTRR_STATE reports only whether MTRRs are disabled, enabled, or not exposed. When MTRRs are enabled, the producer MUST evaluate the applicable fixed-range and variable-range MTRRs, default type, valid masks, overlap precedence, and the PAT selection for every resource whose memory type matters to the kernel. It MUST apply the executing vendor's architectural combination rules; undefined or implementation-dependent combinations MUST NOT be guessed. When MTRRs are disabled, the producer MUST use UC as the MTRR memory type for physical memory, then apply the architecture-defined PAT/MTRR combination rules. When MTRRs are not exposed (including a guest whose effective type is governed by a virtual platform such as EPT), the selected platform contract MUST define the effective-type calculation.

Every x86 RDR that describes a MEMORY or memory-mapped DEVICE resource and whose cacheability affects kernel mappings MUST carry exactly one CRITICAL CACHE_POLICY attribute using the common cache-policy registry. The value MUST identify the effective memory type for the entire RDR extent, after the page-table and MTRR/virtual-platform combination. A single RDR MUST NOT span subranges with different effective types; the producer MUST split such coverage into separate RDRs. The producer MUST ensure that all simultaneously active aliases of the same physical bytes use a compatible effective memory type; in particular, a physical page MUST NOT be simultaneously mapped through conflicting cacheability types. An unexplained or architecturally undefined alias combination is a profile violation. A large-page mapping MUST NOT span MTRR subranges with different effective types where the architecture defines the result as undefined; the producer MUST split the mapping into smaller pages or otherwise establish one unambiguous type for the entire mapping.

The producer MUST NOT rely on the kernel reverse-engineering all MTRR MSRs from MTRR_STATE and PAT_MSR. Per-resource effective CACHE_POLICY is the handoff contract. The kernel MUST preserve that effective policy when it adopts or remaps a resource, and any later change to PAT/MTRR configuration MUST follow the architecture-required cache/TLB synchronization protocol. The handoff does not require exposing every raw MTRR MSR, provided all relevant resources have an unambiguous effective CACHE_POLICY and the platform guarantees remain valid through the handoff.

Encrypted-address metadata is separate from cacheability. AMD SME/SEV uses a C-bit position reported by CPUID.8000001FH:EBX[5:0] and an associated physical-address-width reduction reported by EBX[11:6]; the encryption bit may occur in CR3 and independently in page-table entries. Intel TME/TDX may reserve physical-address bits for KeyIDs, and IA32_TME_ACTIVATE[39:36] contributes to the effective MAXPHYADDR outside SEAM. A producer MUST distinguish feature support, platform enablement, and active address encoding. If any C-bit/KeyID encoding is active or affects usable physical-address width, the producer MUST use a registered platform binding that identifies the scheme, metadata bit positions, reduction, locator normalization, page-table interpretation, and kernel reconstruction rule. Until such a binding and machine-readable handoff representation are registered, the initial profile MUST fail closed on that configuration. A guest producer MUST expose only guest-visible encryption semantics explicitly supplied by its virtual-platform contract and MUST NOT reveal host C-bit positions, host KeyIDs, or host physical-address reductions.

The PHYSICAL_ADDRESS_BITS field therefore means the effective usable width of the address space represented by the selected physical locator namespace. It excludes encryption/KeyID metadata bits that are not ordinary address bits. The raw CPUID width and the reduction inputs remain producer-side evidence unless a registered platform extension explicitly carries them.

## 7. Segment registers and descriptor tables

The initial x86_64 profiles use a deliberately small, normalized GDT. The processor MUST be in CPL 0. The following selector values are fixed for revision 0.5:

| Field | Required value | Meaning |
|---|---:|---|
| CS_SELECTOR | 0x0008 | GDT entry 1, 64-bit kernel code |
| SS_SELECTOR | 0x0000 | Null SS selector, permitted at CPL0 in 64-bit mode |
| DS_SELECTOR, ES_SELECTOR, FS_SELECTOR, GS_SELECTOR | 0x0000 | Null, unusable data selectors |
| LDTR | 0x0000 | Null, unusable LDT |
| TR_SELECTOR | 0x0010 | GDT entry 2, 64-bit TSS descriptor |

The GDT MUST begin with the mandatory eight-byte null descriptor at byte offset 0. Entry 1 (byte offset 8) MUST be the kernel code descriptor. Its normalized 64-bit descriptor value MUST be 0x00AF9B000000FFFF: base=0, limit=0xFFFFF, G=1, L=1, D=0, AVL=0, S=1, executable/readable, accessed=1, DPL=0, present=1. The accessed bit MUST already be set at handoff; the producer MUST NOT rely on hardware modifying a read-only GDT after transfer. The code descriptor MUST be non-conforming.

Entry 2 and entry 3 (byte offsets 16..31) MUST form the 16-byte 64-bit TSS descriptor. Before LTR the descriptor MUST be an available 64-bit TSS descriptor (type 9); the producer MUST execute LTR with selector 0x0010 after installing the final GDT. At handoff the descriptor MUST be busy (type 0xB), present, DPL=0, S=0, G=0, and have all reserved/AVL/flag bits zero. Its base MUST be a canonical, 16-byte-aligned linear address. Its limit MUST equal 0x0067 (104-byte TSS minus one). Checked arithmetic MUST establish that the complete 104-byte TSS extent is canonical and does not wrap. The descriptor's high reserved dword MUST be zero. The TR hidden descriptor cache MUST correspond to this descriptor, and TR_SELECTOR MUST equal 0x0010. A busy descriptor at handoff is evidence that LTR was executed; merely writing a busy descriptor without successfully loading TR does not satisfy the profile.

The 16-byte TSS descriptor wire layout is fixed:
| Descriptor byte offset | Size | Field | Required value |
|---:|---:|---|---|
| 0 | 2 | LIMIT[15:0] | 0x0067 |
| 2 | 2 | BASE[15:0] | TSS base bits 15:0 |
| 4 | 1 | BASE[23:16] | TSS base bits 23:16 |
| 5 | 1 | ACCESS | 0x89 before LTR; 0x8B at handoff |
| 6 | 1 | LIMIT[19:16] / FLAGS | limit high nibble 0; flags nibble 0 |
| 7 | 1 | BASE[31:24] | TSS base bits 31:24 |
| 8 | 4 | BASE[63:32] | TSS base bits 63:32 |
| 12 | 4 | RESERVED | 0 |



GDTR_BASE MUST be canonical under LINEAR_ADDRESS_BITS and 8-byte aligned. GDTR_LIMIT MUST be at least 31 and GDTR_LIMIT+1 MUST be a multiple of 8. Checked arithmetic MUST establish that the complete [GDTR_BASE, GDTR_BASE+GDTR_LIMIT] extent does not wrap and is canonical. The GDT MUST be mapped readable and covered in full by a critical MEMORY RDR in KERNEL_VIRTUAL. The GDT MUST remain mapped until Auren installs its own GDT. The producer MAY make the GDT mapping read-only after the accessed code descriptor and busy TSS descriptor are finalized.

SS_SELECTOR is fixed to the null selector. This is valid for the initial CPL0 64-bit profile; the kernel MUST load a valid SS before any transition to compatibility mode or any execution context that requires a non-null SS. DS, ES, FS, and GS selectors MUST be null/unusable. IA32_FS_BASE, IA32_GS_BASE, and IA32_KERNEL_GS_BASE MUST all be zero. LDTR MUST be unusable (null selector).

## 8. 64-bit TSS and early exception stacks

A 64-bit TSS is mandatory in IA-32e mode even though hardware task switching is not supported. TR_SELECTOR MUST NOT be zero. The TSS MUST occupy exactly 104 bytes, with the following byte offsets:

| Offset | Size | Field | Required value |
|---:|---:|---|---|
| 0x00 | 4 | Reserved | 0 |
| 0x04 | 8 | RSP0 | Entry stack top = stack_base + stack_length |
| 0x0C | 8 | RSP1 | 0 |
| 0x14 | 8 | RSP2 | 0 |
| 0x1C | 8 | Reserved | 0 |
| 0x24 | 8 | IST1 | Double-fault stack top |
| 0x2C | 8 | IST2 | NMI stack top |
| 0x34 | 8 | IST3 | Machine-check stack top |
| 0x3C | 8 | IST4 | Page-fault stack top |
| 0x44 | 8 | IST5 | 0 |
| 0x4C | 8 | IST6 | 0 |
| 0x54 | 8 | IST7 | 0 |
| 0x5C | 8 | Reserved | 0 |
| 0x64 | 2 | Reserved | 0 |
| 0x66 | 2 | I/O map base | 0x0068 |

RSP0 and IST1..IST4 MUST be canonical KERNEL_VIRTUAL addresses, 16-byte aligned, and equal to the one-past-end stack pointers of their respective mapped stack extents. The entry stack top MUST equal stack_base + stack_length. Each dedicated IST stack MUST be at least 4096 bytes, have a canonical non-wrapping complete extent, be mapped writable, non-overlapping with the other stacks and the entry stack, and be covered by its own critical MEMORY RDR with READ|WRITE access. Their ownership and lifetime MUST cover the entire interval until Auren installs replacement exception state. RSP1, RSP2, IST5, IST6, and IST7 MUST be zero because the initial profile does not support transitions to CPL1/CPL2 or use those IST slots.

The TSS MUST be mapped readable and covered by a critical MEMORY RDR in KERNEL_VIRTUAL for its complete 104-byte extent. Its TSS RDR MUST identify the exact 104-byte TSS range, use at least 16-byte alignment, and grant READ|MAP without WRITE, ALLOCATE, or RECLAIM. The GDT RDR MUST carry exactly one critical DEPENDS_ON relationship to that TSS RDR. The TSS RDR MUST carry exactly five critical DEPENDS_ON relationships: one to the EPD stack_resource_id and one to each of the four dedicated IST stack RDRs. The four IST targets MUST be distinct, non-overlapping, and non-overlapping with the entry stack. The IDT RDR MUST carry a critical DEPENDS_ON relationship to every distinct handler RDR used by its 32 gates; a shared handler may be referenced by multiple gates but needs only one relationship. Each handler RDR MUST be critical MEMORY in KERNEL_VIRTUAL with READ|EXECUTE|MAP. These relationship edges make the descriptor/stack dependency graph explicit; they do not replace validation of the actual GDT, TSS, and IDT bytes. The TSS reserved fields MUST be zero. The I/O-map base of 0x68 is equal to the TSS size and therefore places the I/O permission bitmap outside the TSS limit. At CPL0 with RFLAGS.IOPL=0, port-I/O instructions remain permitted by the architectural CPL<=IOPL rule; the absent bitmap does not restrict ring-0 I/O. At CPL greater than IOPL (for example, CPL3), the absent bitmap denies port-I/O access. The kernel MUST install its own TSS and valid RSP0 before its first privilege-level transition; if it intends to grant any lower-privilege I/O access, it MUST install an explicit I/O bitmap policy before that transition.

## 9. Early exception contract

The IDT MUST contain all 32 architectural exception vectors (0 through 31). Each entry MUST be a 16-byte 64-bit interrupt gate (TYPE=0xE), present, DPL=0, and have all reserved bits zero. Trap gates, task gates, call gates, and legacy 16/32-bit gate encodings are not permitted. Every gate's code selector MUST equal CS_SELECTOR (0x0008). Every handler offset MUST be canonical under LINEAR_ADDRESS_BITS, mapped, executable, and covered by a critical MEMORY RDR with READ|EXECUTE access.

Each 16-byte IDT gate has this exact byte layout:
| Gate byte offset | Size | Field | Required value |
|---:|---:|---|---|
| 0 | 2 | OFFSET[15:0] | Handler address bits 15:0 |
| 2 | 2 | SELECTOR | 0x0008 |
| 4 | 1 | IST | 0 for ordinary vectors; 1..4 per fixed assignment below; bits 7:3 zero |
| 5 | 1 | ATTRIBUTES | 0x8E (P=1, DPL=0, TYPE=0xE) |
| 6 | 2 | OFFSET[31:16] | Handler address bits 31:16 |
| 8 | 4 | OFFSET[63:32] | Handler address bits 63:32 |
| 12 | 4 | RESERVED | 0 |



The IST assignments are fixed:
- vector 8 (#DF): IST1;
- vector 2 (NMI): IST2;
- vector 18 (#MC): IST3;
- vector 14 (#PF): IST4;
- every other vector 0..31: IST=0.

The IDT gate's IST field is the three-bit index stored in TSS.ISTn; the remaining bits in that byte MUST be zero. The complete IDT storage MUST be mapped readable and covered by a critical MEMORY RDR. IDTR_BASE MUST be canonical and 16-byte aligned. IDTR_LIMIT MUST be at least 511 and IDTR_LIMIT+1 MUST be a multiple of 16. Checked arithmetic MUST establish that the complete [IDTR_BASE, IDTR_BASE+IDTR_LIMIT] extent does not wrap and is canonical. All table and stack resources and handler code MUST remain valid until Auren installs its own descriptor and exception state.

The exact IST assignment in this section is the baseline for the bare-metal profile. A GUEST producer MUST additionally define any hypervisor-delivered exceptions (including #VE or #VC where applicable) and their required handling in its selected virtual-platform contract; a terminal fatal handler is insufficient for any virtual exception that the guest must service to continue execution. The producer MUST establish the TSS and all four IST stacks before loading the final IDT. The producer MUST execute LTR successfully before transferring control. It MUST load the final GDT and IDT only after their backing pages and all referenced descriptors/handlers/stacks are initialized and mapped. A partially initialized IDT MUST never be active at transfer.

The initial handlers are fatal, non-returning early handlers. They MUST NOT execute IRET, attempt recovery, depend on a normalized error-code frame, or inspect a vector-specific stack frame. They MAY share one terminal handler address. Each handler MUST be a dedicated assembly entry path that uses no FP/SIMD/vector instructions, does not depend on a Rust/C function prologue, does not call firmware, and terminates safely (for example, a local CLI/HLT loop). If a handler calls another routine in a future profile revision, that revision MUST define exact register preservation, error-code normalization, stack alignment, and language ABI rules. The initial handlers MUST NOT perform port I/O; they are terminal fault paths and MUST NOT depend on device availability. This restriction is an early-handler policy, not a consequence of the no-bitmap TSS: CPL0 with IOPL=0 is permitted to perform port I/O.

In IA-32e mode, the processor aligns RSP to a 16-byte boundary before pushing the interrupt frame; the frame is aligned at handler entry. The hardware pushes SS:RSP unconditionally in 64-bit mode. The handler MUST treat the frame as hardware-owned and MUST NOT assume that SS is non-null. A fatal handler that does not return need not decode the differing hardware error-code frames.

NMI is delivered through vector 2. A machine-check exception is delivered through vector 18 only when the processor's machine-check mechanism is supported and enabled; this profile therefore requires CPUID.01H:EDX.MCE=1 and CR4.MCE=1. IF=0 does not mask NMI or machine-check exceptions. This does not guarantee that any particular hardware error source is enabled for reporting. The producer MUST NOT claim that asynchronous non-maskable events cannot occur. A platform-specific route outside the local architectural delivery path requires a selected platform contract and explicit resource/lifetime authority.

CR4.FRED (bit 32) MUST be zero, including on processors that enumerate FRED support. The initial profile uses IDT-based event delivery only. This is necessary because enabling FRED changes event delivery semantics and makes the IDT contract insufficient for those events.

Both initial profiles MUST also enter with DR0-DR3=0 and DR7=0. DR6.B0-B3, BD, BS, and BT MUST be clear while architecturally fixed/reserved bits retain their required values. IA32_U_CET and IA32_S_CET MUST be zero where implemented; PKRU and PKRS MUST be zero where implemented. These hidden execution/protection states are not additional wire fields: they are mandatory profile invariants.

The early handlers MUST NOT call UEFI Boot Services or depend on firmware state.

## 10. Stack and control-transfer convention

The transfer is a non-returning jump to KAD.entry_address. There is no return address, synthetic call frame, or implicit parameter block on the stack.

At the first kernel instruction:
- RDI MUST contain the root pointer, exactly equal to EPD.root_pointer;
- RSP MUST equal EPD.stack_pointer;
- RSP MUST be 16-byte aligned;
- RSP MUST satisfy stack_base < RSP <= stack_base + stack_length;
- the full declared stack range MUST be writable and mapped in the active address space;
- the stack range and its one-past-end value MUST be canonical under LINEAR_ADDRESS_BITS;
- RIP MUST equal KAD.entry_address and EPD.entry_address.

RDI, RIP, and RSP are the only general-purpose execution inputs defined by this supplement. All other general-purpose registers are unspecified. The kernel entry symbol MUST be a dedicated architecture entry routine, not an ordinary Rust function expecting a platform C ABI return address. Kernel code built for this profile MUST disable the x86_64 red zone unless its entry/runtime contract explicitly provides equivalent protection for asynchronous exception frames.

The transfer instruction MUST NOT return. The producer MUST establish RFLAGS=2 immediately before the jump and MUST NOT enable maskable interrupts during the transition.

## 11. UEFI x64 producer requirements

UEFI 2.11 specifies that x64 Boot Services execute in 64-bit long mode with paging enabled; memory-map regions are identity mapped, interrupts are enabled, and the direction flag is clear. These are firmware execution conditions, not the UBS kernel-entry profile.

A conforming UEFI producer MUST:
1. perform all required UEFI file, GOP, protocol, and memory-map operations before successful ExitBootServices;
2. allocate and initialize the kernel image, handoff records, entry stack, four IST stacks, 104-byte TSS, early GDT/IDT, exception handlers, and page-table pages before obtaining the final memory map;
3. obtain the current memory map and pass its matching MapKey to ExitBootServices;
4. on successful ExitBootServices, make no further Boot Services calls;
5. establish its own final page-table mappings and the complete translation-resource inventory, without assuming that firmware mappings outside the UEFI-defined identity-mapped memory-map regions remain valid;
6. establish the final GDT, load the 64-bit TSS with LTR, verify the busy TSS descriptor, establish the final IDT and segment state, and set the CR0/CR3/CR4/EFER state, FS/GS base state, and RFLAGS required by this supplement;
7. disable maskable interrupts and establish the complete GDT/TSS/IST/IDT early exception path before transfer;
8. validate the complete UBS handoff against the selected profile before the non-returning jump.

The producer MUST NOT treat firmware's initial CR3, GDT, IDT, or interrupt state as the final kernel state. UEFI Runtime Services are not part of this baseline and MUST NOT be called after transfer unless a separately selected contract explicitly describes them.

The UEFI loader's own PE/COFF entry ABI is separate from the UBS kernel-entry ABI. The loader MUST use the UEFI calling convention for firmware interfaces and MUST transition to this supplement's convention only after firmware services have been terminated.

## 12. Initial implementation conformance checklist

The first UEFI x86_64 producer may claim this profile only if all are true:

- [ ] Root and all seven mandatory core record families satisfy the parent ABI draft's framing, schema, cardinality, reference, resource, ownership, and lifetime rules.
- [ ] EPD is exactly the specified 288-byte minimum with a 128-byte x86_64 architecture-state block.
- [ ] Root, EPD, BCR, and BCR execution environment identify the same x86_64 bare-metal profile.
- [ ] CR0, CR3, CR4, EFER, RFLAGS, paging mode, and decoded state fields are mutually consistent.
- [ ] The effective usable physical and linear address widths are reliably established, including any encryption/KeyID reductions.
- [ ] PAT encodings are valid, PAT entry 0 is WB, active page-table pages have a known effective type, and all relevant MEMORY/MMIO RDRs carry homogeneous effective CACHE_POLICY.
- [ ] No active encryption/KeyID address encoding is present unless a registered platform binding and handoff representation fully describe it.
- [ ] Every active page-table page is represented in the complete translation-resource set.
- [ ] The root, kernel entry, stack, GDT, IDT, handlers, and all required metadata are mapped with compatible permissions and lifetimes.
- [ ] The normalized GDT uses CS=0x08, null SS/data selectors, and a present busy 64-bit TSS descriptor at TR=0x10 after successful LTR.
- [ ] The 104-byte TSS is mapped and covered by a critical RDR; RSP0 and IST1..IST4 point to valid 16-byte-aligned stack tops with correct lifetimes.
- [ ] All 32 early exception gates are valid 64-bit interrupt gates; #DF, NMI, #MC, and #PF use IST1..IST4 respectively.
- [ ] CR4.FRED is clear; early handlers are terminal assembly paths and do not depend on firmware or port I/O.
- [ ] Segment selectors, descriptor tables, FS/GS bases, CET, protection keys, and debug state satisfy the baseline.
- [ ] BPIR identifies the executing processor using the supported APIC-ID mechanism and matches the actual boot processor.
- [ ] ExitBootServices succeeded using the current memory-map key, and no Boot Services dependency remains.
- [ ] RDI, RSP, RFLAGS, and RIP satisfy the transfer convention at the first kernel instruction.

Passing this checklist is implementation evidence for this profile. It does not by itself freeze the common ABI or establish independent interoperability.

## 13. Normative references

- Intel, *Intel 64 and IA-32 Architectures Software Developer's Manual*, especially Volume 3A Sections 2.1.3.1, 7.14, and 9.7 (IA-32e TSS, IDT gates, interrupt stack frames), and the current combined manuals: https://www.intel.com/content/www/us/en/developer/articles/technical/intel-sdm.html
- Intel, *Flexible Return and Event Delivery Specification*, for the explicit CR4.FRED exclusion: https://cdrdv2-public.intel.com/678938/346446-flexible-return-and-event-delivery.pdf
- AMD, *AMD64 Architecture Programmer's Manual, Volume 2: System Programming*, Publication 24593, especially Sections 8.9 and 12 (long-mode interrupt delivery, IST, and TSS): https://www.amd.com/content/dam/amd/en/documents/processor-tech-docs/programmer-references/24593.pdf
- UEFI Forum, *UEFI Specification 2.11*, Sections 2.3.4 (x64 Platforms), 2.3.5 (Detailed Calling Convention), and Boot Services / ExitBootServices: https://uefi.org/specs/UEFI/2.11/

The parent ABI remains responsible for the common registries, core-record schemas, and cross-record invariants. This supplement is an x86_64 implementation baseline pending independent review against Intel and AMD architecture documentation and executable conformance tests.
