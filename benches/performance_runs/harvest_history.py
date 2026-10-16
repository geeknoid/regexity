#!/usr/bin/env python3
"""Archival import only; emitted heldouts.json replays without git/history.

Reads available git objects in this checkout, never clones or checks out sources.
Only recipes, raw Ir, parity and source/tool/profile fingerprints are retained.
"""

import base64
from collections import Counter
import json
from pathlib import Path
import subprocess
import zlib

from family_replay import ROOT, save, sha
import replay


HERE = Path(__file__).resolve().parent
CELLS = []
INPUTS = {}
SOURCES = {}


def archived(ref, path, raw=False):
    data = subprocess.check_output(["git", "show", f"{ref}:{path}"], cwd=ROOT)
    if raw:
        return data
    report = json.loads(data)
    SOURCES[f"{ref}:{path}"] = {
        "report_sha256": sha(data), "archival_commit": ref, "path": path,
        "matcher_commit": report.get("matcher_commit", report.get(
            "baseline_matcher_commit", report.get("baseline_commit", report.get("baseline")))),
        "tools": {key: report[key] for key in (
            "rustc", "cargo", "valgrind", "gungraun_runner", "engine_versions", "versions",
            "measurement", "scope",
        ) if key in report},
    }
    return report


def add(family, name, pattern, data, operation, before=None, reference=None,
        parity="matched", source=None, iterations=1, evidence=None):
    digest = sha(data)
    INPUTS.setdefault(digest, {
        "kind": "zlib",
        "base64": base64.b64encode(zlib.compress(data, 9)).decode("ascii"),
    })
    CELLS.append({
        "id": f"{family}/{name}/{operation}", "family": family,
        "pattern": pattern, "dialect": "Rust", "operation": operation,
        "regime": name, "source": source, "input_recipe_ref": digest,
        "input_sha256": digest, "input_bytes": len(data), "iterations": iterations,
        "baseline_regexity_ir": before, "historical_reference_ir": reference,
        "current_regex_ir": None, "final_regexity_ir": None,
        "baseline_parity": parity, "parity": "not_run",
        "status": "awaiting_final_replay",
        "baseline_status": "semantic_failure" if parity != "matched" else "measured",
        "baseline_evidence": evidence,
    })


def unicode():
    path = "benches/performance_runs/unicode_count.json"
    report = archived("638e7e4", path)
    inputs = {row["id"]: row for row in report["corpus"]["inputs"]}
    for row in report["stages"]["baseline"]["cases"]:
        recipe = inputs[row["regime"]]
        data = b" " * recipe["leading_space_bytes"] + bytes.fromhex(
            recipe["token_hex"]) * recipe["token_repetitions"]
        add("unicode", row["pattern_id"] + "/" + row["regime"],
            report["corpus"]["patterns"][row["pattern_id"]], data, "count",
            row["raw_ir_regexity"], row["raw_ir_reference"],
            source=f"638e7e4:{path}", evidence={
                "profiles": row["raw_profiles"],
                "provenance": report["stages"]["baseline"]["provenance"],
            })
    for row in report["bounded_extensions"]["first_ops_baseline"]["cases"]:
        if row["regime"] == "ascii_miss_65536":
            data = b" " * 65536
        else:
            recipe = inputs[row["regime"]]
            data = b" " * recipe["leading_space_bytes"] + bytes.fromhex(
                recipe["token_hex"]) * recipe["token_repetitions"]
        add("unicode_first_ops", row["pattern_id"] + "/" + row["regime"],
            row["pattern"], data, row["operation"], row["raw_ir_regexity"],
            row["raw_ir_reference"], source=f"638e7e4:{path}",
            evidence={"profiles": row["raw_profiles"], "answer": row["answer_parity"]})


