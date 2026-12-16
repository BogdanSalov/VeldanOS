# UBS Security and Trust Model

## 1. Purpose and scope

This document defines the security and trust semantics of the Unified Boot Specification (UBS). It describes how a kernel can reason about the identity and authority of the boot producer, the integrity and provenance of handoff data, the verification and measurement of boot artifacts, platform assertions, and security-relevant resources.

The model is independent of a particular bootloader, firmware interface, executable format, cryptographic suite, processor architecture, or boot flow. It applies to UEFI, custom/native loaders, chainloading, kernel-to-kernel handoff (including kexec-like flows), hypervisors and virtual machines, and embedded or fixed-layout boot environments.

This is a logical model. It does not yet define a binary ABI, certificate encoding, signature wire format, key storage format, measured-boot register layout, or architecture-specific instruction sequence.

## 2. Security goals

A conforming implementation should make it possible for the kernel and platform policy to:

- distinguish verified facts, producer assertions, measurements, and unknown information;
- identify the producer and describe the authority under which it operated, to the extent supported by the platform;
- detect corruption, substitution, truncation, and inconsistent references in the handoff snapshot;
- evaluate the integrity and authenticity of the kernel image and boot artifacts according to an explicit policy;
- preserve provenance from firmware, earlier boot stages, hypervisors, and other authorities;
- understand whether security evidence covers the exact artifact or handoff object being consumed;
- distinguish a secure-boot decision from measured-boot evidence and remote attestation;
- express policy outcomes without pretending that every platform can provide the same guarantees;
- avoid exposing secrets or granting unintended authority through handoff metadata and resource descriptions.

UBS does not itself establish a root of trust. It transports claims and evidence and defines how their meaning, scope, and limitations are represented.

## 3. Non-goals

This model does not:

- mandate one global trust policy or require every system to implement Secure Boot;
- require a specific public-key infrastructure, signature algorithm, hash algorithm, certificate format, or revocation service;
- make firmware, a bootloader, a hypervisor, or a hardware security component trustworthy merely because it produced a UBS record;
- replace platform security specifications, firmware protocols, TPM specifications, confidential-computing interfaces, or architecture manuals;
- guarantee runtime kernel integrity after control has been transferred;
- define a universal attestation protocol or remote verifier;
- treat a successful signature check as proof that software is benign or vulnerability-free.

## 4. Trust vocabulary

The following terms have distinct meanings and must not be used interchangeably.

### 4.1 Assertion

An assertion is a statement made by a producer about an object or condition. Examples include a claimed loader identity, a declared boot mode, or a statement that an artifact was verified.

An assertion records what the producer claims. Unless supported by independently meaningful evidence and an applicable trust policy, it is not proof that the claim is true.

### 4.2 Integrity

Integrity is the property that data has not changed relative to a defined reference value or protected state. A digest can detect accidental or deliberate modification only when the reference digest itself is trustworthy and correctly bound to the object.

### 4.3 Authentication

Authentication establishes that an object or statement is associated with an identity or authority under a specified verification mechanism. Authentication does not by itself establish that the authenticated party is safe or authorized for every operation.

### 4.4 Verification

Verification is an operation that evaluates evidence against a defined rule, such as checking a signature, digest, certificate path, revocation state, or policy constraint. A verification result is meaningful only with its subject, method, policy context, and time or boot epoch.

### 4.5 Measurement

A measurement records a digest or other defined value describing an object or event. Measurement alone does not imply acceptance, rejection, or authenticity.

### 4.6 Attestation

Attestation is an evidence-backed statement, typically rooted in a platform or hardware trust mechanism, that allows another party to evaluate selected platform state. A local measurement log is not automatically an attestation.

### 4.7 Trust decision

A trust decision is the result of applying a policy to evidence and context. It is scoped to a subject and purpose; it must not be generalized beyond that scope.

## 5. Trust domains and chain of authority

A boot flow may contain multiple independently implemented trust domains:

