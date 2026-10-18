#!/usr/bin/env python3
"""Cold original family callbacks; inventory/compiler obligations are never quotiented."""

import argparse
from collections import Counter
import importlib.util
import json
import os
from pathlib import Path
import re
import shlex
import subprocess
import sys
import tarfile

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = Path(__file__).resolve().parent
APPROVED = "657bbb308329feb985fe7806116f47c881593a59"
TARGETS = {
    "count_family_attribution": (288, 12, "db2f804590478783eaad76dd53e9c13b469accfac0341749a35a638eb12ec7c2"),
    "p12_family_attribution": (1200, 144, "602dcb85265f40ad80e83d2f638d0395692b1ee8449a4f3425609b2c6641194e"),
    "pike_count_attribution": (1872, 0, "5158aa167315b42ba269f15bed1fc65a3a5845efb195ef47b8a05b9f641bf698"),
}
RECIPES = (
    "crates/regexity/benches/count_family_attribution.sh",
    "crates/regexity/benches/p12_family_attribution.sh",
    "tools/expression-bench/literal_miss_calibration.sh",
    "tools/expression-bench/pike_count_attribution.sh",
    "benches/performance_runs/count_family_threshold_evidence.json",
)
sys.path.insert(0, str(ROOT / "tools"))
from native_source import (
    FrozenSource, add_stage_arguments, configure_stage, digest, locked,
    require_committed_source, save, sha,
)


def file_sha(path):
    return sha(path.read_bytes())


def verify_sources():
    for target, (_, _, expected) in TARGETS.items():
        path = ROOT / f"crates/regexity/benches/{target}.rs"
        if file_sha(path) != expected:
            raise ValueError(f"original benchmark source contract changed: {target}")
    for relative in RECIPES:
        committed = subprocess.check_output(["git", "show", f"{APPROVED}:{relative}"], cwd=ROOT)
        if (ROOT / relative).read_bytes() != committed:
            raise ValueError(f"original benchmark recipe changed: {relative}")


def validate_inventory(target, inventory):
    runtime, compiler = inventory["runtime"], inventory["compiler"]
    if (len(runtime), len(compiler)) != TARGETS[target][:2]:
        raise ValueError("incomplete native runtime/compiler membership census")
    keys = []
    for row in runtime:
        job = row["job"]
        if job["target"] != target or row["compiler_job"] or row["repetitions"] != 1:
            raise ValueError("invalid native membership or repetition contract")
        if row["setup_search_calls"] != 0 or row["temperature"] != "cold-first-operation":
            raise ValueError("cold native membership must not execute setup searches")
        if not re.fullmatch(r"[0-9a-f]{64}", row["input_sha256"]):
            raise ValueError("native input needs actual materialized byte identity")
        if job["operation"] not in ("Count", "Find", "Captures", "IsMatch"):
            raise ValueError("unsupported operation may not become a Count proxy")
        keys.append(digest(job))
    if len(set(keys)) != len(keys):
        raise ValueError("duplicate native function membership")
    if any(not row["compiler_job"] or row["matching_runtime_ir"] for row in compiler):
        raise ValueError("compiler jobs cannot be matching runtime instruction evidence")
    if target == "count_family_attribution":
        evidence = json.loads((ROOT / RECIPES[-1]).read_text())
        expected = [
            {key: family[key] for key in ("name", "low", "high", "points")}
            for family in evidence["families"]
        ]
        if inventory["thresholds"] != expected:
            raise ValueError("selected planner thresholds differ from the approved recipe")
        if Counter(row["job"]["variant"] for row in runtime) != dict.fromkeys(
                ("selected", "fixed-4096", "common-prefix", "literal-set"), 72):
            raise ValueError("Count variants were deduplicated")
        content_keys = {
            (row["job"]["name"], row["job"]["regime"], row["input_sha256"])
            for row in runtime
        }
        if len(content_keys) != 56 or len({
                (*key, variant) for key in content_keys
                for variant in ("selected", "fixed-4096", "common-prefix", "literal-set")}) != 224:
            raise ValueError("Count dense content aliases differ; every requested job must remain")
    elif target == "p12_family_attribution":
        if inventory["core_operations"] != {"Count": 23, "Find": 47, "Captures": 1, "IsMatch": 1}:
            raise ValueError("P12 native operation membership changed")
        if Counter(row["job"]["scope"] for row in runtime) != {"core": 1152, "literal-miss": 48}:
            raise ValueError("P12 literal-miss extension or core is incomplete")
        literal = [row["job"] for row in runtime if row["job"]["scope"] == "literal-miss"]
        expected_names = {
            "primary-exact-literal", "literal-miss-bytes", "literal-miss-foobar",
            "literal-miss-qwerty", "literal-miss-repeated", "literal-miss-short",
            "literal-miss-long", "literal-miss-unicode",
        }
        expected_members = {
            (name, length) for name in expected_names
            for length in (256, 257, 4096, 4097, 8192, 8193)
        }
        if {(job["name"], job["length"]) for job in literal} != expected_members:
            raise ValueError("P12 literal-miss exact original membership changed")
        for job in literal:
            partition = ("calibration" if job["name"] == "primary-exact-literal"
                         and job["length"] in (256, 4096) else "held-out")
            if job["partition"] != partition:
                raise ValueError("P12 literal-miss calibration/held-out partition changed")
        core = [row for row in runtime if row["job"]["scope"] == "core"]
        if Counter(row["job"]["operation"] for row in core if row["bytes"]) != {"Count": 48, "Find": 64}:
            raise ValueError("P12 byte-mode operation axis changed")
        if {row["job"]["name"] for row in core if row["dialect"] != "Rust"} != {"count-cps"}:
            raise ValueError("P12 dialect-specific source membership changed")
    else:
        expected = {
            "default": 256, "floor": 128, "unbanded": 128, "scanner": 320,
            "scanner-alternatives": 400, "scanner-normalized": 320, "scanner-rejections": 320,
        }
        if Counter(row["job"]["scope"] for row in runtime) != expected:
            raise ValueError("Pike scope aliases were deduplicated or omitted")
        for row in runtime:
            job = row["job"]
            pointer = job["variant"] == "count-cps" or job["scope"] in (
                "scanner-normalized", "scanner-rejections")
            if job["pointer_boundary"] != pointer:
                raise ValueError("Pike original pointer boundary changed")
            if pointer and job["reference_status"] != "gap-no-original-matching-pointer-reference":
                raise ValueError("missing pointer references cannot be invented")


