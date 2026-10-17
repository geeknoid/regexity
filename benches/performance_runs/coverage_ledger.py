#!/usr/bin/env python3
"""Inventory all declared contracts; collect small durable, resumable Ir shards.

Inventory:
  python3 benches/performance_runs/coverage_ledger.py inventory --output PATH.gz
Collection (at most 32 cells per invocation, commits after every completed cell):
  python3 benches/performance_runs/coverage_ledger.py collect --ledger PATH.gz \
    --output benches/performance_runs/coverage/run0 --expression-index 100 \
    --regime empty --production-ref FULL_SHA --target-dir target/coverage-focused

Native rows retain their original wrapper and source membership. They are not
silently substituted with generic matcher calls or certified from old counters.
"""

import argparse
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import sys
import tomllib

from all_expression_instructions import REGIMES, command, identity, inside
from corpus_source_measure import ROOT, load, materialize, save, sha
from expression_comparability import (
    ACTUAL, AUTHORIZATION, SYNTAX, Status, inventory as expression_inventory,
    reconciled_measurements,
)

sys.path.insert(0, str(ROOT / "tools"))
from native_source import locked, require_committed_source
from pike_native import production_fingerprint

HERE = Path(__file__).resolve().parent
CORPUS = HERE / "sswork_all_expression_contracts.json.gz"
NATIVE = HERE / "canonical_registry.json.gz"
DRIVER = ROOT / "tools/focused-instructions/run.py"
POLICY = {
    "syntax": "Exact unmodified pattern must compile in both engines; no pattern rewriting.",
    "dialect": "Corpus comparison is explicitly Rust, not the expression's origin dialect.",
    "flags": "Inline flags only for corpus; native flags/bytes/RTL/set/options stay in native contract.",
    "semantics": "Same operation, ordered matches, captures, empty-match advancement and input bytes.",
    "applicability": "pending until syntax, flags, dialect and operation-specific oracle are checked",
    "failure": "Oracle disagreements and invalid generated code are correctness failures, never exclusions/wins.",
    "rejection": "Human-approved 1,417 source-bound regex-syntax rejections are unsupported comparisons, "
                 "not wins; Regexity correctness remains required. Actual compile/resource failures remain gaps.",
    "anchors": "No blanket dollar-plus-LF exclusion; every affected operation must pass its own oracle.",
    "bytes": "Byte Count requires actual Count parity; a BSnap without Count is not evidence.",
    "strict_win": "Only positive paired pinned Ir with parity and regexity Ir < regex Ir; ties are losses.",
    "scope": "Warm search regions only; build, compilation, lazy initialization and setup excluded; cold unmeasured.",
    "identity": "Committed source bytes + tools + build environment + immutable ELF, not evidence-only HEAD.",
}