def captures():
    path = "benches/performance_runs/capture_replay.json"
    report = archived("2fa595e", path)
    patterns = {row["id"]: row for row in report["corpus"]["patterns"]}
    for row in report["cases"]:
        pattern_id, length, regime = row["id"].rsplit("-", 2)
        sample = patterns[pattern_id]["sample"]
        length = int(length)
        data = {
            "early": lambda: sample + "~" * (length - len(sample)),
            "late": lambda: "~" * (length - len(sample)) + sample,
            "miss": lambda: "~" * length,
            "dense": lambda: (sample + "~") * (length // (len(sample) + 1)),
        }[regime]().encode()
        assert sha(data) == row["input_sha256"], row["id"]
        for operation, pair in row["Ir"].items():
            add("captures", row["id"], row["pattern"], data, operation,
                pair["regexity"], pair["reference"], source=f"2fa595e:{path}",
                evidence={"parity": row["parity"], "source_set_sha256": row["source_set_sha256"]})


def anchors():
    path = "benches/performance_runs/anchor_nullable.json"
    report = archived("772b676", path)
    recipe = archived("772b676", "benches/performance_runs/anchor_nullable_recipe.json")
    inputs = {}
    for row in recipe["workloads"]:
        unit = row["unit"].encode()
        inputs[row["id"]] = ((unit * (row["bytes"] // len(unit))
                             + b"x" * (row["bytes"] % len(unit))) if unit else b"")
    for row in report["cases"]:
        data = inputs[row["workload"]]
        assert sha(data) == row["input_sha256"], row["id"]
        for operation, pair in row["pairs"].items():
            add("anchors", row["id"], row["pattern"], data, operation,
                pair["regexity"], pair["reference"], source=f"772b676:{path}",
                iterations=4, evidence=row.get("parity", row["correctness"]))


def bounded():
    path = "benches/performance_runs/bounded_repetition.json"
    report = archived("a58713a", path)
    for row in report["results"]:
        data = archived("a58713a", row["input"], raw=True)
        assert sha(data) == row["sha256"], row["id"]
        add("bounded", row["id"], row["pattern"], data, "count",
            row["raw_Ir"]["regexity"], row["raw_Ir"]["regex"],
            source=f"a58713a:{path}", evidence={
                "parity": row["ordered_span_parity"], "provenance_sha256": row["provenance_sha256"],
            })


def delimiter():
    path = "benches/performance_runs/delimiter_scans.json"
    report = archived("1ffc22e", path)
    for row in report["results"]:
        data = archived("1ffc22e", "benches/performance_runs/delimiter_scans_inputs/" + row["file"], raw=True)
        assert sha(data) == row["sha256"], row["id"]
        for operation, pair in row["operations"].items():
            add("delimiter", row["id"], row["pattern"], data, operation,
                pair["regexity_Ir"], pair["regex_Ir"], source=f"1ffc22e:{path}",
                evidence={"parity": row["parity"], "profiles": row["raw_profiles"]})


def structural():
    path = "benches/performance_runs/fixed_segments.json"
    report = archived("45cdc98", path)
    for name, row in report["measurements"]["before"].items():
        data = archived("45cdc98", report["retained_corpora"][name], raw=True)
        assert sha(data) == row["input_sha256"], name
        for operation, pair in row["operations"].items():
            add("structural", name, row["pattern"], data, operation,
                pair.get("regexity_ir"), pair.get("regex_ir"),
                parity="matched" if pair["parity"] == "pass" else "failed",
                source=f"45cdc98:{path}", evidence={
                    "parity": pair["oracle_outcomes"], "log_sha256": pair["log_sha256"],
                })


def literal():
    path = "crates/regexity/benches/performance_runs/literal_search.json"
    report = archived("caef7db", path)
    for section, rows in (("literal", report["cases"]),
                          ("literal_count", report["count_followup"]["cases"])):
        for row in rows:
            suffix = row["suffix"].encode()
            available = row["bytes"] - len(suffix)
            seed = row["seed"].encode()
            prefix = (seed * (available // len(seed) + 1))[:available]
            while prefix:
                try:
                    prefix.decode("utf-8")
                    break
                except UnicodeDecodeError as error:
                    if error.reason != "unexpected end of data":
                        raise
                    prefix = prefix[:error.start]
            data = prefix + b" " * (available - len(prefix)) + suffix
            assert sha(data) == row["input_sha256"], row["id"]
            pairs = row["operations"] if section == "literal" else {"count": row["baseline"]}
            for operation, pair in pairs.items():
                add(section, row["id"], row["pattern"], data, operation,
                    pair.get("regexity", pair.get("regexity_ir")),
                    pair.get("reference", pair.get("reference_ir")),
                    source=f"caef7db:{path}", evidence={
                        "provenance_sha256": row.get("provenance_sha256"),
                        "ordered_span_sha256": row.get("ordered_spans_sha256"),
                    })


def delivered():
    summary = json.loads((HERE / "project_summary.json").read_text())
    baseline = json.loads((HERE / "onepass_baseline_compact.json").read_text())
    for row, data in replay.cells(summary, baseline):
        add("delivered_" + row["family"], row["case"], row["pattern"], data,
            row["operation"].replace("-", "_"), row.get("baseline_Ir"),
            row.get("baseline_reference_Ir"),
            parity="matched" if row.get("baseline_valid", True) else "failed",
            source="benches/performance_runs/project_summary.json",
            evidence={"historical_final_regexity_ir": row["regexity_Ir"],
                      "historical_final_reference_ir": row["reference_Ir"],
                      "historical_final_source": summary["source_pin"]})


def main():
    for importer in (unicode, captures, anchors, bounded, delimiter, structural, literal, delivered):
        importer()
    assert len({cell["id"] for cell in CELLS}) == len(CELLS), "duplicate IDs"
    save(HERE / "heldouts.json", {
        "schema": "regexity-cell-inventory-v1", "sources": SOURCES,
        "inputs": INPUTS, "cells": CELLS,
        "summary": dict(sorted(Counter(cell["family"] for cell in CELLS).items())),
        "note": "Historical baseline counters are not current-reference/final counters. All final columns require a fresh replay.",
    })
    print(Counter(cell["family"] for cell in CELLS))


if __name__ == "__main__":
    main()