- immutable or hardware-rooted startup code;
- platform firmware and its configuration;
- a first-stage loader;
- one or more intermediate loaders or chainloaders;
- a hypervisor or virtual-machine monitor;
- a kernel loader or kernel performing a subsequent handoff;
- the operating-system kernel and its early security policy;
- external verification or attestation services.

The chain of authority is a sequence of transitions in which one domain may authenticate, measure, configure, or transfer control to another. UBS must represent the observed chain and its evidence without assuming that every transition is cryptographically verified.

A producer should identify its immediate execution identity and, where known, the preceding boot stages. Each stage entry should be independently attributable and should describe whether its identity is verified, asserted, unavailable, or unknown.

A later stage must not silently upgrade an earlier stage's assertion into a verified fact. Provenance and verification status must remain attached to the claim as it passes through the chain.

A chain may be incomplete. Missing history must be represented as incomplete or unknown rather than inferred to be clean.

## 6. Producer identity and authority

The handoff security description should be able to express:

- producer identity and implementation/version where known;
- producer class (firmware, native loader, chainloader, kernel, hypervisor, embedded monitor, or other);
- the authority or trust domain under which the producer executed;
- identity namespace and identifier type;
- whether identity is asserted, measured, cryptographically authenticated, platform-attested, or unknown;
- the evidence reference and verification context supporting the identity;
- known predecessor stages and the completeness of that history.

Identity strings and version fields are descriptive data, not authenticators. A policy must not trust a producer solely because it reports a familiar name or version.

The producer's authority is scoped. Authority to describe memory does not automatically imply authority to authorize DMA, alter security policy, or attest to firmware integrity.

## 7. Trust anchors, keys, and lifecycle

A trust anchor is a policy-designated starting point for evaluating an authentication or verification path. It may be rooted in firmware configuration, hardware-protected storage, a hypervisor, an embedded provisioning process, or an operating-system-managed policy.

UBS should represent trust-anchor references and metadata without requiring the anchor's private material to be exposed in the handoff. Secret keys must never be placed in ordinary handoff records.

Where available, trust metadata may describe:

- anchor identity and namespace;
- key or certificate identifier;
- public-key algorithm and parameters as namespaced metadata;
- intended usage and scope;
- validity constraints;
- revocation or disablement state and its source;
- provisioning or update generation;
- policy domain that selected the anchor.

Key rotation, revocation, enrollment, recovery, and ownership transfer remain platform- or policy-specific. A producer should report the state it can substantiate and identify stale, unavailable, or incomplete revocation information.

A key identifier is not a key. A certificate's presence is not proof that it chains to an accepted trust anchor. Trust-anchor selection must be an explicit policy decision.

## 8. Artifact verification

Artifact verification builds on the Artifact and Boot Modules Model. A verification record must identify its exact subject using a stable artifact reference and must describe the coverage of the verification operation.

Relevant metadata includes:

- subject artifact reference and, where needed, a specific payload segment or range;
- digest algorithm and digest value;
- signature or authentication method identifier;
- signer/key/certificate reference where available;
- verification result and the policy that produced it;
- verification stage and producer;
- coverage semantics (whole artifact, selected regions, metadata only, or another precisely defined scope);
- whether transformations, decompression, relocation, patching, or concatenation occurred before or after verification;
- verification time or boot-epoch context where meaningful;
- limitations, unavailable checks, and failure details.

A digest must not be treated as authenticated unless its expected value is itself protected by an accepted trust path. A signature over a manifest authenticates only the fields and payloads covered by that signature's defined semantics.

If an artifact is modified after verification, the earlier result does not automatically apply to the modified object. The producer must identify the verified representation and any subsequent transformation. Where the final in-memory representation is security-relevant, policy may require verification or measurement after transformation.

Verification outcomes should distinguish at least: verified, failed, not performed, unsupported, indeterminate, and not applicable. A missing result is not equivalent to success.