def inventory(output, measurement_paths=(), resources_path=None, census_path=None):
    if census_path is not None:
        census_path = census_path.resolve()
        if not census_path.is_relative_to(ROOT) or not census_path.is_file():
            raise ValueError("explicit compile census must be an existing file inside checkout")
    corpus = load(CORPUS)
    expressions = load(ROOT / "expressions.json")
    if (corpus["corpus"] != identity(ROOT / "expressions.json")
            or corpus["regimes"] != list(REGIMES)
            or len(corpus["cells"]) != len(expressions) * len(REGIMES)):
        raise ValueError("complete Count contract source differs")
    expressions_status = expression_inventory(census_path) if census_path else expression_inventory()
    rows = []
    for row in corpus["cells"]:
        comparison = expressions_status[row["expression_index"]]
        if row["pattern_sha256"] != comparison["pattern_sha256"]:
            raise ValueError("Count contract pattern differs from compile census")
        rows.append({
            key: row[key] for key in (
                "id", "expression_index", "pattern_sha256", "operation", "regime",
                "dialect", "input_sha256", "input_bytes", "input_recipe_ref", "iterations")
        } | {"scope": "corpus_count",
             "status": (Status.UNSUPPORTED if comparison["status"] == Status.UNSUPPORTED else "unmeasured"),
             "applicability": comparison["status"], "comparison_reason": comparison["reason"],
             "compile_evidence_index": comparison["index"],
             "regexity_correctness_required": True,
             "regexity_correctness_status": comparison["regexity_correctness_status"],
             "regexity_correctness_obligation": "pending",
             "measured": False, "win": False,
             "contract": {"artifact": str(CORPUS.relative_to(ROOT)), "id": row["id"]}})
    native = load(NATIVE)
    native_rows = [row for row in native["cells"] if row["family"] != "corpus_losses"]
    from canonical_inventory import register_current_operation_calibrations, register_current_p12
    register_current_p12(native_rows)
    register_current_operation_calibrations(native_rows)
    for row in native_rows:
        rows.append({
            key: row.get(key) for key in (
                "id", "family", "grain", "operation", "regime", "dialect", "macro_flags",
                "compile_options", "native_key", "native_recipe_sha256", "input_sha256",
                "input_bytes", "iterations", "pattern_sha256", "source_recipe_sha256")
        } | {"scope": "native", "status": "unmeasured", "applicability": "pending",
             "contract": {"artifact": (
                 "benches/performance_runs/p12_replay.py"
                 if row.get("source_recipe_sha256") and row["family"] == "p12_family_attribution"
                 else row["source"] if row.get("source_recipe_sha256")
                 else str(NATIVE.relative_to(ROOT))), "id": row["id"]}})
    if len({row["id"] for row in rows}) != len(rows):
        raise ValueError("duplicate ledger cell identity")
    reconciled = {"cells": {}, "reports": [], "scope": None}
    if measurement_paths:
        reconciled = reconciled_measurements(
            measurement_paths, CORPUS, expressions_status, resources_path)
        for row in rows:
            cell = reconciled["cells"].get(row["id"])
            if cell is None:
                continue
            row.update({
                key: cell[key] for key in (
                    "status", "comparison_reason", "regexity_correctness_status",
                    "regexity_correctness_obligation", "census_comparison",
                    "comparison_metadata_revision")
            })
            row["applicability"] = cell["comparison_eligibility"]
            if cell["status"] == "measured":
                prefix = {"baseline": "", "candidate": "family_candidate_", "final": "final_"}[
                    reconciled["scope"]["stage"]]
                ours = cell["baseline_regexity_ir" if not prefix else prefix + "regexity_ir"]
                reference = cell["current_regex_ir" if not prefix else prefix + "reference_ir"]
                row.update(measured=True, win=ours < reference, regexity_ir=ours,
                           reference_ir=reference, parity="matched",
                           comparison_measurement_scope=cell["comparison_measurement_scope"])
    manifest = tomllib.loads((ROOT / "crates/regexity/Cargo.toml").read_text())
    targets = []
    for target in manifest["bench"]:
        path = ROOT / "crates/regexity/benches" / (target["name"] + ".rs")
        aliases = {target["name"]}
        if target["name"] == "cps_bound_attribution":
            aliases.add("cps_bound_geometric")
        members = [row["id"] for row in native_rows
                   if row["family"] in aliases
                   or aliases.intersection(row["id"].split("/"))
                   or aliases.intersection((row.get("native_key") or "").split("/"))]
        current_members = [row["id"] for row in native_rows
                          if row["id"] in members and row.get("source_recipe_sha256")]
        retained_source = native["sources"].get(str(path.relative_to(ROOT)), {})
        current_source = identity(path)
        targets.append({
            "name": target["name"], "source": current_source, "member_ids": members,
            "current_source_member_ids": current_members,
            "historical_member_ids": [identifier for identifier in members
                                      if identifier not in current_members],
            "source_audit": "unchanged" if retained_source.get("sha256") == current_source["sha256"]
            else "changed_reenumeration_required" if retained_source else "no_retained_source_hash",
            "retained_source_sha256": retained_source.get("sha256"),
            "membership_rule": "Exact family, native-key or cell-id path component; "
                               "cps_bound_attribution uses cps_bound_geometric.sh.",
            "status": "retained_native_contracts_require_current_source_audit" if members
            else "adapter_only" if target["name"] == "command_gungraun"
            else "unresolved_native_enumeration",
        })
    report = {
        "schema": "regexity-coverage-ledger-v1", "policy": POLICY,
        "production_ref": command("git", "rev-parse", "HEAD"),
        "production_fingerprint": production_fingerprint(), "generator": identity(Path(__file__)),
        "sources": [identity(CORPUS), identity(NATIVE), identity(ROOT / "expressions.json"),
                    identity(SYNTAX), identity(HERE / "expression_comparability.py"),
                    *([identity(census_path or ACTUAL)] if (census_path or ACTUAL).exists() else []),
                    identity(HERE / "p12_replay.py"), identity(HERE / "canonical_inventory.py")],
        "expression_count": len(expressions), "count_regimes": REGIMES,
        "native_targets": targets, "cells": rows,
        "comparison_authorization": AUTHORIZATION,
        "expression_compile_evidence": expressions_status,
        "measurement_reports": reconciled["reports"],
        "measurement_scope": reconciled["scope"],
        "comparison_census_scope": "Historical frontend census; not measured Count outcomes",
        "summary": {
            "corpus_count_declared": len(corpus["cells"]), "native_contract_records": len(native_rows),
            "native_records_are_not_unique_paired_cells": True,
            "native_operations": dict(Counter(row["operation"] for row in native_rows)),
            "native_families": dict(Counter(row["family"] for row in native_rows)),
            "native_operation_regimes": len({(row["family"], row["operation"], row.get("regime"))
                                             for row in native_rows}),
            "measured": sum(row.get("measured", False) for row in rows),
            "unmeasured_records": sum(not row.get("measured", False) for row in rows),
            "strict_wins": sum(row.get("win", False) for row in rows),
            "losses_including_ties": sum(
                row.get("measured", False) and not row.get("win", False) for row in rows),
            "corpus_comparison_statuses": dict(Counter(
                row["applicability"] for row in rows if row["scope"] == "corpus_count")),
            "unsupported_comparison_cells": sum(
                row["status"] == Status.UNSUPPORTED for row in rows),
            "regexity_correctness_required_cells": len(corpus["cells"]),
            "confirmed_comparable_by_operation_oracle": sum(
                row.get("measured", False) for row in rows),
            "regexity_correctness_pending_cells": sum(
                row.get("regexity_correctness_obligation") == "pending" for row in rows),
            "cold_measured": 0,
        },
        "qualification": "Complete declared corpus Count inventory; retained native registry records "
                         "include engine aliases and non-Ir axes. Target audit gaps remain explicit. "
                         "Historical evidence (including prior56/50W6L) is not fresh ledger coverage.",
    }
    save(inside(output), report)
    print(json.dumps(report["summary"], sort_keys=True))


