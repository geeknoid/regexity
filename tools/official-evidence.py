#!/usr/bin/env python3
"""Validate original official native pairs without substituting warmed corpus jobs."""

import argparse
from collections import Counter
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "benches/performance_runs"))
from family_replay import load, save
from native_source import FrozenSource, require_committed_source, sha

NONMATCHING = {"memory", "compile_time", "codegen", "command_gungraun"}


def module(directory):
    path = ROOT / "tools" / directory / "run.py"
    sys.path.insert(0, str(path.parent))
    spec = importlib.util.spec_from_file_location(directory.replace("-", "_"), path)
    result = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(result)
    return result


def inside(relative):
    path = (ROOT / relative).resolve()
    if not path.is_relative_to(ROOT):
        raise ValueError("official evidence escapes checkout")
    return path


def inventory():
    declared = load(ROOT / "benches/performance_runs/native_source_inventory.json")
    bounded, api, operation = (module(name) for name in (
        "official-bounded", "official-api-suite", "official-operation-suite"))
    api.verify_original_sources()
    operation.verify_original_sources()
    targets = []
    for contract in declared["targets"]:
        name = contract["name"]
        if sha(inside(contract["source"]).read_bytes()) != contract["source_sha256"]:
            raise ValueError(f"original native benchmark changed: {name}")
        rows = None
        if name in bounded.TARGETS:
            engines = bounded.TARGETS[name][2]
            rows = [
                {"id": f"{name}/{index}/{engine}", "target": name,
                 "case_index": index, "selector": selector, "engine": engine,
                 "reference": "regex"}
                for index, selector in enumerate(bounded.registry(name))
                for engine in engines if engine != "regex"
            ]
        elif name in api.TARGETS:
            rows = [
                {"id": f"{name}/{row['case_index']}/ours", "target": name,
                 "case_index": row["case_index"], "selector": row["selector"],
                 "engine": "ours", "reference": "regex" if "regex" in row["engines"] else None}
                for row in api.registry(name)
            ]
        elif name in operation.TARGETS:
            rows = [
                {"id": f"{name}/{index}/ours", "target": name, "case_index": index,
                 "selector": selector, "engine": "ours",
                 "reference": None if name == "reverse_gungraun" else "regex"}
                for index, selector in enumerate(operation.selectors(name))
            ]
        targets.append({
            "target": name, "contract": contract,
            "axis": "nonmatching_or_adapter" if name in NONMATCHING else "runtime",
            "pairs": rows,
            "status": "registered" if rows is not None else
                      "separate_metric" if name in NONMATCHING else "collector_registry_gap",
        })
    return targets


def guard_for(identity, package, extra, guard_type=FrozenSource):
    reference = identity["production_ref"]
    require_committed_source(reference)
    args = argparse.Namespace(
        stage=identity["stage"], expected_source_fingerprint=identity["expected_source_fingerprint"],
        approved_combined_source_ref=identity["approved_combined_source_ref"])
    env = os.environ.copy()
    # Secret digests in a recorded environment are not executable values.
    for key, value in identity["environment"].items():
        if isinstance(value, str):
            env[key] = value
    if "api_suite_environment" in identity:
        env.update(identity["api_suite_environment"])
    guard = guard_type(args, reference, package, env, extra=extra)
    guard.resume(identity)
    return guard


def bounded_pairs(path, report, source_ref):
    bounded = module("official-bounded")
    recipe = report["recipe"]
    target, index = recipe["suite"], recipe["case_index"]
    selectors = bounded.registry(target)
    if not 0 <= index < len(selectors) or recipe["selector"] != selectors[index]:
        raise ValueError("official selector differs from original registry")
    expected_recipe = bounded.recipe_for(target, index)
    expected_recipe["engines"] = list(expected_recipe["engines"])
    if recipe != expected_recipe:
        raise ValueError("official recipe changes original lifecycle, reduction or operation")
    if report["source_identity"]["production_ref"] != source_ref:
        raise ValueError("official report engine pin differs")
    expected_engines = set(bounded.TARGETS[target][2])
    if set(report["profiles"]) != expected_engines or set(report["commands"]) != expected_engines:
        raise ValueError("official report omits a native timed arm")
    extra = (
        bounded.source(target), ROOT / "crates/regexity/benches/instruction_baseline.json",
        ROOT / "benches/performance_runs/native_source_inventory.json",
        ROOT / "crates/regexity/Cargo.toml",
        ROOT / "benches/performance_runs/native_region_artifact.py",
    )
    guard = guard_for(report["source_identity"], bounded.PACKAGE, extra)
    guard.verify_binary(report["isolated_parity_artifact"], recipe)
    parity = bounded.read_parity(path.parent / "parity.log", target, index, selectors[index])
    if parity != report["parity"]:
        raise ValueError("separate native oracle differs from recorded parity")
    for engine, profile in report["profiles"].items():
        arm_guard = guard_for(profile["source_identity"], bounded.PACKAGE, extra)
        if (profile["source_identity"]["production_ref"] != source_ref
                or profile["source_identity"]["environment"]["REGEXITY_OFFICIAL_ENGINE"] != engine):
            raise ValueError("measured native arm source/selector differs")
        arm_guard.verify_binary(profile["artifact"], recipe)
        arm_guard.verify_profiles({engine: profile}, profile["artifact"])
        expected = [
            str(ROOT / profile["artifact"]["path"]), "*::native", "--nocapture",
            "--home", str(path.parent / engine),
        ]
        if report["commands"][engine] != expected:
            raise ValueError("official invocation changes the native measurement boundary")
        observed = bounded.read_attestation(
            path.parent / f"{engine}.log", target, index, selectors[index],
            "ORIGINAL_OFFICIAL_INPUT ")
        if observed != {key: value for key, value in parity.items()
                        if key not in ("regexity", "reference", "forced-cps")}:
            raise ValueError("measured native setup differs from separate parity")
    if "forced-cps" in expected_engines and parity.get("forced-cps") != parity["reference"]:
        raise ValueError("forced native arm does not match the independent oracle")
    return [
        (f"{target}/{index}/{engine}", profile["Ir"], report["profiles"]["regex"]["Ir"])
        for engine, profile in report["profiles"].items() if engine != "regex"
    ]


