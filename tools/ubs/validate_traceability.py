#!/usr/bin/env python3
"""Validate UBS requirement-to-test traceability data (not UBS conformance)."""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MATRIX = ROOT / "docs/specifications/ubs/conformance/traceability.json"
REQ_ID = re.compile(r"^[A-Z][A-Z0-9]+(?:-[A-Z0-9]+)+-[0-9]{3}$")
TEST_ID = re.compile(r"^UBS-T-[A-Z0-9]+-[0-9]{3}$")
ABI_ID = re.compile(r"^UBS-ABI-WI-[0-9]{3}$")


def fail(message: str) -> None:
    print(f"ERROR: {message}", file=sys.stderr)
    raise SystemExit(1)


def unique(items: list[dict], key: str, label: str) -> dict[str, dict]:
    result: dict[str, dict] = {}
    for item in items:
        value = item.get(key)
        if not isinstance(value, str) or not value:
            fail(f"{label} has missing/invalid {key}")
        if value in result:
            fail(f"duplicate {label} ID: {value}")
        result[value] = item
    return result


def main() -> int:
    try:
        data = json.loads(MATRIX.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        fail(f"cannot read traceability matrix: {exc}")

    if data.get("schema_version") != "1.0":
        fail("unsupported schema_version; expected 1.0")

    requirements = data.get("requirements")
    tests = data.get("tests")
    work_items = data.get("abi_work_items")
    if not all(isinstance(x, list) for x in (requirements, tests, work_items)):
        fail("requirements, tests, and abi_work_items must be arrays")

    req_by_id = unique(requirements, "id", "requirement")
    test_by_id = unique(tests, "id", "test")
    abi_by_id = unique(work_items, "id", "ABI work item")

    for req_id, req in req_by_id.items():
        if not REQ_ID.fullmatch(req_id):
            fail(f"invalid requirement ID: {req_id}")
        source = req.get("source")
        if not isinstance(source, str) or not (ROOT / source).is_file():
            fail(f"{req_id}: source file does not exist: {source}")
        if not isinstance(req.get("statement"), str) or not req["statement"].strip():
            fail(f"{req_id}: empty requirement statement")
        if req.get("status") not in {
            "not_assessed", "not_implemented",
            "implemented_unverified", "implemented_verified",
        }:
            fail(f"{req_id}: invalid implementation status")
        links = req.get("tests")
        if not isinstance(links, list) or not links:
            fail(f"{req_id}: no test mapping")
        for test_id in links:
            if test_id not in test_by_id:
                fail(f"{req_id}: unknown test reference {test_id}")

    for test_id, test in test_by_id.items():
        if not TEST_ID.fullmatch(test_id):
            fail(f"invalid test ID: {test_id}")
        if test.get("status") not in {
            "specified_not_implemented", "implemented_not_run",
            "passed", "failed", "blocked",
        }:
            fail(f"{test_id}: invalid test status")
        source = test.get("source")
        if not isinstance(source, str) or not (ROOT / source).is_file():
            fail(f"{test_id}: source file does not exist: {source}")
        if not test.get("assertion"):
            fail(f"{test_id}: missing assertion")

    for item_id, item in abi_by_id.items():
        if not ABI_ID.fullmatch(item_id):
            fail(f"invalid ABI work item ID: {item_id}")
        for test_id in item.get("tests", []):
            if test_id not in test_by_id:
                fail(f"{item_id}: unknown test reference {test_id}")
        source = item.get("source", "")
        source_path = source.split("#", 1)[0]
        if not (ROOT / source_path).is_file():
            fail(f"{item_id}: source file does not exist: {source_path}")

    summary = data.get("summary", {})
    expected = {
        "requirement_count": len(requirements),
        "test_case_count": len(tests),
        "requirements_with_test_mapping": sum(bool(r.get("tests")) for r in requirements),
        "requirements_without_test_mapping": sum(not bool(r.get("tests")) for r in requirements),
    }
    if summary != expected:
        fail(f"summary mismatch: expected {expected}, got {summary}")

    print(
        "Traceability data valid: "
        f"{len(requirements)} requirements, {len(tests)} test specifications, "
        f"{len(work_items)} ABI work items; all requirements mapped."
    )
    print("Note: this validates the index only; it does not run UBS conformance tests.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