def commit(message):
    subprocess.run(["git", "add", "-A"], cwd=ROOT, check=True)
    changed = subprocess.run(["git", "diff", "--cached", "--quiet"], cwd=ROOT, check=False)
    if changed.returncode == 1:
        subprocess.run(["git", "commit", "-m", message, "-m",
                        "Co-authored-by: Copilot <223556219+Copilot@users.noreply.github.com>"],
                       cwd=ROOT, check=True)
    elif changed.returncode:
        raise RuntimeError("cannot inspect evidence checkpoint staging")


def verify_result(directory, row, fingerprint):
    provenance = load(directory / "provenance.json")
    artifact = provenance["artifact"]
    if (provenance["production_fingerprint"] != fingerprint
            or provenance["input_sha256"] != row["input_sha256"]
            or provenance["pattern"] != row["pattern"]
            or provenance["iterations"] != row["iterations"]
            or provenance["compile_options"] != {
                "dialect": "Rust", "force_backend": None, "force_operation": None,
                "source_contract": ""}
            or provenance["operation_exit_codes"] != {"count": 0}
            or not all(provenance[key] is True for key in (
                "source_unchanged", "executable_unchanged", "profile_executable_verified"))):
        raise ValueError("cell source/input/operation/oracle provenance differs")
    sys.path.insert(0, str(DRIVER.parent))
    from run import raw_instructions, source_fingerprint, tool_fingerprint, verify_count_oracle
    if (provenance["source_sha256"] != source_fingerprint()
            or artifact["build_identity"]["tools"] != tool_fingerprint()):
        raise ValueError("retained source/tool identity differs")
    executable = inside(ROOT / artifact["path"])
    if (executable.is_symlink() or executable.stat().st_mode & 0o777 != 0o555
            or executable.parent.stat().st_mode & 0o777 != 0o700
            or sha(executable.read_bytes()) != artifact["sha256"]
            or load(executable.parent / "artifact.json") != artifact):
        raise ValueError("retained immutable ELF differs")
    if sha((directory / "haystack.txt").read_bytes()) != row["input_sha256"]:
        raise ValueError("retained input differs")
    profiles = raw_instructions(directory / "gungraun")
    if profiles != load(directory / "instructions.json"):
        raise ValueError("retained raw profile/header/Ir differs")
    verify_count_oracle(directory, profiles, provenance["oracle_logs"])
    paired = {}
    for profile in profiles:
        engine = next((engine for engine in ("regexity", "reference")
                       if engine + ".count" in Path(profile["profile"]).parts), None)
        if (engine is None or engine in paired or profile["Ir"] <= 0
                or not profile["commands"] or any(
                    not (cmd == str(executable) or cmd.startswith(str(executable) + " "))
                    for cmd in profile["commands"])):
            raise ValueError("invalid/duplicate named-region paired profile")
        paired[engine] = dict(profile, profile=str(
            (directory / "gungraun" / profile["profile"]).relative_to(ROOT)))
    if set(paired) != {"regexity", "reference"}:
        raise ValueError("missing paired Count profile")
    return paired