def generated_sources(directory, target):
    messages = [
        json.loads(line) for line in (directory / f"{target}-build.log").read_text().splitlines()
        if line.startswith("{")
    ]
    paths = [
        Path(row["out_dir"]) / "native.rs" for row in messages
        if row.get("reason") == "build-script-executed"
        and "regexity-official-family-suite" in row["package_id"]
    ]
    if len(paths) != 1:
        raise ValueError("native build must retain exactly one generated source module")
    path = paths[0].resolve()
    if not path.is_relative_to(ROOT / "target"):
        raise ValueError("generated source escapes target directory")
    original = ROOT / f"crates/regexity/benches/{os.environ['OFFICIAL_FAMILY_TARGET']}.rs"
    source = original.read_text()
    source = source[source.index("use regexity::"):]
    at = source.find("\n#[cfg(test)]")
    body, tests = (source, "") if at == -1 else (source[:at], source[at:])
    expected = (
        '#[allow(dead_code, reason = "original CLI and compiler jobs remain inventoried")]\n'
        f"pub mod native {{\n{body}\n"
        f"{(PACKAGE / 'src' / original.name).read_text()}\n{tests}\n}}\n"
    ).encode()
    if path.read_bytes() != expected:
        raise ValueError("compiled native module differs from deterministic original-source adapter")
    paths = [path]
    if os.environ["OFFICIAL_FAMILY_TARGET"] == "p12_family_attribution":
        paths.append(path.parent / "observations.rs")
    return {str(path.relative_to(ROOT)): file_sha(path) for path in paths}


def verify_generated(records):
    if not records:
        raise ValueError("native executable lacks generated-source identities")
    for relative, expected in records.items():
        path = (ROOT / relative).resolve()
        if not path.is_relative_to(ROOT / "target") or file_sha(path) != expected:
            raise ValueError("compiled generated native source changed")


def retained(path):
    return {"path": str(path.relative_to(ROOT)), "sha256": file_sha(path)}


def archive(path, files):
    expected = {str(item.relative_to(ROOT)): file_sha(item) for item in files}
    with tarfile.open(path, "w:gz") as bundle:
        for relative in sorted(expected):
            bundle.add(ROOT / relative, arcname=relative, recursive=False)
    return {**retained(path), "members": expected}