Optional artifacts may have different policy requirements from the kernel image or other boot-critical artifacts. The policy must explicitly define which failures are fatal, tolerated, or cause recovery.

## 9. Secure Boot semantics

Secure Boot is a policy-enforced authorization process for executing boot components. UBS represents its semantics rather than prescribing a particular firmware implementation.

A Secure Boot status description should identify:

- whether enforcement is enabled, disabled, unavailable, or unknown;
- the authority enforcing the policy;
- the scope of enforcement (which stage or artifact classes are covered);
- the policy or policy-generation identifier where available;
- the verification result for the relevant subject;
- whether enforcement was bypassed, delegated, or not applicable;
- known limitations and gaps in the chain.

A generic boolean such as `secure_boot = true` is insufficient to describe the complete security state. A platform may enforce signatures for one stage while later stages or modules are outside that enforcement scope.

A kernel must not infer that all boot artifacts were authenticated merely because firmware reports Secure Boot enabled. The handoff should preserve stage-specific evidence and policy scope.

## 10. Measured Boot and event evidence

Measured Boot records measurements of boot components or events into a measurement mechanism. It is distinct from authorization: a component may be measured and still be rejected, or measured and allowed under policy.

A measurement entry should identify:

- measured subject or event;
- digest algorithm and measured value;
- measurement mechanism and namespace;
- target register, log, or platform measurement object where applicable;
- event type and ordering information;
- producer that performed the measurement;
- relationship to the corresponding artifact or handoff record;
- whether the log is complete, partial, truncated, unavailable, or of unknown completeness.

Platform-specific registers, such as TPM PCRs, are represented through platform bindings. UBS must not impose a universal register count, index scheme, extend operation, or event-log encoding.

The event log is explanatory evidence; the measurement mechanism is the authority for the accumulated state. A log that cannot be reconciled with the relevant platform state must be reported as inconsistent or unverifiable.

Measurement ordering and event semantics are platform-specific and must be preserved rather than flattened into an unordered list.

## 11. Handoff integrity and snapshot binding

The handoff is a logically coherent snapshot. Security evidence about the handoff must bind to the exact snapshot being consumed, not merely to a mutable pointer, a root address, or a producer-supplied label.

Where the platform supports it, integrity protection should cover:

- handoff format identity and version;
- root metadata and record directory;
- record identities, types, lengths, and references;
- security-relevant payloads and referenced data;
- the interpretation-critical flags and relationships;
- a defined canonical representation or an unambiguous byte-level representation.

The specification must eventually define canonicalization and byte coverage before a binary ABI is frozen. Until then, implementations must not assume that hashing an in-memory structure with unspecified padding or ordering yields a portable result.

The handoff security model should be able to express whether integrity is:
- absent;
- checked by the producer only;
- checked by the consumer;
- authenticated by an accepted authority;
- protected by a platform mechanism;
- unknown or indeterminate.

A producer assertion that the handoff is immutable is not a substitute for memory ownership and lifetime guarantees. The Memory and Resource Model defines whether referenced memory remains stable and accessible.

Replay and substitution resistance may depend on a monotonic boot counter, nonce, authenticated channel, hardware state, or platform-specific epoch. Where no freshness mechanism exists, the handoff must not claim replay protection.

## 12. Policy outcomes

A trust policy evaluates a subject, evidence set, execution context, and intended use. UBS should support explicit outcomes such as:

- **Accepted** — evidence satisfies the applicable policy for the stated purpose.
- **Rejected** — evidence violates a mandatory policy requirement.
- **Accepted with restrictions** — the subject may be used only within explicitly constrained scope.
- **Recovery required** — normal boot policy cannot continue, but a designated recovery path may be attempted.
- **Indeterminate** — available evidence is insufficient to make a decision.
- **Not evaluated** — no applicable evaluation was performed.

An outcome must reference the subject, policy identifier or class, evaluator, evidence considered, and any restrictions or reason codes. An outcome for one artifact must not be generalized to all artifacts or the whole platform.