def collect(args):
    ledger = load(inside(args.ledger))
    for source in ledger["sources"]:
        if identity(ROOT / source["path"]) != source:
            raise ValueError("ledger contract source changed")
    require_committed_source(args.production_ref)
    fingerprint = production_fingerprint()
    controller = {"ledger": identity(Path(__file__)), "driver": identity(DRIVER),
                  "inventory": identity(inside(args.ledger))}
    source = load(CORPUS)
    selected = [row for row in source["cells"]
                if row["expression_index"] in args.expression_index
                and row["regime"] in args.regime]
    if not selected or len(selected) > 32:
        raise ValueError("shard must contain 1..32 exact corpus cells")
    comparisons = expression_inventory()
    output, target = inside(args.output), inside(args.target_dir)
    output.mkdir(parents=True, exist_ok=True)
    env = os.environ.copy()
    env.update(RUSTC_WRAPPER="", CARGO_BUILD_JOBS="1", REGEXITY_MUTANTS="1")
    with locked(output / "collection.lock"):
        summary = {"declared_corpus_count": len(source["cells"]), "selected": len(selected),
                   "measured": 0, "wins": 0, "losses_including_ties": 0, "cold_measured": 0,
                   "failed": 0, "unsupported_comparisons": 0, "controller": controller,
                   "comparison_authorization": AUTHORIZATION,
                   "denominator_scope": "This exact selected shard, not other shard directories"}
        for row in selected:
            directory = output / sha(row["id"].encode())
            receipt = output / (directory.name + ".json")
            comparison = comparisons[row["expression_index"]]
            if comparison["pattern_sha256"] != row["pattern_sha256"]:
                raise ValueError("selected pattern differs from census")
            if comparison["status"] == Status.UNSUPPORTED:
                if receipt.exists() and load(receipt)["status"] != Status.UNSUPPORTED:
                    raise ValueError("unsupported comparison conflicts with an existing attempt")
                save(receipt, {
                    "contract": row, "production_fingerprint": fingerprint,
                    "controller": controller, "status": Status.UNSUPPORTED,
                    "reason": comparison["reason"], "comparison_authorization": AUTHORIZATION,
                    "regexity_correctness_required": True,
                    "regexity_correctness_status": comparison["regexity_correctness_status"],
                    "measured": False, "win": False,
                })
                summary["unsupported_comparisons"] += 1
                continue
            if receipt.exists():
                previous = load(receipt)
                if (previous["contract"] != row
                        or previous["production_fingerprint"] != fingerprint
                        or previous["controller"] != controller):
                    raise ValueError("resume contract/source identity differs")
                if previous["status"] != "measured":
                    summary["failed"] += 1
                    continue
                if identity(directory / "provenance.json") != previous["provenance"]:
                    raise ValueError("resume oracle/source provenance receipt SHA256 differs")
            else:
                data = materialize(source["inputs"][row["input_recipe_ref"]])
                if sha(data) != row["input_sha256"]:
                    raise ValueError("generated input differs from declared recipe")
                haystack = output / (directory.name + ".txt")
                haystack.write_bytes(data)
                invocation = [
                    sys.executable, str(DRIVER), "--pattern", row["pattern"],
                    "--haystack", str(haystack), "--regime", row["regime"],
                    "--operations", "count", "--output", str(directory),
                    "--target-dir", str(target), "--production-ref", args.production_ref,
                    "--expected-source-fingerprint", fingerprint,
                ]
                with (output / (directory.name + ".log")).open("w") as log:
                    try:
                        result = subprocess.run(invocation, cwd=ROOT, env=env, stdout=log,
                                                stderr=subprocess.STDOUT, check=False, timeout=900)
                        returncode = result.returncode
                    except subprocess.TimeoutExpired:
                        returncode = None
                if returncode != 0:
                    diagnostic = (output / (directory.name + ".log")).read_text()
                    native_log = directory / "run.log"
                    if native_log.exists():
                        diagnostic += native_log.read_text()
                    failed = {
                        "contract": row, "production_fingerprint": fingerprint,
                        "controller": controller,
                        "status": "correctness_failure" if any(marker in diagnostic for marker in (
                            "assertion", "panicked at", "error[E")) else
                            "resource_timeout" if returncode is None else "collection_failure",
                        "exit_code": returncode, "command": invocation,
                        "diagnostic_sha256": sha(diagnostic.encode()),
                    }
                    save(receipt, failed)
                    summary["failed"] += 1
                    commit("Checkpoint failed coverage cell without admitting speed evidence")
                    continue
            profiles = verify_result(directory, row, fingerprint)
            ours, reference = profiles["regexity"]["Ir"], profiles["reference"]["Ir"]
            record = {
                "contract": row, "production_ref": args.production_ref,
                "production_fingerprint": fingerprint, "controller_head": command("git", "rev-parse", "HEAD"),
                "controller": controller,
                "status": "measured", "parity": "matched", "scope": "warm", "profiles": profiles,
                "regexity_ir": ours, "regex_ir": reference,
                "comparison": "win" if ours < reference else "loss",
                "provenance": identity(directory / "provenance.json"),
                "cold_measured": False,
            }
            save(receipt, record)
            summary["measured"] += 1
            summary["wins" if ours < reference else "losses_including_ties"] += 1
            summary["unmeasured_corpus_count"] = len(source["cells"]) - summary["measured"]
            save(output / "summary.json", summary)
            # Raw profiles and attestations are durable, ELF caches remain in ignored target/.
            commit("Checkpoint paired pinned Ir coverage cell and raw profiles")
        summary["unmeasured_corpus_count"] = len(source["cells"]) - summary["measured"]
        save(output / "summary.json", summary)
        commit("Record exact bounded coverage shard denominator")
        print(json.dumps(summary, sort_keys=True))