def resumed_pairs(path, report, source_ref, directory):
    collector = module(directory)
    identity = report["source_identity"]
    if identity["production_ref"] != source_ref:
        raise ValueError("official report engine pin differs")
    recipe = report["recipe"]
    target = recipe["target"]
    index = recipe["case_index"] if directory == "official-api-suite" else recipe["index"]
    args = argparse.Namespace(
        target=target, case_index=index, output=path.parent,
        target_dir=inside(identity["environment"]["CARGO_TARGET_DIR"]),
        stage=identity["stage"], production_ref=source_ref,
        expected_source_fingerprint=identity["expected_source_fingerprint"],
        approved_combined_source_ref=identity["approved_combined_source_ref"],
        resume=True, parity_only=report.get("status") == "native-parity-only", smoke=False)
    verified = collector.collect(args)
    if verified != report:
        raise ValueError("official retained report changed while validating")
    if not {"ours", "regex"} <= set(verified["profiles"]):
        return []
    return [(f"{target}/{index}/ours", verified["profiles"]["ours"]["Ir"],
             verified["profiles"]["regex"]["Ir"])]


def aggregate(report_paths, source_ref):
    source_ref = subprocess.check_output(
        ["git", "rev-parse", "--verify", "--end-of-options", source_ref + "^{commit}"],
        cwd=ROOT, text=True).strip()
    require_committed_source(source_ref)
    targets = inventory()
    expected = {pair["id"]: pair for target in targets for pair in (target["pairs"] or [])}
    results, artifacts = {}, []
    for argument in report_paths:
        path = inside(argument)
        report = load(path)
        schema = report.get("schema")
        if schema == "regexity-original-official-bounded-v1":
            pairs = bounded_pairs(path, report, source_ref)
        elif schema == "regexity-original-api-suite-v1":
            pairs = resumed_pairs(path, report, source_ref, "official-api-suite")
        elif schema == "regexity-official-operation-suite-v1":
            pairs = resumed_pairs(path, report, source_ref, "official-operation-suite")
        else:
            raise ValueError(f"no original-native certificate adapter for {path}")
        artifacts.append({"path": str(path.relative_to(ROOT)), "sha256": sha(path.read_bytes())})
        for identifier, ours, reference in pairs:
            if identifier not in expected or identifier in results:
                raise ValueError(f"unexpected/overlapping official pair: {identifier}")
            if any(type(value) is not int or value <= 0 for value in (ours, reference)):
                raise ValueError("official paired Ir must be strictly positive integers")
            results[identifier] = {
                **expected[identifier], "regexity_ir": ours, "regex_ir": reference,
                "status": "wins" if ours < reference else "losses" if ours > reference else "ties",
                "evidence": artifacts[-1], "retained_evidence_verified": True,
            }
    for target in targets:
        if target["pairs"] is not None:
            target["pairs"] = [
                results.get(pair["id"], dict(pair, status="unmeasured",
                                             retained_evidence_verified=False))
                for pair in target["pairs"]]
            target["statuses"] = dict(Counter(pair["status"] for pair in target["pairs"]))
            target["coverage_complete"] = all(
                pair["retained_evidence_verified"] for pair in target["pairs"])
    counts = Counter(row["status"] for row in results.values())
    registry_complete = all(
        target["pairs"] is not None for target in targets if target["axis"] == "runtime")
    complete = registry_complete and len(results) == len(expected)
    return {
        "schema": "regexity-official-aggregate-gate-v1", "source_ref": source_ref,
        "metric": "Gungraun Ir", "targets": targets, "target_count": len(targets),
        "registered_pair_obligations": len(expected), "validated_pairs": len(results),
        "unmeasured_registered_pairs": len(expected) - len(results), "statuses": dict(counts),
        "strict_wins": counts["wins"], "reports": artifacts,
        "registry_complete": registry_complete, "coverage_complete": complete,
        "applicable_pair_denominator": len(expected) if registry_complete else None,
        "all_win": complete and counts["wins"] == len(expected) and bool(expected),
        "qualification": (
            "Original per-target native callbacks only. Missing collectors/references remain "
            "blocking obligations; registry counts are not semantic exclusion certificates. "
            "No warmed corpus Count substitution, scope quotient or inferred unsupported wins."
        ),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-ref", required=True)
    parser.add_argument("--report", type=Path, action="append", default=[])
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    result = aggregate(args.report, args.source_ref)
    output = inside(args.output)
    output.parent.mkdir(parents=True, exist_ok=True)
    save(output, result)
    print(json.dumps({key: value for key, value in result.items() if key != "targets"}))
    if not result["all_win"]:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