The kernel may apply a stricter policy than the loader. It must not silently weaken a mandatory platform policy based only on a producer-supplied success assertion.

Policy behavior for unknown, unsupported, or malformed security records must be explicit. Unknown critical security records should cause rejection of the relevant handoff or security profile. Unknown non-critical records may be ignored only when doing so cannot invalidate a mandatory security guarantee.

## 13. Boot-flow profiles

The trust model must support different boot topologies without pretending that they offer identical guarantees.

### 13.1 UEFI and firmware-mediated boot

The platform may expose firmware Secure Boot state, image verification outcomes, trust databases, revocation state, and measured-boot evidence. UBS records the source, scope, and limitations of each item. Firmware-reported state remains an assertion unless its authenticity is established by the applicable platform trust model.

### 13.2 Custom or native loader

A custom loader may implement its own trust anchors, signature checks, artifact policy, and measurement process. Its claims must identify the mechanism and authority. A kernel may accept such evidence only under a policy that trusts that loader or independently verifies the relevant artifacts.

### 13.3 Chainloading

Each stage may have a different authority and policy. The handoff should preserve stage order, identities, verification scope, and gaps. A verified first stage does not automatically authenticate every later stage.

### 13.4 Kernel-to-kernel handoff

A running kernel that loads another kernel may inherit platform measurements, establish new measurements, or apply a separate authorization policy. The new handoff must distinguish inherited evidence from evidence generated for the new kernel and must identify which state was reset, retained, or unavailable.

### 13.5 Hypervisor and virtual machines

A guest may receive claims about virtual firmware, virtual devices, confidential-computing state, or host-provided measurements. The trust domain is the hypervisor or virtual platform unless stronger evidence is available. Guest-visible identity is not proof of the physical host's identity.

The model should represent whether evidence is guest-observable, host-asserted, hardware-backed, or remotely attested. Confidential-computing claims must identify the relevant technology and evidence format through a platform binding.

### 13.6 Embedded, ROM, and fixed-layout boot

A system may rely on immutable ROM, fused keys, signed manifests, measured stages, physical provisioning, or a controlled manufacturing process. UBS must allow these mechanisms to be described without requiring UEFI concepts. If no cryptographic verification exists, the profile must state the actual trust assumption rather than inventing a verified status.

## 14. Device, DMA, and resource authority

Security is not limited to executable artifacts. Device and resource descriptions may grant or imply authority over memory, interrupts, I/O spaces, DMA, reset, power, or other platform functions.

The Device and Platform Model and Memory and Resource Model remain authoritative for resource identity, ownership, access rights, sharing, and lifetime. This trust model adds the security interpretation:

- identify which domain assigned or authorized a resource;
- distinguish hardware capability from permission granted by policy;
- describe IOMMU or DMA isolation state and its evidence;
- identify devices or agents that can access kernel memory;
- represent interrupt-routing and device-control authority where relevant;
- state whether isolation is active, configured but inactive, unavailable, or unknown;
- avoid treating a device's presence or enumeration as proof that it is trusted.

A kernel should not enable bus mastering or grant DMA access solely because a device appears in the handoff. DMA authority must be established through the platform's resource and isolation model.

## 15. Secrets and confidential data

Handoff records should contain only information required to initialize the kernel and apply the declared boot policy.

Private keys, long-term credentials, passwords, bearer tokens, and unrelated user secrets must not be placed in ordinary handoff data. If a platform must transfer confidential material, it requires a separately specified protected channel or memory region with explicit ownership, access restrictions, lifetime, and zeroization semantics.

Sensitive data references must identify confidentiality requirements and the trust domain allowed to access them. A pointer to secret memory without access-control and lifetime guarantees is invalid as a secure handoff contract.

Debug logs, command lines, firmware tables, crash data, and device metadata may themselves contain sensitive information. Producers should classify such data where practical, and consumers should avoid exposing it through unrestricted diagnostics.

## 16. Threat model

The design considers at least the following threats:

- modification or substitution of the handoff root, records, or referenced payloads;
- malicious or compromised boot stages making false assertions;
- downgrade to an older but validly signed vulnerable artifact;
- replay of stale handoff data or security evidence;
- truncation, reordering, or omission of measurement events;
- confusion between measured, verified, authenticated, and attested states;
- incorrect coverage claims for signatures or digests;
- post-verification modification of an artifact;
- spoofed producer, device, or platform identity;
- unauthorized DMA or resource access;
- malicious or malformed extension records;
- leakage of secrets through handoff data or diagnostics;
- stale or unavailable revocation information;
- incomplete chain-of-trust history;
- compromised firmware, hypervisor, or hardware root of trust.

UBS can make these conditions visible and define validation requirements, but cannot eliminate compromise of a trusted component or repair a broken platform root of trust.

## 17. Validation requirements

A consumer should validate security records before relying on them. Validation should include:

1. record structure, version, length, and reference validity;
2. subject identity and exact artifact or handoff coverage;
3. provenance and producer identity consistency;
4. algorithm and namespace identifiers;
5. digest lengths and signature metadata consistency;
6. verification-result and policy-context consistency;
7. measurement ordering and event-log completeness claims;
8. references to trust anchors and revocation evidence;
9. resource ownership and access guarantees for security-sensitive buffers;
10. cross-record consistency with artifact, memory, device, and processor models.

Malformed evidence must never be interpreted as successful verification. Consumers should distinguish an invalid handoff from an otherwise valid handoff whose optional security evidence is unavailable, according to the selected conformance profile.

## 18. Conformance profiles

The specification may define profiles such as:

- **Basic** — records producer assertions and provenance; makes no cryptographic guarantee.
- **Integrity-aware** — supports artifact digests and explicit integrity-check results.
- **Verified boot** — requires policy-backed authorization evidence for designated boot-critical artifacts.
- **Measured boot** — carries ordered measurement evidence and describes its platform mechanism.
- **Attested platform** — exposes references to platform-backed attestation evidence and its trust domain.
- **Confidential platform** — describes confidential-computing claims, protected memory, and relevant isolation evidence through platform bindings.

Profiles are capability and policy declarations, not universal rankings. A profile must state mandatory records, allowed omissions, failure behavior, and the scope of guarantees. A system may implement multiple profiles or a platform-specific profile.

## 19. Relationship to other UBS models

This document depends on and complements:

- [Handoff Data Model](handoff-data-model.md) — typed records, criticality, provenance, references, and snapshot consistency.
- [Memory and Resource Model](memory-and-resource-model.md) — protected buffers, ownership, access rights, lifetime, DMA, and reclamation.
- [Processor and Execution Model](processor-and-execution-model.md) — execution state, privilege context, isolation capabilities, and processor-specific security state.
- [Device and Platform Model](device-and-platform-model.md) — device authority, platform facilities, IOMMU, and native platform security descriptions.
- [Artifacts and Boot Modules Model](artifacts-and-boot-modules-model.md) — artifact identity, payload representation, integrity metadata, dependencies, and transformations.

Security records should reference the canonical objects in those models rather than duplicating their identity, resource extent, or artifact payload descriptions.

## 20. Semantic decisions closed for the baseline

The security and trust model is closed at the logical-semantic level. Security evidence remains optional in baseline CHP and becomes mandatory only when a separately selected security profile requires it.

