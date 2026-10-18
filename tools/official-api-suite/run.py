#!/usr/bin/env python3
"""Original cold API recipes. Inventory is not execution or performance evidence."""

import argparse
from collections import Counter
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = Path(__file__).resolve().parent
BENCHES = ROOT / "crates/regexity/benches"
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "benches/performance_runs"))
from native_source import (
    FrozenSource, add_stage_arguments, configure_stage, instruction_count, save, sha,
)
from native_region_artifact import profile_header_sha256
from build_snapshot import GeneratedSource

TARGETS = {
    "features": ("features", 157),
    "operation_attribution_gungraun": ("operation", 63),
    "pike_attribution": ("pike", 161),
    "cps_bound_attribution": ("cps", 15),
}
ORIGINAL_SOURCE_REF = "657bbb308329feb985fe7806116f47c881593a59"


def verify_original_sources():
    for path in sources():
        if path.is_relative_to(BENCHES) or path.name == "pike_idle_scan.sh":
            relative = str(path.relative_to(ROOT))
            original = subprocess.check_output(
                ["git", "show", f"{ORIGINAL_SOURCE_REF}:{relative}"], cwd=ROOT)
            if path.read_bytes() != original:
                raise ValueError(f"original source contract changed: {relative}")


class ApiSource(GeneratedSource):
    """Extend the shared admission identity with this collector's explicit knobs."""

    def current(self):
        identity = super().current()
        identity["api_suite_environment"] = {
            key: value for key, value in self.env.items() if key.startswith("API_SUITE_")}
        return identity

    def snapshot_generated(self, directory, name):
        return generated_sources(directory, name)


def generated_sources(directory, name):
    records = [json.loads(line) for line in (directory / f"{name}-build.log").read_text().splitlines()
               if line.startswith("{")]
    outputs = {Path(row["out_dir"]) for row in records
               if row.get("reason") == "build-script-executed"
               and "regexity-official-api-suite" in row["package_id"]}
    if len(outputs) != 1:
        raise ValueError("missing unique source-generating build script")
    destination = directory / "generated"
    destination.mkdir()
    retained = {}
    for source in sorted(outputs.pop().glob("*.rs")):
        target = destination / source.name
        shutil.copyfile(source, target)
        target.chmod(0o444)
        retained[str(target.relative_to(ROOT))] = sha(target.read_bytes())
    if not any(path.endswith("/original.rs") for path in retained):
        raise ValueError("build did not retain original callback AST")
    return retained


def verify_generated(records, directory, target):
    if not records:
        raise ValueError("missing retained native generated-source identity")
    expected_names = ({"original.rs", "benches.rs", "metadata.rs",
                       "native_snapshots.rs", "count_spans.rs"}
                      if target == "features" else {"original.rs"})
    expected_paths = {str((directory / "generated" / name).relative_to(ROOT))
                      for name in expected_names}
    if set(records) != expected_paths:
        raise ValueError("missing or substituted native generated-source set")
    for relative, expected in records.items():
        path = (ROOT / relative).resolve()
        if not path.is_relative_to(ROOT / "target") or sha(path.read_bytes()) != expected:
            raise ValueError("retained native generated source changed")


def table(text, name):
    return text.split(f"const {name}:", 1)[1].split("\n];", 1)[0]


def names(text, name):
    return re.findall(r'\bname: "([^"]+)"', table(text, name))