def summarize(args):
    ledger = load(inside(args.ledger))
    source = load(CORPUS)
    contracts = {row["id"]: row for row in source["cells"]}
    fingerprint = production_fingerprint()
    rows, attempts = {}, []
    for receipt in sorted(inside(args.evidence).glob("*/*.json")):
        record = load(receipt)
        if "contract" not in record:
            continue
        row = record["contract"]
        if contracts.get(row["id"]) != row:
            raise ValueError(f"receipt is not an exact declared contract: {receipt}")
        if record["production_fingerprint"] != fingerprint:
            raise ValueError(f"mixed production snapshots in coverage summary: {receipt}")
        attempts.append(identity(receipt))
        if record["status"] == "measured":
            if identity(receipt.parent / receipt.stem / "provenance.json") != record["provenance"]:
                raise ValueError("oracle/source provenance receipt SHA256 differs")
            profiles = verify_result(receipt.parent / receipt.stem, row, fingerprint)
            pair = profiles["regexity"]["Ir"], profiles["reference"]["Ir"]
            if (pair != (record["regexity_ir"], record["regex_ir"])
                    or record["comparison"] != ("win" if pair[0] < pair[1] else "loss")
                    or record["parity"] != "matched" or record["scope"] != "warm"):
                raise ValueError("receipt counters/verdict/scope differ from raw paired evidence")
        previous = rows.get(row["id"])
        if previous is not None and any(
                previous.get(key) != record.get(key)
                for key in ("status", "regexity_ir", "regex_ir", "parity")):
            raise ValueError(f"conflicting duplicate cell attempts: {row['id']}")
        rows[row["id"]] = record
    measured = [record for record in rows.values() if record["status"] == "measured"]
    wins = sum(record["regexity_ir"] < record["regex_ir"] for record in measured)
    unsupported = sum(row.get("status") == Status.UNSUPPORTED
                      for row in ledger["cells"] if row["scope"] == "corpus_count")
    report = {
        "schema": "regexity-coverage-summary-v1", "ledger": identity(args.ledger),
        "production_fingerprint": fingerprint, "attempts": attempts,
        "corpus_count": {
            "declared": len(contracts), "unique_attempted": len(rows), "paired_measured": len(measured),
            "strict_wins": wins, "losses_including_ties": len(measured) - wins,
            "ties": sum(record["regexity_ir"] == record["regex_ir"] for record in measured),
            "without_pairs": len(contracts) - len(measured),
            "statuses": dict(Counter(record["status"] for record in rows.values())),
            "applicability": {
                "confirmed_by_operation_oracle": len(measured),
                "unsupported_syntax_comparisons": unsupported,
                "unresolved": len(contracts) - len(measured) - unsupported,
                "excluded": 0,
                "regexity_correctness_required": len(contracts),
            },
        },
        "native": {"declared_contract_records": ledger["summary"]["native_contract_records"],
                   "fresh_pairs_in_this_collector": 0,
                   "qualification": "Retained native aliases/non-Ir axes are not unique paired cells."},
        "warm_measured": len(measured), "cold_measured": 0,
        "residuals": [
            {"id": record["contract"]["id"], "pattern": record["contract"]["pattern"],
             "regime": record["contract"]["regime"], "regexity_ir": record["regexity_ir"],
             "regex_ir": record["regex_ir"]}
            for record in measured if record["regexity_ir"] >= record["regex_ir"]
        ],
        "qualification": "Only verified raw paired cells at this exact production fingerprint. "
                         "No extrapolation from prior56 representative cells or historical corpus runs.",
    }
    save(inside(args.output), report)
    print(json.dumps(report["corpus_count"], sort_keys=True))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    subs = parser.add_subparsers(dest="action", required=True)
    make = subs.add_parser("inventory")
    make.add_argument("--output", required=True, type=Path)
    make.add_argument("--measurement-report", type=Path, action="append", default=[],
                      help="overlay verified source-scoped batch outcomes, not current-checkout claims")
    make.add_argument("--resources", type=Path, help="independently pinned measurement tool identities")
    make.add_argument("--compile-census", type=Path, help="source-bound census for this production pin")
    run = subs.add_parser("collect")
    run.add_argument("--ledger", required=True, type=Path)
    run.add_argument("--output", required=True, type=Path)
    run.add_argument("--target-dir", required=True, type=Path)
    run.add_argument("--production-ref", required=True)
    run.add_argument("--expression-index", required=True, type=int, action="append")
    run.add_argument("--regime", required=True, choices=REGIMES, action="append")
    summary = subs.add_parser("summarize")
    summary.add_argument("--ledger", required=True, type=Path)
    summary.add_argument("--evidence", required=True, type=Path)
    summary.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    if args.action == "inventory":
        inventory(args.output, args.measurement_report, args.resources, args.compile_census)
    elif args.action == "collect":
        collect(args)
    else:
        summarize(args)


if __name__ == "__main__":
    main()