def verify_archive(record):
    path = verify_file(record)
    with tarfile.open(path, "r:gz") as bundle:
        members = bundle.getmembers()
        if len(members) != len(record["members"]) or {item.name for item in members} != set(record["members"]):
            raise ValueError("durable raw archive membership changed")
        for item in members:
            if not item.isfile() or not (ROOT / item.name).resolve().is_relative_to(ROOT):
                raise ValueError("raw archive contains a non-file or escaping member")
            stream = bundle.extractfile(item)
            if stream is None or sha(stream.read()) != record["members"][item.name]:
                raise ValueError("durable raw archive member bytes changed")


def verify_file(record):
    path = ROOT / record["path"]
    if not path.resolve().is_relative_to(ROOT) or file_sha(path) != record["sha256"]:
        raise ValueError("retained native evidence bytes changed")
    return path


def read_profile(path, binary):
    data = path.read_bytes()
    lines = data.decode().splitlines()
    events = next((line.split()[1:] for line in lines if line.startswith("events:")), [])
    summary = next((line.split()[1:] for line in lines if line.startswith("summary:")), [])
    if "Ir" not in events or len(summary) <= events.index("Ir"):
        raise ValueError("native profile lacks a raw instruction summary")
    instructions = int(summary[events.index("Ir")])
    if instructions <= 0:
        raise ValueError("native raw Ir must be strictly positive")
    command = next((line for line in lines if line.startswith("cmd:")), "")
    arguments = shlex.split(command.removeprefix("cmd:").strip())
    if not arguments or arguments[0] != str(ROOT / binary["path"]):
        raise ValueError("raw profile command does not identify the immutable measured ELF")
    header = []
    for line in data.splitlines(keepends=True):
        if line.startswith((b"ob=", b"fl=", b"fn=")):
            break
        header.append(line)
    return {
        "profile": str(path.relative_to(ROOT)), "profile_sha256": sha(data),
        "header_sha256": sha(b"".join(header)), "command": command, "Ir": instructions,
    }


def verify_certificate(certificate, row, guard, binary, control):
    guard.verify_binary(binary)
    guard.verify_binary(control)
    if certificate["job"] != row["job"] or certificate["input_sha256"] != row["input_sha256"]:
        raise ValueError("native certificate belongs to another membership/input")
    if certificate["executable_sha256"] != binary["sha256"]:
        raise ValueError("native certificate identifies another measured executable")
    if certificate["oracle_executable_sha256"] != control["sha256"]:
        raise ValueError("native certificate identifies another oracle executable")
    verify_archive(certificate["raw_archive"])
    job_path = verify_file(certificate["job_file"])
    if json.loads(job_path.read_text()) != row["job"]:
        raise ValueError("native invocation job file differs from inventory")
    oracle_path = verify_file(certificate["oracle_log"])
    oracle = json.loads(oracle_path.read_text())
    if oracle != certificate["oracle"] or oracle["job"] != row["job"]:
        raise ValueError("retained oracle certificate differs")
    if oracle["answer"] != oracle["control"] or oracle["input_sha256"] != row["input_sha256"]:
        raise ValueError("native operation/control or input parity differs")
    if row["job"]["target"] == "p12_family_attribution":
        if verify_observations(oracle["observations"], row) != oracle["answer"]:
            raise ValueError("full native observation differs from original callback reduction")
    if oracle["measured"] or oracle["scope"] != "separate-process-correctness-only":
        raise ValueError("oracle cannot warm the measured process")
    input_path = verify_file(certificate["input"])
    if file_sha(input_path) != row["input_sha256"] or input_path.stat().st_size != row["actual_length"]:
        raise ValueError("measured native input differs from original materialization")
    log = verify_file(certificate["log"])
    marker = f"OFFICIAL_FAMILY_INPUT {row['actual_length']} {row['input_sha256']}"
    if log.read_text().splitlines().count(marker) != 1:
        raise ValueError("cold measurement must have exactly one setup invocation")
    expected_invocation = [
        str(ROOT / binary["path"]), "*::original_cold", "--nocapture", "--home", certificate["home"],
    ]
    if certificate["invocation"] != expected_invocation:
        raise ValueError("native invocation differs from the exact original cold callback")
    if certificate["oracle_invocation"] != [
            str(ROOT / control["path"]), "oracle", str(job_path)]:
        raise ValueError("oracle invocation differs from separate native control")
    if certificate["callback_environment"] != {
            "OFFICIAL_FAMILY_TARGET": row["job"]["target"],
            "OFFICIAL_FAMILY_JOB": str(job_path),
            "OFFICIAL_FAMILY_INPUT": str(input_path)}:
        raise ValueError("native callback environment differs from its exact job/input")
    profiles = certificate["profiles"]
    if len(profiles) != 1:
        raise ValueError("native membership requires exactly one raw positive Ir profile")
    for profile in profiles:
        actual = read_profile(ROOT / profile["profile"], binary)
        if actual != profile:
            raise ValueError("raw Ir/header/executable certificate changed")
    expected_members = {
        record["path"]: record["sha256"] for record in (
            certificate["job_file"], certificate["oracle_log"], certificate["input"], certificate["log"])
    }
    expected_members.update({profile["profile"]: profile["profile_sha256"] for profile in profiles})
    if certificate["raw_archive"]["members"] != expected_members:
        raise ValueError("durable raw archive is not bound to every certificate member")
    symbol = "regexity_official_family_measure_boundary"
    if row["job"]["target"] == "pike_count_attribution":
        symbol = ("regexity_bench_count_cps_measure_boundary" if row["job"]["pointer_boundary"]
                  else "regexity_bench_count_measure_boundary")
    if certificate["profile_symbol"] != symbol:
        raise ValueError("native named measurement boundary differs")
    if not any(symbol in (ROOT / profile["profile"]).read_text() for profile in profiles):
        raise ValueError("raw profile does not retain the exact original named boundary")
    guard.verify_profiles({str(i): dict(profile) for i, profile in enumerate(profiles)}, binary)
    if certificate["Ir"] != profiles[0]["Ir"]:
        raise ValueError("certificate Ir differs from retained raw summary")
    guard.assert_frozen()