1. Assertion, integrity, authentication, verification, measurement, attestation, and trust decision are distinct concepts and MUST NOT be collapsed into one boolean.
2. Absence of evidence means no evidence was supplied or available; it never means successful verification or an implicit trusted state.
3. Verification is bound to an identified subject and exact byte/representation coverage. Any later mutation or transformation invalidates the prior result unless an explicit verified transformation chain is supplied.
4. A digest establishes neither authenticity nor authorization. Signature validity is distinct from trust-anchor selection and policy acceptance.
5. Secure Boot, Measured Boot, attestation, and runtime enforcement are independent claims.
6. Trust claims are scoped to a trust domain, authority, policy, provenance, and boot instance as applicable. Guest-visible evidence MUST NOT be promoted into host-level claims.
7. Handoff integrity, when claimed, covers the exact snapshot consumed by the kernel. Replay resistance requires explicit freshness evidence.
8. DMA/IOMMU claims identify scope, configuration, authority, and the protected domain; device or IOMMU presence alone is not an isolation guarantee.
9. Ordinary handoff and diagnostic records MUST NOT disclose secrets. Secret-bearing extensions require separately specified confidentiality and access rules.
10. A mandatory security-profile failure MUST NOT be silently downgraded to a weaker profile.

The common semantic model does not mandate a particular cryptographic algorithm, trust-anchor store, TPM interface, attestation protocol, or measured-boot log format. Those are profile/platform/ABI extension matters.

## 21. Design invariants

The following invariants apply to all security-related extensions and implementations:

1. An assertion is never silently promoted to verified evidence.
2. Measurement is never equated with authorization.
3. Verification is always scoped to an identified subject and coverage.
4. Trust decisions identify the policy and evidence on which they depend.
5. Missing or malformed evidence is never treated as success.
6. A trust claim preserves provenance across boot stages.
7. Platform-specific mechanisms remain in platform bindings.
8. Secrets are not exposed through ordinary handoff records.
9. Resource authority is explicit and consistent with the resource model.
10. The handoff security state refers to the exact snapshot consumed by the kernel.

## 22. Status

This document defines normative logical semantics for security and trust information when such information is supplied or required by a selected profile. It does not freeze cryptographic wire encodings, numeric registries, or platform-specific evidence formats. Those remain separate ABI and profile work.

## 23. Normative security and trust requirements

The CHP baseline's mandatory artifact and trust-evidence boundaries are defined in [CHP Mandatory Semantic Schema](chp-mandatory-semantic-schema.md). Security evidence is optional in baseline CHP. When supplied or required by a selected security profile:

- **UBS-SEC-001:** Assertion, integrity, authentication, verification, measurement, attestation, and trust decision MUST be distinct claims.
- **UBS-SEC-002:** A claim MUST identify subject, issuer/authority, scope, result, and provenance as required by its type; an unqualified “secure” boolean is insufficient.
- **UBS-SEC-003:** Absence of evidence MUST mean no evidence supplied/available, never successful verification.
- **UBS-SEC-004:** A digest MUST NOT prove authenticity; a signature is trusted only under an applicable trust anchor and policy decision.
- **UBS-SEC-005:** Secure Boot, Measured Boot, attestation, and runtime enforcement MUST NOT be inferred from one another.
- **UBS-SEC-006:** Measurement evidence MUST identify measured subject, algorithm, event/order, and associated evidence/log; measurement alone does not imply policy acceptance.
- **UBS-SEC-007:** Verification MUST bind to exact bytes/representation; later mutation/transformation MUST be recorded and cannot inherit verification without a defined chain.
- **UBS-SEC-008:** Producer identity, source protocol, authority, and trustworthiness MUST remain distinct; provenance is not authentication.
- **UBS-SEC-009:** Trust anchors, keys, revocation, and policy versions MUST be scoped to the evaluating trust domain.
- **UBS-SEC-010:** Handoff integrity MUST bind to the exact snapshot/boot instance; replay resistance MUST be claimed only with freshness evidence.
- **UBS-SEC-011:** Guest claims MUST describe guest-visible evidence only.
- **UBS-SEC-012:** DMA/IOMMU isolation claims MUST state scope, configuration, and authority; mere IOMMU presence is insufficient.
- **UBS-SEC-013:** Secrets MUST NOT appear in ordinary diagnostic/provenance records; secret-bearing extensions require explicit confidentiality/access/lifetime rules.
- **UBS-SEC-014:** Mandatory security-profile failures MUST NOT be silently downgraded; malformed critical evidence MUST be rejected.
