"""Original batch member and compiler axes; no membership deduplication."""

import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
from native_source import sha

APPROVED = "657bbb308329feb985fe7806116f47c881593a59"
COHORTS = ("duplicates", "structural", "components", "heterogeneous")
SIZES = (1, 2, 5, 10, 25, 100)
MODES = ("independent", "batch")
HAYSTACK = "a" * 32 + "b"
SOURCES = tuple(ROOT / "crates/regexity/benches" / name for name in (
    "batch_economics.rs", "batch_economics.sh", "literal_set.rs",
    "literal_set_suite.rs", "gungraun_config.rs",
))
SOURCE_HASHES = {
    "batch_economics.rs": "32ca6cab171e9aa8ff0764b724ca84d6b49d974704450e09094adb1bbd41f954",
    "literal_set.rs": "2b149f2f8ade885cdb6ced9fb2c6474bf6c32194ffccf6cb24ac78f33cbb27b6",
}


def literal_input():
    value = 1337 * 7919
    word = []
    for _ in range(15):
        word.append(chr(ord("a") + value % 26))
        value //= 26
    return ("ordinary subtitle prose has many short words but no long random token " * 1000
            + "".join(word)).encode()


def inventory():
    for path in SOURCES:
        committed = subprocess.check_output(
            ["git", "show", f"{APPROVED}:{path.relative_to(ROOT)}"], cwd=ROOT)
        if path.read_bytes() != committed:
            raise ValueError(f"original official source differs from approved pin: {path.name}")
    for name, expected in SOURCE_HASHES.items():
        path = ROOT / "crates/regexity/benches" / name
        if sha(path.read_bytes()) != expected:
            raise ValueError(f"original official source changed: {name}")
    source = json.loads((ROOT / "benches/performance_runs/source_axes.json").read_text())
    members = [cell for cell in source["cells"] if cell["family"] == "batch_economics"
               and cell["grain"] == "native_runtime_source_cell"]
    expected = {(cohort, size, mode, member) for cohort in COHORTS for size in SIZES
                for mode in MODES for member in range(size)}
    observed = [(cell["cohort"], cell["size"], cell["mode"], cell["member"]) for cell in members]
    if len(observed) != 1144 or set(observed) != expected:
        raise ValueError("full original 1144 membership matrix differs")
    rows = []
    for cell in members:
        if (cell["operation"] != "count" or cell["input_recipe"] != {"kind": "text", "text": HAYSTACK}
                or cell["input_bytes"] != 33 or cell["input_sha256"] != sha(HAYSTACK.encode())
                or cell["pattern_sha256"] != sha(cell["pattern"].encode())):
            raise ValueError(f"original member/input contract differs: {cell['id']}")
        rows.append({
            "id": cell["id"], "suite": "batch", "cohort": cell["cohort"], "size": cell["size"],
            "mode": cell["mode"], "member": cell["member"], "pattern": cell["pattern"],
            "operation": "Count", "iterations": 1, "mutation": "none",
            "input_bytes": 33, "input_sha256": sha(HAYSTACK.encode()),
            "pattern_sha256": sha(cell["pattern"].encode()), "status": "not_run",
            "reference_status": "original_regex_arm",
            "temperature": "original setup parity-searches both engines before named region",
        })
    data = literal_input()
    rows.append({
        "id": "literal_set/literal-set/dictionary/-", "suite": "literal", "member": 0,
        "operation": "Count", "iterations": 1, "literal_count": 2663, "literal_length": 15,
        "input_bytes": len(data), "input_sha256": sha(data), "status": "not_run",
        "reference_status": "missing_original_reference", "expected": 1,
        "temperature": "cold: original construction only; no search warmup",
    })
    compiler = [{
        "id": f"batch_economics/{cohort}/{size}/{mode}/build/{mutation}",
        "cohort": cohort, "size": size, "mode": mode, "mutation": mutation,
        "status": "not_run_compiler_axis", "matching_Ir": None,
    } for cohort in COHORTS for size in SIZES for mode in MODES
        for mutation in ("none", "first", "last")]
    return {
        "schema": "regexity-official-batch-inventory-v1", "approved_production": APPROVED,
        "source_sha256": {str(path.relative_to(ROOT)): sha(path.read_bytes()) for path in SOURCES},
        "matching_member_jobs": 1144, "paired_batch_profiles": 2288,
        "literal_unpaired_jobs": 1, "literal_original_reference": "missing",
        "generator_analysis_rows": 48, "compiler_axes": compiler, "cells": rows,
        "coverage_claim": "not_run; compiler axes are not runtime coverage; literal has no original reference",
    }