def verify_observations(observations, row):
    operation = row["job"]["operation"]
    if (set(observations) != {"operation", "selected", "forced"}
            or observations["operation"] != operation
            or observations["selected"] != observations["forced"]):
        raise ValueError("full native selected/forced semantic observations differ")

    def span(value):
        return (isinstance(value, list) and len(value) == 2
                and all(type(offset) is int for offset in value)
                and 0 <= value[0] <= value[1] <= row["actual_length"])

    value = observations["selected"]
    if operation == "Find":
        valid = value is None or span(value)
    elif operation == "Captures":
        valid = value is None or (
            isinstance(value, list) and len(value) == 9 and span(value[0])
            and all(slot is None or span(slot) for slot in value))
    elif operation == "Count":
        valid = type(value) is int and value >= 0
    elif operation == "IsMatch":
        valid = type(value) is bool
    else:
        valid = False
    if not valid:
        raise ValueError("incomplete or invalid full native operation observation")
    if operation == "Find":
        return 0 if value is None else value[1] + 1
    if operation == "Captures":
        return 0 if value is None else len(value)
    return int(value)


def load_tool_verifier():
    spec = importlib.util.spec_from_file_location("official_family_tools", ROOT / "tools/features-warmed/run.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.verify_tool_pins


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", choices=TARGETS)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--resume", action="store_true")
    parser.add_argument("--inventory-only", action="store_true")
    parser.add_argument("--job-index", type=int, action="append",
                        help="explicit partial smoke selection; full denominator remains inventoried")
    add_stage_arguments(parser)
    args = parser.parse_args()
    reference = configure_stage(parser, args)
    if reference is None:
        return
    if not args.target or not args.output:
        parser.error("--target and --output are required")
    if reference != APPROVED:
        parser.error("official original family collector requires the approved production commit")
    verify_sources()
    require_committed_source(APPROVED)
    output = args.output.resolve()
    if not output.is_relative_to(ROOT / "target/official-family-suite"):
        parser.error("--output must be below target/official-family-suite")
    output.mkdir(parents=True, exist_ok=True)
    with locked(output / ".collector.lock"):
        run(args, reference, output)


