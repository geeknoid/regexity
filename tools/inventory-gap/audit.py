#!/usr/bin/env python3
"""Check durable native baseline coverage and write a compact aggregate."""

from collections import Counter
import hashlib
import json
from pathlib import Path
import subprocess
import sys

from recipes import materialize

ROOT = Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "benches/performance_runs/inventory_gap"
sys.path.insert(0, str(ROOT / "benches/performance_runs"))
from family_replay import save


def sha(data):
    return hashlib.sha256(data).hexdigest()


def main():
    manifest = json.loads((OUTPUT / "manifest.json").read_text())
    cells = manifest["cells"]
    assert len(cells) == 63
    rows = []
    for index, cell in enumerate(cells):
        path = OUTPUT / f"{index:02}.json"
        row = json.loads(path.read_text())
        assert row["id"] == cell["id"]
        assert row["input_sha256"] == cell["input_sha256"]
        assert row["model"] == cell["model"]
        assert materialize(row) == cell["input"]
        if row["status"].startswith("measured-"):
            assert set(row["profiles"]) == {"baseline", "reference"}
            assert row["baseline_Ir"] == row["profiles"]["baseline"]["Ir"] > 0
            assert row["current_regex_Ir"] == row["profiles"]["reference"]["Ir"] > 0
            assert row["observed"]["input_sha256"] == cell["input_sha256"]
            assert row["observed"]["model"] == cell["model"]
        else:
            assert row["exit_code"] != 0 and row["diagnostic"]
        cell["status"] = row["status"]
        cell["measurement"] = str(path.relative_to(ROOT))
        rows.append(row)
    production = []
    for crate in ("regexity", "regexity_macros", "regexity_macros_impl"):
        production += [f"crates/{crate}/{part}" for part in ("src", "build.rs", "Cargo.toml")]
    difference = subprocess.check_output(["git", "diff", "1f46101", "--", *production], cwd=ROOT)
    assert not difference, "production changed from required baseline"
    measured = [row for row in rows if row["status"].startswith("measured-")]
    (OUTPUT / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    manifest_hash = sha((OUTPUT / "manifest.json").read_bytes())
    summary = {
        "owned_index_range_inclusive": [0, 62], "total_cells": 63,
        "original_curated35_range_inclusive": [18, 52],
        "additional_existing_runtime_range_inclusive": [53, 62],
        "cmp_set_range_inclusive": [0, 17], "curated_runtime_total": 45,
        "cmp_set_total": 18, "sherlock_subtitle_cases": 10,
        "models": dict(Counter(row["model"] for row in rows)),
        "statuses": dict(Counter(row["status"] for row in rows)),
        "engine_parity_matched": sum(row.get("engine_parity", False) for row in rows),
        "source_expected_mismatches": [
            {"id": row["id"], "source_expected": row["expected"],
             "ours_answer": row["observed"]["ours_answer"],
             "reference_answer": row["observed"]["reference_answer"]}
            for row in rows if row.get("source_expected_parity") is False
        ],
        "actual_named_profiles": sum(len(row["profiles"]) for row in rows),
        "instruction_wins": sum(row["baseline_Ir"] < row["current_regex_Ir"] for row in measured),
        "instruction_losses": sum(row["baseline_Ir"] > row["current_regex_Ir"] for row in measured),
        "instruction_ties": sum(row["baseline_Ir"] == row["current_regex_Ir"] for row in measured),
        "explicit_source_pcre2_unsupported_cells": sum(bool(row.get("pcre2_unsupported")) for row in rows),
        "explicit_source_re2_unsupported_cells": sum(bool(row.get("re2_unsupported")) for row in rows),
        "production_unchanged_from": "1f46101",
        "native_wrapper_source_commit": "4cb9562",
        "native_wrapper_sha256": json.loads((OUTPUT / "summary.json").read_text())[
            "native_wrapper_sha256"],
        "replay_wrapper_sha256": sha((ROOT / "tools/inventory-gap/benches/native.rs").read_bytes()),
        "manifest_sha256": manifest_hash,
        "cell_sha256": {f"{index:02}.json": sha((OUTPUT / f"{index:02}.json").read_bytes())
                        for index in range(len(rows))},
        "measurement": "actual warmed named Gungraun library regions; Ir only; no subtraction; native source models",
        "replay": "combined-source final replay is a separate later round, not claimed by this baseline",
    }
    (OUTPUT / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    provenance = json.loads((OUTPUT / "provenance.json").read_text())
    for row in rows:
        row.update(
            operation="native_model/" + row["model"],
            family=row["id"].split("/", 1)[0],
            baseline_regexity_ir=row["baseline_Ir"],
            current_regex_ir=row["current_regex_Ir"],
            final_regexity_ir=None,
            parity="matched" if row["engine_parity"] else "mismatch",
        )
    save(OUTPUT / "results.json.gz", {
        "schema": "regexity-source-model-v1",
        "baseline_commit": subprocess.check_output(
            ["git", "rev-parse", "1f46101"], cwd=ROOT, text=True).strip(),
        "cells": rows,
        "provenance": dict(provenance, source_sha256=provenance["production_sources"]),
        "measurement": provenance["measurement"],
    })
    print(json.dumps({key: value for key, value in summary.items() if key != "cell_sha256"}, indent=2))


if __name__ == "__main__":
    main()
