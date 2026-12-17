# UBS Conformance Traceability

This directory contains the machine-readable requirement-to-test index for UBS.

## Files

- `traceability.json` — 105 stable normative requirements, their source documents, verification mappings, 23 test specifications, and ABI work-item mappings.
- `traceability.schema.json` — JSON Schema for the traceability document.
- [Implementer guide](../implementation-guide.md) — end-to-end producer/consumer implementation process.

## Use

From the repository root:

```sh
python3 tools/ubs/validate_traceability.py
```

The validator checks the integrity of the traceability data: unique IDs, source-file presence, valid test references, complete requirement-to-test links, and summary consistency. It does **not** execute UBS producer/consumer tests and does not establish ABI or implementation conformance.

## Status semantics

- Requirement `status: not_assessed` means no implementation audit has been recorded.
- Test `status: specified_not_implemented` means the verification method is described, but no executable test is claimed to exist.
- A mapping from a requirement to a test means only that the test is intended to verify that requirement.
- A test may be marked `passed` only after its executable artifact, target/profile, toolchain, and reproducible result are checked in.
- Optional device, platform, processor-inventory, and security requirements apply only when supplied or selected by a profile, as stated by the governing specification.

## Coverage and limitations

The index covers all stable requirement IDs found in the normative requirement sections of the CHP mandatory schema, handoff, memory/resource, processor/execution, device/platform, artifact, security/trust, and architecture-binding documents at the revision from which this file was generated.

The ABI design draft does not yet assign stable requirement IDs to every wire-layout clause. Those clauses are represented separately as `UBS-ABI-WI-*` work items pointing to source anchors. This is deliberate: the traceability index must not invent normative identifiers.

The ABI remains draft 0.6 and is not frozen. The x86_64 supplement is an implementation baseline with architecture review and executable conformance evidence still pending. The matrix must be regenerated/reviewed whenever normative sources change.