def run(args, reference, output):
    target = args.target
    env = os.environ.copy()
    env.update(
        OFFICIAL_FAMILY_TARGET=target, CARGO_BUILD_JOBS="1", RUSTC_WRAPPER="",
        CARGO_TARGET_DIR=str(ROOT / "target/official-family-suite/build" / target),
    )
    # Build-script generation binds this variable too; FrozenSource covers all
    # source bytes while the explicit recipe covers the target-specific selector.
    os.environ["OFFICIAL_FAMILY_TARGET"] = target
    env["PATH"] = str(ROOT / "target/tools/installed/bin") + os.pathsep + env["PATH"]
    env.setdefault("VALGRIND_LIB", str(ROOT / "target/tools/installed/libexec/valgrind"))
    env.setdefault("GUNGRAUN_ENVS", "VALGRIND_LIB")
    extras = [
        *(ROOT / f"crates/regexity/benches/{name}.rs" for name in TARGETS),
        *(ROOT / path for path in RECIPES),
        ROOT / "tools/features-warmed/run.py",
        ROOT / "tools/focused-instructions/run.py",
        ROOT / "benches/performance_runs/native_region_artifact.py",
        ROOT / "benches/performance_runs/sswork_pinned_tools.json",
    ]
    guard = FrozenSource(args, reference, PACKAGE, env, extra=extras)
    load_tool_verifier()(guard.identity["tools"])
    recipe = {"target": target, "temperature": "cold-first-operation", "setup_search_calls": 0}
    checkpoint = output / "checkpoint.json"
    previous = json.loads(checkpoint.read_text()) if checkpoint.exists() else None
    if bool(previous) != args.resume:
        raise ValueError("existing checkpoint requires --resume; --resume requires a checkpoint")
    if previous:
        guard.resume(previous["identity"])
        if previous["recipe"] != recipe:
            raise ValueError("resume target or cold lifecycle differs")
        control, binary = previous["control"], previous["binary"]
        guard.verify_binary(control, recipe)
        guard.verify_binary(binary, recipe)
        generated = previous["generated_sources"]
        verify_generated(generated)
        verify_archive(previous["executable_source_archive"])
        executable_archive = previous["executable_source_archive"]
        expected_members = {
            path: expected for path, expected in {
                **guard.identity["source_sha256"], **generated,
                control["path"]: control["sha256"], binary["path"]: binary["sha256"],
            }.items()
        }
        for record in (control, binary):
            path = (ROOT / record["path"]).parent / f"{record['name']}-executable.json"
            expected_members[str(path.relative_to(ROOT))] = file_sha(path)
        if executable_archive["members"] != expected_members:
            raise ValueError("durable ELF/source archive differs from frozen executable identities")
        inventory_path = verify_file(previous["inventory_file"])
        inventory = json.loads(inventory_path.read_text())
        certificates = previous["certificates"]
    else:
        manifest = str(PACKAGE / "Cargo.toml")
        control_path, control = guard.build(
            ["cargo", "build", "--locked", "--release", "--manifest-path", manifest,
             "--bin", "family-control", "-j1"],
            env, output / "control", "family-control", recipe,
        )
        generated = generated_sources(output / "control", "family-control")
        guard.assert_frozen()
        with (output / "inventory.json").open("w") as stream:
            subprocess.run([str(control_path), "inventory"], cwd=ROOT, env=env, stdout=stream, check=True)
        guard.assert_frozen()
        inventory = json.loads((output / "inventory.json").read_text())
        _, binary = guard.build(
            ["cargo", "bench", "--locked", "--manifest-path", manifest,
             "--bench", "family", "--no-run", "-j1"],
            env, output / "measured", "family", recipe,
        )
        measured_generated = generated_sources(output / "measured", "family")
        if measured_generated != generated:
            raise ValueError("oracle and measured binaries use different generated source modules")
        executable_archive = archive(output / "executable-source.tar.gz", [
            ROOT / control["path"], (ROOT / control["path"]).parent / "family-control-executable.json",
            ROOT / binary["path"], (ROOT / binary["path"]).parent / "family-executable.json",
            *(ROOT / path for path in generated),
            *(ROOT / path for path in guard.identity["source_sha256"]),
        ])
        verify_archive(executable_archive)
        certificates = {}
    validate_inventory(target, inventory)
    runtime = inventory["runtime"]
    indices = list(range(len(runtime))) if args.job_index is None else sorted(args.job_index)
    if len(set(indices)) != len(indices) or any(not 0 <= index < len(runtime) for index in indices):
        raise ValueError("partial smoke selection contains invalid or duplicate memberships")
    if previous and previous["indices"] != indices:
        raise ValueError("resume native membership selection changed")
    for index, certificate in certificates.items():
        if int(index) not in indices:
            raise ValueError("resume contains an unselected native membership")
        verify_certificate(certificate, runtime[int(index)], guard, binary, control)
    metadata = {
        "schema": "regexity-official-family-native-v1",
        "identity": guard.identity, "recipe": recipe,
        "control": control, "binary": binary, "generated_sources": generated,
        "executable_source_archive": executable_archive,
        "inventory_file": retained(output / "inventory.json"),
        "indices": indices, "certificates": certificates,
        "runtime_memberships": len(runtime), "compiler_jobs": len(inventory["compiler"]),
        "compiler_measurement_status": "retained-separate-nonmatching-metrics-not-collected",
        "matching_reference_gaps": sum(
            row["job"]["reference_status"].startswith("gap-") for row in runtime),
        "campaign_complete": False, "global_coverage_complete": False,
        "measurement": "raw positive Gungraun cold native function-region Ir",
        "performance_claims": [],
    }
    save(checkpoint, metadata)
    if args.inventory_only:
        print(json.dumps({"inventory": metadata["inventory_file"], "measured_memberships": 0}))
        return
    for index in indices:
        if str(index) in certificates:
            continue
        guard.assert_frozen()
        verify_generated(generated)
        row = runtime[index]
        directory = output / f"job-{index:04}"
        if directory.exists():
            raise ValueError(f"unattested partial job exists; preserve it and use a fresh output: {directory}")
        directory.mkdir()
        job_path = directory / "job.json"
        save(job_path, row["job"])
        oracle_path = directory / "oracle.json"
        oracle_invocation = [str(ROOT / control["path"]), "oracle", str(job_path)]
        with oracle_path.open("w") as stream:
            subprocess.run(oracle_invocation, cwd=ROOT, env=env, stdout=stream, check=True, timeout=30)
        guard.verify_binary(control)
        guard.assert_frozen()
        oracle = json.loads(oracle_path.read_text())
        run_env = env.copy()
        input_path = directory / "input.bin"
        run_env.update(OFFICIAL_FAMILY_JOB=str(job_path), OFFICIAL_FAMILY_INPUT=str(input_path))
        home = directory / "gungraun"
        log = directory / "driver.log"
        invocation = guard.profile(ROOT / binary["path"], binary, run_env, home, log, "*::original_cold")
        profiles = [read_profile(path, binary) for path in sorted(home.rglob("*.out"))]
        certificate = {
            "job": row["job"], "input_sha256": row["input_sha256"],
            "executable_sha256": binary["sha256"], "oracle_executable_sha256": control["sha256"],
            "job_file": retained(job_path), "oracle_log": retained(oracle_path),
            "oracle": oracle, "oracle_invocation": oracle_invocation,
            "input": retained(input_path), "log": retained(log),
            "invocation": invocation, "home": str(home), "profiles": profiles,
            "callback_environment": {
                "OFFICIAL_FAMILY_TARGET": target, "OFFICIAL_FAMILY_JOB": str(job_path),
                "OFFICIAL_FAMILY_INPUT": str(input_path),
            },
            "Ir": profiles[0]["Ir"] if len(profiles) == 1 else None,
            "profile_symbol": (
                ("regexity_bench_count_cps_measure_boundary" if row["job"]["pointer_boundary"]
                 else "regexity_bench_count_measure_boundary")
                if target == "pike_count_attribution" else "regexity_official_family_measure_boundary"
            ),
        }
        certificate["raw_archive"] = archive(directory / "raw.tar.gz", [
            job_path, oracle_path, input_path, log, *(ROOT / profile["profile"] for profile in profiles),
        ])
        verify_certificate(certificate, row, guard, binary, control)
        certificates[str(index)] = certificate
        save(checkpoint, metadata)
    metadata["selection_complete"] = len(certificates) == len(indices)
    metadata["all_runtime_memberships_measured"] = len(certificates) == len(runtime)
    # Compiler jobs and missing exact independent references remain obligations.
    metadata["campaign_complete"] = False
    save(checkpoint, metadata)
    print(json.dumps({
        "checkpoint": str(checkpoint), "measured_memberships": len(certificates),
        "compiler_jobs": metadata["compiler_jobs"], "reference_gaps": metadata["matching_reference_gaps"],
        "global_coverage_complete": False,
    }))


if __name__ == "__main__":
    main()