def feature_helper():
    path = PACKAGE / "generate.py"
    spec = importlib.util.spec_from_file_location("original_feature_metadata", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def registry(target):
    text = (BENCHES / f"{target}.rs").read_text()
    rows = []
    if target == "features":
        helper = feature_helper()
        for match in helper.rows():
            axis, ty, name, pattern, flags, corpus, work, portable, expected, reps = match.groups()
            pattern = pattern[2:-1] if pattern.startswith('r"') else json.loads(pattern)
            reason = helper.unsupported(flags, work, pattern, corpus)
            rows.append({
                "selector": name, "operation": work, "repetitions": int(reps or 1),
                "engines": ["ours"] if reason else ["ours", "regex"],
                "reference_status": "missing-same-job-wrapper" if reason else "independent-companion",
                "reference_reason": reason or None,
                "original_reference_arm": False,
            })
        source = (BENCHES / "feature_cases.rs").read_text()
        set_names = re.findall(r'\bname: "(set/[^"]+)"', source)
        if len(set_names) != 6:
            raise ValueError("original six set jobs changed")
        rows.extend({
            "selector": name, "operation": "set", "repetitions": 1,
            "engines": ["ours", "regex"], "original_reference_arm": False,
            "reference_status": "independent-companion",
        } for name in set_names)
    elif target == "operation_attribution_gungraun":
        group = text.split("library_benchmark_group!(", 1)[1].split("\n);", 1)[0]
        registered = [name.strip() for name in group.split("benchmarks =", 1)[1].split(",")
                      if name.strip()]
        for name in registered:
            operation = (
                "IsMatchAt" if name.endswith("is_match_at") else
                "pushFind" if name == "delegated_push_find" else
                "IsMatch" if name.endswith("is_match") else
                "Captures" if name.endswith("captures") else
                "Find" if name.endswith("find") else
                "SplitN" if "_splitn_" in name else
                "Split" if "_split_" in name else
                "ReplaceAll" if "_replace_" in name else None)
            if operation is None:
                raise ValueError(f"unknown original operation {name}")
            rows.append({
                "selector": name, "operation": operation,
                "repetitions": 128 if operation in ("SplitN", "Split", "ReplaceAll", "pushFind") else 1024,
                "engines": ["ours"], "reference_status": "missing-original-reference",
                "original_reference_arm": False,
            })
        expected = {"IsMatch": 37, "IsMatchAt": 1, "Find": 2, "Captures": 2,
                    "ReplaceAll": 10, "Split": 6, "SplitN": 4, "pushFind": 1}
        if Counter(row["operation"] for row in rows) != expected:
            raise ValueError("original registered operation grain changed")
    elif target == "pike_attribution":
        fixed = names(text, "CASES")
        geometric = names(text, "GEOMETRIC_CASES")
        absolute = names(text, "ABSOLUTE_CASES")
        if (len(fixed), len(geometric), len(absolute)) != (22, 11, 2):
            raise ValueError("original Pike tables changed")
        operations = {}
        for table_name in ("CASES", "GEOMETRIC_CASES", "ABSOLUTE_CASES"):
            for case_name, run in re.findall(
                    r'name: "([^"]+)".*?\brun: ([^\n]+)', table(text, table_name), re.S):
                if ".is_match(" in run:
                    operations[case_name] = "IsMatch"
                elif ".captures(" in run and "capture_checksum" in run:
                    operations[case_name] = "Captures"
                else:
                    raise ValueError(f"unknown original Pike operation: {case_name}")
        for name in fixed:
            rows.append({
                "selector": name, "operation": operations[name], "repetitions": 512,
                "engines": ["ours", "regex"], "reference_status": "original-paired",
                "original_reference_arm": True,
            })
        # Preserve campaign traversal order, retaining overlapping recipe membership.
        recipes = {}
        for campaign, cases, lengths, regimes in (
            ("old", geometric, (256, 4096, 65536), ("sparse", "dense")),
            ("new", geometric, (256, 4096, 8192), ("sparse", "dense", "unicode")),
            ("absolute", absolute, (256, 4096, 8192), ("sparse", "dense", "unicode")),
        ):
            for case in cases:
                for regime in regimes:
                    for length in lengths:
                        recipes.setdefault(f"{case}/{regime}/{length}", []).append(campaign)
        for selector, memberships in recipes.items():
            rows.append({
                "selector": selector, "campaigns": memberships,
                "operation": operations[selector.split("/")[0]], "repetitions": 1,
                "engines": ["ours"], "reference_status": "missing-original-reference",
                "native_oracle": "same-operation regex, separate parity process only",
                "original_reference_arm": False,
            })
    else:
        cases = names(text, "CASES")
        if len(cases) != 5:
            raise ValueError("original CPS-bound registry changed")
        for case in cases:
            for length in (256, 4096, 65536):
                rows.append({
                    "selector": f"{case}/{length}",
                    "operation": "Captures" if case == "nullable-choice-paths" else "IsMatch",
                    "repetitions": 1, "engines": ["ours"],
                    "reference_status": "missing-original-reference",
                    "native_oracle": "same-operation regex, separate parity process only",
                    "original_reference_arm": False,
                })
    if len(rows) != TARGETS[target][1] or len({row["selector"] for row in rows}) != len(rows):
        raise ValueError(f"complete original inventory changed: {target}: {len(rows)}")
    return [dict(row, target=target, case_index=index, status="not-run", Ir=None)
            for index, row in enumerate(rows)]


def inventory():
    verify_original_sources()
    rows = [row for target in TARGETS for row in registry(target)]
    return {
        "schema": "regexity-original-api-suite-inventory-v1",
        "global_coverage_complete": False, "actual_measured_arms": 0,
        "logical_jobs": len(rows), "rows": rows,
        "original_source_ref": ORIGINAL_SOURCE_REF,
        "source_sha256": {str(path.relative_to(ROOT)): sha(path.read_bytes())
                          for path in sources()},
        "warning": "Explicit not-run census; no native Ir or performance claim",
    }


def sources():
    paths = [BENCHES / f"{target}.rs" for target in TARGETS]
    paths += [BENCHES / name for name in (
        "feature_cases.rs", "corpus.rs", "sherlock.txt", "pike_geometric.sh",
        "cps_bound_geometric.sh")]
    paths += list((ROOT / "tools/features-warmed/src").glob("*.rs"))
    paths += [ROOT / "tools/features-warmed/generate.py",
              ROOT / "tools/expression-bench/pike_idle_scan.sh",
              ROOT / "benches/performance_runs/native_region_artifact.py",
              ROOT / "tools/focused-instructions/run.py"]
    return paths


def record(log, prefix):
    records = [json.loads(line.removeprefix(prefix)) for line in log.read_text().splitlines()
               if line.startswith(prefix)]
    if len(records) != 1:
        raise ValueError(f"expected exactly one {prefix} certificate")
    return records[0]


def verify_input(certificate, target, index):
    if (set(certificate) != {"target", "index", "input_bytes", "input_sha256"}
            or certificate["target"] != target or certificate["index"] != str(index)
            or type(certificate["input_bytes"]) is not int or certificate["input_bytes"] < 0
            or not re.fullmatch(r"[0-9a-f]{64}", certificate["input_sha256"])):
        raise ValueError("native input certificate differs from selected original recipe")


def verify_measured_log(arm, directory, engine, parity):
    log = directory / f"{engine}.log"
    if arm["log"] != str(log.relative_to(ROOT)) or sha(log.read_bytes()) != arm["log_sha256"]:
        raise ValueError("missing or changed measured process/setup log")
    observed = record(log, "API_SUITE_INPUT ")
    if observed != arm["input"] or observed != parity["input"]:
        raise ValueError("measured setup/input certificate differs from isolated parity")


def collect(args):
    verify_original_sources()
    row = registry(args.target)[args.case_index]
    env = os.environ.copy()
    env.update(CARGO_BUILD_JOBS="1", CARGO_TARGET_DIR=str(args.target_dir),
               RUSTC_WRAPPER="", REGEXITY_MUTANTS="1",
               API_SUITE_TARGET=args.target, API_SUITE_INDEX=str(args.case_index),
               API_SUITE_SELECTOR=row["selector"], API_SUITE_ENGINE="ours")
    guard = ApiSource(args, args.production_ref, PACKAGE, env, extra=sources())
    recipe = dict(row, temperature="original-cold-no-matcher-warmup",
                  parity="separate native process; never in measured setup")
    manifest = ["--manifest-path", str(PACKAGE / "Cargo.toml"),
                "--no-default-features", "--features", TARGETS[args.target][0]]
    if args.resume:
        result = json.loads((args.output / "measurement.json").read_text())
        guard.resume(result["source_identity"])
        if result["recipe"] != recipe:
            raise ValueError("resume original recipe differs")
        expected_engines = set() if args.parity_only else set(row["engines"])
        if set(result["profiles"]) != expected_engines:
            raise ValueError("resume lacks the exact complete selected native arm set")
        if result["status"] != ("native-parity-only" if args.parity_only else "measured"):
            raise ValueError("resume measurement mode differs")
        if sha((args.output / "parity.log").read_bytes()) != result["parity_log_sha256"]:
            raise ValueError("resume native parity log changed")
        if record(args.output / "parity.log", "API_SUITE_PARITY ") != result["parity"]:
            raise ValueError("resume native parity certificate differs")
        verify_input(result["parity"]["input"], args.target, args.case_index)
        verify_generated(result["parity_generated_source_sha256"],
                         args.output / "parity-artifact", args.target)
        if result["parity_generated_source_sha256"] != result["parity_artifact"]["generated_source_sha256"]:
            raise ValueError("parity source evidence belongs to another build")
        for engine, arm in result["profiles"].items():
            if arm["engine"] != engine:
                raise ValueError("resume native engine identity differs")
            verify_measured_log(arm, args.output, engine, result["parity"])
            arm_env = env | {"API_SUITE_ENGINE": arm["engine"]}
            arm_guard = ApiSource(args, args.production_ref, PACKAGE, arm_env, extra=sources())
            verify_generated(arm["generated_source_sha256"],
                             args.output / f"artifact-{engine}", args.target)
            if arm["generated_source_sha256"] != arm["artifact"]["generated_source_sha256"]:
                raise ValueError("measured source evidence belongs to another build")
            arm_guard.verify_binary(arm["artifact"], recipe)
            arm_guard.verify_profiles({arm["engine"]: arm}, arm["artifact"])
            if arm["Ir"] <= 0:
                raise ValueError("resume requires positive actual Ir")
            expected_invocation = [
                str(ROOT / arm["artifact"]["path"]), "*::native", "--nocapture",
                "--home", str(args.output / arm["engine"])]
            if arm["invocation"] != expected_invocation:
                raise ValueError("resume native invocation differs")
        if sha((args.output / "parity.log").read_bytes()) != result["parity_log_sha256"]:
            raise ValueError("resume native parity log changed")
        guard.verify_binary(result["parity_artifact"], recipe)
        if record(args.output / "parity.log", "API_SUITE_PARITY ") != result["parity"]:
            raise ValueError("resume native parity certificate differs")
        if (result.get("schema") != "regexity-original-api-suite-v1"
                or result.get("global_coverage_complete") is not False
                or result["inventory"] != census_for(args.target, args.case_index, result["profiles"])):
            raise ValueError("resume complete inventory or admission status differs")
        return result
    args.output.mkdir(parents=True, exist_ok=False)
    invocation = ["cargo", "build", "--release", "--locked", *manifest, "--bin", "native_parity"]
    binary, parity_artifact = guard.build(
        invocation, env, args.output / "parity-artifact", "native_parity", recipe)
    parity_generated = parity_artifact["generated_source_sha256"]
    parity_log = args.output / "parity.log"
    with parity_log.open("w") as stream:
        subprocess.run([str(binary)], cwd=ROOT, env=env, stdout=stream,
                       stderr=subprocess.STDOUT, check=True)
    guard.assert_frozen()
    guard.verify_binary(parity_artifact, recipe)
    parity = record(parity_log, "API_SUITE_PARITY ")
    verify_input(parity["input"], args.target, args.case_index)
    profiles = {}
    if not args.parity_only:
        for engine in row["engines"]:
            arm_env = env | {"API_SUITE_ENGINE": engine}
            arm_guard = ApiSource(args, args.production_ref, PACKAGE, arm_env, extra=sources())
            binary, artifact = arm_guard.build(
                ["cargo", "bench", "--locked", *manifest, "--bench", "official_api", "--no-run"],
                arm_env, args.output / f"artifact-{engine}", "official_api", recipe)
            generated = artifact["generated_source_sha256"]
            invocation = arm_guard.profile(
                binary, artifact, arm_env, args.output / engine,
                args.output / f"{engine}.log", "*::native")
            log = args.output / f"{engine}.log"
            observed = record(log, "API_SUITE_INPUT ")
            if observed != parity["input"]:
                raise ValueError("cold measured input differs from isolated parity")
            paths = list((args.output / engine).rglob("*.out"))
            if len(paths) != 1:
                raise ValueError("expected one original native raw region")
            data = paths[0].read_bytes()
            lines = data.decode().splitlines()
            instructions = instruction_count(data, paths[0])
            profile = {
                "engine": engine, "Ir": instructions,
                "profile": str(paths[0].relative_to(ROOT)), "profile_sha256": sha(data),
                "header_sha256": profile_header_sha256(data),
                "command": next(line for line in lines if line.startswith("cmd:")),
                "artifact": artifact, "invocation": invocation,
                "generated_source_sha256": generated,
                "log": str(log.relative_to(ROOT)), "log_sha256": sha(log.read_bytes()),
                "input": observed,
            }
            verify_measured_log(profile, args.output, engine, parity)
            arm_guard.verify_profiles({engine: profile}, artifact)
            profiles[engine] = profile
    census = census_for(args.target, args.case_index, profiles)
    result = {
        "schema": "regexity-original-api-suite-v1",
        "source_identity": guard.identity, "recipe": recipe,
        "parity": parity, "parity_artifact": parity_artifact,
        "parity_generated_source_sha256": parity_generated,
        "parity_log_sha256": sha(parity_log.read_bytes()), "profiles": profiles,
        "global_coverage_complete": False, "inventory": census,
        "status": "native-parity-only" if args.parity_only else "measured",
    }
    save(args.output / "measurement.json", result)
    return result


def census_for(target, case_index, profiles):
    census = inventory()
    census["actual_measured_arms"] = len(profiles)
    for entry in census["rows"]:
        if (entry["target"], entry["case_index"]) == (target, case_index):
            entry["status"] = "measured" if profiles else "native-parity-only"
            entry["Ir"] = {engine: arm["Ir"] for engine, arm in profiles.items()} or None
    return census


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_stage_arguments(parser)
    parser.add_argument("--inventory", action="store_true")
    parser.add_argument("--target", choices=tuple(TARGETS))
    parser.add_argument("--case-index", type=int)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--target-dir", type=Path)
    parser.add_argument("--parity-only", action="store_true")
    parser.add_argument("--resume", action="store_true")
    args = parser.parse_args()
    if args.inventory:
        print(json.dumps(inventory(), indent=2, sort_keys=True))
        return
    if args.print_source_fingerprint:
        configure_stage(parser, args)
        return
    if any(getattr(args, key) is None for key in ("target", "case_index", "output", "target_dir")):
        parser.error("require --target --case-index --output --target-dir")
    if not 0 <= args.case_index < len(registry(args.target)):
        parser.error("case-index outside complete original registry")
    for key in ("output", "target_dir"):
        path = getattr(args, key).resolve()
        if not path.is_relative_to(ROOT / "target"):
            parser.error("all artifacts must stay below checkout target/")
        setattr(args, key, path)
    args.production_ref = configure_stage(parser, args)
    print(json.dumps(collect(args)["profiles"], sort_keys=True))


if __name__ == "__main__":
    main()
