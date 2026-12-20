#!/usr/bin/env python3
# anneal/check_receipt.py — Enforces strict untainted Anneal Receipt v3 verification gate
import json, sys

path = sys.argv[1]
with open(path, "r", encoding="utf-8") as f:
    r = json.load(f)

status = r.get("status", "")
taint = r.get("taint_reasons", ["missing_field"])
assumptions = r.get("assumptions", [])
deferred = r.get("deferred", [])

problems = []
if status not in ("selected_unit_verified", "crate_verified"):
    problems.append(f"unexpected status: {status!r}")
if taint:
    problems.append(f"non-empty taint_reasons: {taint}")
if deferred:
    problems.append(f"unverified deferred items: {deferred}")

if problems:
    for p in problems:
        print("ANNEAL GATE FAIL:", p, file=sys.stderr)
    sys.exit(1)

print(f"ANNEAL GATE PASS: status={status}, spec_sha256={r.get('specification_manifest_sha256', 'n/a')[:16]}")
