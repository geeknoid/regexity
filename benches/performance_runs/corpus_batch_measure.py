#!/usr/bin/env python3
"""Finite, resumable native Count batches for exact corpus-loss source shards.

Ownership is SHA256(pattern UTF-8) modulo shard-count, never fixture-row modulo.
One batch binary serves every exact source input of its 8/16/32 patterns. The
native Count function pointer is selected in setup outside the named region.
Failed multi-pattern builds are bisected to retain isolated terminal outcomes.
"""

import argparse
from collections import Counter, defaultdict
import fcntl
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import shutil
import tarfile

from corpus_source_measure import HERE, PIN, ROOT, SHARD_OWNERS, invoke, load, materialize, save, sha
from native_region_artifact import focused
from native_source import instruction_count
import expression_comparability


PACKAGE = ROOT / "tools/corpus-instructions"
ATTESTED_RESUME_DRIVER = "78cdc315b4a9a8ecd582e91dca97fde25cfd21ad69ae22b7c8d10ae08f20db1f"


def command(args):
    return subprocess.check_output(args, cwd=ROOT, text=True).strip()


def fingerprints():
    paths = [ROOT / "Cargo.toml", ROOT / "Cargo.lock", ROOT / "build.rs", ROOT / ".cargo/config.toml",
             ROOT / "expressions.json", ROOT / "tools/expression-bench/loss_cases.tsv"]
    paths.extend(path for path in (ROOT / "rust-toolchain", ROOT / "rust-toolchain.toml")
                 if path.exists())
    paths.extend(path for path in PACKAGE.rglob("*")
                 if "target" not in path.relative_to(PACKAGE).parts
                 and path.is_file() and path.suffix in (".rs", ".toml", ".lock"))
    for crate in ("regexity", "regexity_macros", "regexity_macros_impl"):
        paths.extend(path for path in (ROOT / "crates" / crate / "src").rglob("*")
                     if path.is_file())
        paths.append(ROOT / "crates" / crate / "Cargo.toml")
        build = ROOT / "crates" / crate / "build.rs"
        if build.exists():
            paths.append(build)
    return {str(path.relative_to(ROOT)): sha(path.read_bytes()) for path in sorted(paths)}


def production_fingerprint(source_hashes):
    production = {path: digest for path, digest in source_hashes.items()
                  if path.startswith("crates/")}
    return sha(json.dumps(production, sort_keys=True, separators=(",", ":")).encode())


def profiles(home, binary=None):
    found = {}
    for path in home.rglob("*.out"):
        engine = next((engine for engine in ("regexity", "reference")
                       if engine in path.parts), None)
        if engine is None:
            continue
        data = path.read_bytes()
        lines = data.decode().splitlines()
        commands = [line for line in lines if line.startswith("cmd:")]
        if len(commands) != 1:
            raise ValueError("missing named-region child command or duplicate corpus command")
        command_line = commands[0]
        if binary is None:
            raise ValueError("profile validation requires the exact paired executable")
        expression_comparability.validate_child_command(command_line, binary, engine)
        instructions = instruction_count(data, path)
        if engine in found:
            raise ValueError(f"duplicate {engine} profile")
        header = []
        for line in data.splitlines(keepends=True):
            if line.startswith((b"ob=", b"fl=", b"fn=")):
                break
            header.append(line)
        found[engine] = {
            "Ir": instructions,
            "sha256": sha(data),
            "header_sha256": sha(b"".join(header)),
            "command": command_line,
            "profile": str(path.relative_to(ROOT)),
        }
    if set(found) != {"regexity", "reference"}:
        raise ValueError(f"missing named-region profiles: {set(found)}")
    return found


def compile_batch(build, directory, timeout, env, target):
    target.mkdir(parents=True, exist_ok=True)
    # Cargo's lock ends before its artifact messages are consumed. Keep the
    # generated metadata and executable together while sharing a warm cache.
    with (target / ".corpus-collector.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        try:
            code = invoke(build, directory, timeout, env)
        except subprocess.TimeoutExpired:
            code = None
        log = (directory / "driver.log").read_text()
        if code != 0:
            return code, log, None, None
        messages = [json.loads(line) for line in log.splitlines() if line.startswith("{")]
        binaries = [record["executable"] for record in messages
                    if record.get("reason") == "compiler-artifact"
                    and record["target"]["name"] == "corpus" and record.get("executable")]
        directories = [Path(record["out_dir"]) for record in messages
                       if record.get("reason") == "build-script-executed"
                       and "regexity-corpus-instructions" in record["package_id"]]
        if len(binaries) != 1 or len(directories) != 1:
            raise ValueError("batch build lacks unique native executable/compiler metadata")
        binary = directory / "corpus"
        shutil.copy2(directories[0] / "generated.rs", directory / "generated.rs")
        shutil.copy2(binaries[0], binary)
        binary.chmod(0o555)
        outcomes = {record["index"]: record
                    for record in load(directories[0] / "cases.json")}
        return code, log, binary.resolve(), outcomes


def attest_binary(binary, expected):
    mode = binary.stat().st_mode & 0o777
    digest = sha(binary.read_bytes())
    if (binary.is_symlink() or mode != 0o555 or digest != expected
            or binary.parent.stat().st_mode & 0o077):
        raise ValueError(f"private native executable identity changed: {binary}")
    return {"sha256": digest, "mode": oct(mode)}


def verify_retained_measurement(cell, stage, report=None):
    invocation = cell.get("runtime_invocation")
    if not invocation:
        raise ValueError("legacy measurement lacks retained runtime invocation binding; recollect")
    certificate = ROOT / invocation["path"]
    if not certificate.resolve().is_relative_to(ROOT):
        raise ValueError("runtime invocation certificate escapes checkout")
    if sha(certificate.read_bytes()) != invocation["sha256"]:
        raise ValueError("runtime invocation certificate digest differs")
    proof = load(certificate)
    if report is not None:
        expected = expression_comparability.invocation_contract(cell, report)
        if {key: proof.get(key) for key in expected} != expected:
            raise ValueError("retained runtime command/environment/source identity differs")
    home = ROOT / cell["measured_profile_directory"]
    if (certificate != home.parent / "invocation.json"
            or home.parent.name != sha(cell["id"].encode())
            or proof["contract"] != {key: cell[key] for key in expression_comparability.CONTRACT_KEYS}
            or proof["stage"] != stage
            or proof["environment"]["CORPUS_CASE"] != str(cell["expression_index"])
            or proof["environment"]["CORPUS_HAYSTACK"] != str(home.parent / "haystack.txt")
            or proof["build_id"] != cell["build_id"]
            or proof["elf_sha256"] != cell["executable_sha256"]):
        raise ValueError("retained runtime invocation differs from exact cell contract")
    relative = cell.get("measured_executable")
    if not relative:
        raise ValueError("resume lacks a retained executable path; explicit attested migration required")
    binary = ROOT / relative
    if not binary.resolve().is_relative_to(ROOT):
        raise ValueError("resume executable escapes checkout")
    attestation = attest_binary(binary, cell["executable_sha256"])
    if not proof["command"] or proof["command"][0] != str(binary):
        raise ValueError("retained runtime command differs from paired executable")
    if (cell.get("executable_attestation", {}).get("before") != attestation
            or cell["executable_attestation"].get("after") != attestation):
        raise ValueError("resume executable attestation differs")
    prefix = "" if stage == "baseline" else "family_candidate_" if stage == "candidate" else "final_"
    home = ROOT / cell["measured_profile_directory"]
    if not home.resolve().is_relative_to(ROOT):
        raise ValueError("resume profiles escape checkout")
    retained = profiles(home, binary)
    recorded = cell[prefix + "raw_profiles"]
    parity = expression_comparability.count_oracle_evidence((home.parent / "driver.log").read_text())
    if cell.get(prefix + "parity_evidence") != parity:
        raise ValueError("resume Count/span evidence differs from both retained child oracles")
    if (proof["profiles"] != {
            engine: {key: value[key] for key in ("profile", "sha256", "header_sha256", "Ir", "command")}
            for engine, value in recorded.items()}
            or proof["oracle_log_sha256"] != sha((home.parent / "driver.log").read_bytes())):
        raise ValueError("retained invocation profile/oracle digest differs")
    outcome = cell.get("compile_outcome", {})
    if outcome.get("status") != "compiled":
        raise ValueError("resume measured cell lacks a successful original compiler outcome")
    if outcome.get("index", cell["expression_index"]) != cell["expression_index"]:
        raise ValueError("resume compiler outcome expression index differs")
    ours = "baseline_regexity_ir" if stage == "baseline" else prefix + "regexity_ir"
    reference = "current_regex_ir" if stage == "baseline" else prefix + "reference_ir"
    if (cell.get(ours) != retained["regexity"]["Ir"]
            or cell.get(reference) != retained["reference"]["Ir"]):
        raise ValueError("resume scalar instruction counters differ from retained native profiles")
    for engine in ("regexity", "reference"):
        if recorded[engine].get("executable_attestation") != cell["executable_attestation"]:
            raise ValueError(f"resume {engine} lacks the paired executable proof")
        if any(retained[engine][key] != recorded[engine][key]
               for key in ("Ir", "sha256", "header_sha256")):
            raise ValueError(f"resume {engine} named-region profile differs")


def adopt_attested_measurement(cell, stage, work, manifest):
    work = work.resolve()
    if not work.is_relative_to(ROOT):
        raise ValueError("attested resume work escapes checkout")
    matches, rejected = [], []
    for home in work.glob(f"batch-*/{sha(cell['id'].encode())}/gungraun"):
        candidate = dict(cell, measured_executable=str((home.parent.parent / "corpus").relative_to(ROOT)),
                         measured_profile_directory=str(home.relative_to(ROOT)))
        try:
            verify_retained_measurement(candidate, stage)
        except (OSError, ValueError) as error:
            rejected.append(f"{home.relative_to(ROOT)}: {error}")
            continue
        haystack = home.parent / "haystack.txt"
        if not haystack.resolve().is_relative_to(ROOT):
            raise ValueError("attested resume input escapes checkout")
        data = haystack.read_bytes()
        expected = materialize(manifest["inputs"][cell["input_recipe_ref"]])
        if (sha(data) != cell["input_sha256"] or len(data) != cell["input_bytes"]
                or data != expected):
            raise ValueError("attested resume input differs from the exact source recipe")
        if cell["expression_index"] not in cell.get("build_indexes", []):
            raise ValueError("attested resume compiled pattern group differs")
        matches.append(candidate)
    if len(matches) != 1:
        raise ValueError("attested resume requires one retained matching ELF/profile/input certificate: "
                         + "; ".join(rejected))
    matches[0]["attested_resume_rejected_candidates"] = rejected
    return matches[0]


def collect(args):
    for name in ("manifest", "output", "work", "target_dir"):
        path = getattr(args, name).resolve()
        if not path.is_relative_to(ROOT):
            raise ValueError(f"{name} escapes checkout")
        setattr(args, name, path)
    manifest = load(args.manifest)
    if args.stage != "baseline" and manifest.get("stage", "baseline") != "baseline":
        raise ValueError("candidate/final collection requires original baseline source contracts")
    selected = [
        dict(cell) for cell in manifest["cells"]
        if cell["family"] == "corpus_losses"
        and (not args.expression_index or cell["expression_index"] in args.expression_index)
        and (getattr(args, "expression_start", None) is None
             or cell["expression_index"] >= args.expression_start)
        and (getattr(args, "expression_end", None) is None
             or cell["expression_index"] < args.expression_end)
        and int(sha(cell["pattern"].encode()), 16) % args.shard_count == args.shard_index
        and (int(sha(cell["pattern"].encode()), 16) // args.shard_count)
        % args.partition_count == args.partition_index
    ]
    if not selected:
        raise ValueError("no native source contracts match the requested shard and filters")
    expressions = load(ROOT / "expressions.json")
    for cell in selected:
        if expressions[cell["expression_index"]]["expression"] != cell["pattern"]:
            raise ValueError(f"native expression index differs from source contract: {cell['id']}")
    if args.shard_count == len(SHARD_OWNERS):
        for cell in selected:
            cell["measurement_owner"] = SHARD_OWNERS[args.shard_index]
    args.work.mkdir(parents=True, exist_ok=True)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    source_hashes = fingerprints()
    source_fingerprint = production_fingerprint(source_hashes)
    production_ref = command([
        "git", "rev-parse", "--verify", "--end-of-options", args.production_ref + "^{commit}",
    ])
    if args.stage == "baseline" and production_ref != PIN:
        raise ValueError("baseline production must remain fixed at the required baseline")
    approved_combined_ref = None
    if args.stage == "final":
        approved_combined_ref = command([
            "git", "rev-parse", "--verify", "--end-of-options",
            args.approved_combined_source_ref + "^{commit}",
        ])
        if approved_combined_ref != production_ref:
            raise ValueError("final source differs from the explicitly approved combined source")
    production_paths = ["Cargo.toml", "Cargo.lock", "build.rs", ".cargo/config.toml",
                        "rust-toolchain", "rust-toolchain.toml"]
    for crate in ("regexity", "regexity_macros", "regexity_macros_impl"):
        production_paths.extend(f"crates/{crate}/{part}" for part in ("src", "Cargo.toml", "build.rs"))
    subprocess.run(
        ["git", "diff", "--exit-code", production_ref, "--", *production_paths],
        cwd=ROOT, check=True, stdout=subprocess.DEVNULL,
    )
    for path, digest in source_hashes.items():
        if (path.startswith("crates/") or path in production_paths) and sha(subprocess.check_output(
                ["git", "show", production_ref + ":" + path], cwd=ROOT)) != digest:
            raise ValueError(f"production source differs from the committed source pin: {path}")
    drivers = (Path(__file__), HERE / "corpus_source_measure.py", HERE / "family_replay.py",
               HERE / "native_region_artifact.py", Path(focused.__file__),
               Path(focused.__file__).parents[1] / "native_source.py", HERE / "pike_native.py")
    drivers += (Path(expression_comparability.__file__), expression_comparability.SYNTAX)
    census_path = getattr(args, "compile_census", None) or expression_comparability.ACTUAL
    if getattr(args, "compile_census", None):
        census_path = census_path.resolve()
        if not census_path.is_relative_to(ROOT) or not census_path.is_file():
            raise ValueError("explicit compile census must be an existing file inside checkout")
    if census_path.exists():
        drivers += (census_path,)
    if len({path.name for path in drivers}) != len(drivers):
        raise ValueError("collector driver and census basenames must be distinct")
    driver_sha256 = {path.name: sha(path.read_bytes()) for path in drivers}
    tool_sha256 = focused.tool_fingerprint()
    if args.stage != "baseline":
        if args.expected_source_fingerprint != source_fingerprint:
            raise ValueError("expected production fingerprint differs before collection")
        for cell in selected:
            for key in ("status", "compile_outcome", "executable_sha256", "raw_profiles",
                        "measurement_commit", "parity", "parity_evidence", "reason", "watchdog",
                        "diagnostic_tail", "executable_attestation", "measured_executable",
                        "measured_profile_directory", "durable_raw_archive", "build_indexes",
                        "measurement_collection_options", "build_id", "runtime_invocation"):
                if key in cell:
                    cell.setdefault(f"baseline_{key}", cell[key])
                    cell.pop(key)
            for key in ("reason", "watchdog", "diagnostic_tail"):
                cell.pop(key, None)
            cell["status"] = "unmeasured"
            cell["parity"] = "not_run"
            cell["final_regexity_ir"] = None

    def assert_frozen():
        current = fingerprints()
        if current != source_hashes:
            raise RuntimeError("benchmark or production sources changed during collection")
        if {path.name: sha(path.read_bytes()) for path in drivers} != driver_sha256:
            raise RuntimeError("native collector sources changed during collection")
        if focused.tool_fingerprint() != tool_sha256:
            raise RuntimeError("native measurement tools changed during collection")
        if args.stage != "baseline" and (
            production_fingerprint(current) != args.expected_source_fingerprint
        ):
            raise RuntimeError("expected production fingerprint differs during collection")

    tools = {
        "valgrind": command(["valgrind", "--version"]),
        "gungraun_runner": command(["gungraun-runner", "--version"]),
        "rustc": command(["rustc", "-vV"]), "cargo": command(["cargo", "-V"]),
    }
    if tools["valgrind"] != "valgrind-3.26.0" or "0.19.4" not in tools["gungraun_runner"]:
        raise ValueError("require pinned Valgrind 3.26.0 and Gungraun 0.19.4")
    env = os.environ.copy()
    env.update(CARGO_BUILD_JOBS="1", RUSTC_WRAPPER="", REGEXITY_MUTANTS="1",
               CARGO_TARGET_DIR=str(args.target_dir.resolve()))
    for key in ("CORPUS_INDEXES", "CORPUS_CASE", "CORPUS_HAYSTACK", "GUNGRAUN_HOME"):
        env.pop(key, None)
    report = {
        "schema": "regexity-cell-results-v1", "stage": args.stage, "baseline_ref": PIN,
        "source_sha256": source_hashes, "tools": tools, "tool_sha256": tool_sha256,
        "production_fingerprint": source_fingerprint,
        "expected_source_fingerprint": args.expected_source_fingerprint,
        "production_ref": production_ref,
        "approved_combined_source_ref": approved_combined_ref,
        "expression_index_filter": sorted(set(args.expression_index)),
        "expression_range": [getattr(args, "expression_start", None),
                             getattr(args, "expression_end", None)],
        "driver_sha256": driver_sha256,
        "comparison_census_source": (
            expression_comparability.identity(census_path) if census_path.exists() else None),
        "matcher_commit": production_ref,
        "controller_commit": command(["git", "rev-parse", "HEAD"]),
        "manifest_sha256": sha(args.manifest.read_bytes()),
        "shard_index": args.shard_index, "shard_count": args.shard_count,
        "partition_index": args.partition_index, "partition_count": args.partition_count,
        "ownership": "sha256(pattern.encode('utf-8')) % shard_count",
        "measurement": "actual warmed Gungraun library named-region Ir; no subtraction",
        "environment": focused.frozen_environment(env),
        "environment_schema": "regexity-frozen-environment-v2",
        "checkout_root": str(ROOT),
        "builds": {},
        "collection_options": {
            "batch_size": args.batch_size,
            "timeout_seconds": args.timeout_seconds,
            "build_timeout_seconds": args.build_timeout_seconds,
            "target_dir": str(args.target_dir.resolve()),
        },
        "cells": selected,
        "inputs": {cell["input_recipe_ref"]: manifest["inputs"][cell["input_recipe_ref"]]
                   for cell in selected},
        "whole_corpus_final_candidate_ir": None,
    }
    resume = args.output if args.output.exists() else args.resume_from
    adopting = getattr(args, "adopt_attested_resume", False)
    if adopting and not resume:
        raise ValueError("attested migration requires an existing source report")
    if resume:
        previous = load(resume)
        report["builds"] = previous.get("builds", {})
        if adopting:
            previous_drivers = dict(previous["driver_sha256"])
            current_drivers = dict(report["driver_sha256"])
            if previous_drivers.pop(Path(__file__).name) != ATTESTED_RESUME_DRIVER:
                raise ValueError("attested resume driver is not the approved 5685a1d collector")
            current_drivers.pop(Path(__file__).name)
            if previous_drivers != current_drivers:
                raise ValueError("attested resume other controller identity differs")
            report["attested_legacy_resume"] = {
                "source_report_sha256": sha(resume.read_bytes()),
                "driver_sha256": previous["driver_sha256"],
                "collection_options": previous.get("collection_options"),
                "policy": "Original options remain unknown; new options apply only to new measurements.",
            }
        for key in ("manifest_sha256", "shard_index", "shard_count", "source_sha256", "tools"):
            if previous[key] != report[key]:
                raise ValueError(f"resume identity differs: {key}")
        if previous.get("stage", "baseline") != args.stage:
            raise ValueError("resume stage differs")
        for key in ("expected_source_fingerprint", "driver_sha256", "tool_sha256", "production_ref",
                    "approved_combined_source_ref", "environment", "collection_options"):
            if adopting and (key == "driver_sha256" or (
                    key == "collection_options" and key not in previous)):
                continue
            if previous.get(key) != report[key]:
                raise ValueError(f"resume identity differs: {key}")
        if args.output.exists():
            if previous.get("expression_index_filter", []) != report["expression_index_filter"]:
                raise ValueError("resume expression filter differs")
            if previous.get("expression_range", [None, None]) != report["expression_range"]:
                raise ValueError("resume expression range differs")
            for key in ("partition_index", "partition_count"):
                if previous.get(key, 0 if key.endswith("index") else 1) != report[key]:
                    raise ValueError(f"resume partition differs: {key}")
        prior = {cell["id"]: cell for cell in previous["cells"]}
        for cell in selected:
            for key in ("pattern", "input_sha256", "input_bytes", "input_recipe_ref",
                        "expression_index", "operation", "iterations", "force_backend",
                        "force_operation"):
                if prior[cell["id"]].get(key) != cell.get(key):
                    raise ValueError(f"resume native contract differs: {cell['id']}: {key}")
            if prior[cell["id"]]["status"] == "measured":
                if adopting:
                    prior[cell["id"]] = adopt_attested_measurement(
                        prior[cell["id"]], args.stage, args.attested_work_root, manifest)
                    prior[cell["id"]]["measurement_origin"] = {
                        "report_sha256": report["attested_legacy_resume"]["source_report_sha256"],
                        "driver_sha256": previous["driver_sha256"],
                        "collection_options": previous.get("collection_options"),
                    }
                    prior[cell["id"]]["measurement_collection_options"] = previous.get(
                        "collection_options")
                else:
                    verify_retained_measurement(prior[cell["id"]], args.stage, report)
            cell.update(prior[cell["id"]])
            if cell["status"] == "measured" and args.stage == "baseline":
                cell.setdefault("measurement_commit", previous["matcher_commit"])
        report["resumed_from"] = {
            "path": str(resume), "sha256": sha(resume.read_bytes()),
            "matcher_commit": previous["matcher_commit"],
        }
    comparisons = (expression_comparability.inventory(census_path)
                   if getattr(args, "compile_census", None) else expression_comparability.inventory())
    expression_comparability.annotate_cells(selected, comparisons, report)
    report["comparison_authorization"] = expression_comparability.AUTHORIZATION
    report["comparison_eligibility_counts"] = dict(Counter(
        cell["comparison_eligibility"] for cell in selected))
    report["regexity_correctness_required_cells"] = len(selected)
    groups = defaultdict(list)
    for cell in selected:
        if cell["status"] == "unmeasured":
            groups[cell["expression_index"]].append(cell)
    run_number = 0
    durable = getattr(args, "durable_profiles", None)
    if durable:
        durable = durable.resolve()
        if not durable.is_relative_to(ROOT) or durable.is_relative_to(ROOT / "target"):
            raise ValueError("durable profiles must be in a tracked-capable checkout directory")
        durable.mkdir(parents=True, exist_ok=True)
    if getattr(args, "commit_checkpoints", False) and durable is None:
        raise ValueError("automatic commits require durable raw profile archives")

    def retain_profiles(cell):
        prefix = "" if args.stage == "baseline" else "family_candidate_" if args.stage == "candidate" else "final_"
        raw = cell[prefix + "raw_profiles"]
        archive = durable / (args.stage + "-" + sha(cell["id"].encode()) + ".tar.gz")
        measurement = ROOT / cell["measured_profile_directory"]
        paths = [ROOT / profile["profile"] for profile in raw.values()]
        paths.extend((measurement.parent / "haystack.txt", measurement.parent / "driver.log",
                      measurement.parent / "invocation.json"))
        build_record = report["builds"][cell["build_id"]]
        paths.append(ROOT / build_record["generated_source"])
        binding = {
            "path": str(archive.relative_to(ROOT)),
            "stage": args.stage,
            "members": [str(path.relative_to(ROOT)) for path in paths],
            "elf_sha256": cell["executable_sha256"],
            "profile_sha256": {engine: profile["sha256"] for engine, profile in raw.items()},
            "build_id": cell["build_id"],
            "runtime_invocation_sha256": cell["runtime_invocation"]["sha256"],
        }
        if cell.get("durable_raw_archive"):
            record = cell["durable_raw_archive"]
            if (any(record.get(key) != value for key, value in binding.items())
                    or sha(archive.read_bytes()) != record["sha256"]):
                raise ValueError("retained durable raw archive stage/profile/ELF identity changed")
            verify_retained_measurement(cell, args.stage, report)
            return
        verify_retained_measurement(cell, args.stage, report)
        temporary = archive.with_suffix(".tmp")
        with tarfile.open(temporary, "w:gz") as bundle:
            for path in paths:
                if not path.resolve().is_relative_to(ROOT):
                    raise ValueError("raw archive member escapes checkout")
                bundle.add(path, arcname=str(path.relative_to(ROOT)), recursive=False)
        temporary.replace(archive)
        cell["durable_raw_archive"] = {
            **binding, "sha256": sha(archive.read_bytes()),
        }

    def checkpoint():
        if durable:
            for cell in selected:
                if cell["status"] == "measured":
                    retain_profiles(cell)
        if args.stage != "baseline":
            prefix = "family_candidate" if args.stage == "candidate" else "final"
            for cell in selected:
                cell[f"{prefix}_status"] = cell["status"]
                cell[f"{prefix}_parity"] = cell["parity"]
        expression_comparability.annotate_cells(selected, comparisons, report)
        report["comparison_eligibility_counts"] = dict(Counter(
            cell["comparison_eligibility"] for cell in selected))
        report["regexity_correctness_status_counts"] = dict(Counter(
            cell["regexity_correctness_status"] for cell in selected))
        report["summary"] = dict(Counter(cell["status"] for cell in selected))
        save(args.output, report)
        print(json.dumps(report["summary"], sort_keys=True), flush=True)
        if getattr(args, "commit_checkpoints", False):
            from coverage_ledger import commit
            commit("Checkpoint bounded corpus batch with paired raw Ir profiles")

    def build_batch(indexes):
        nonlocal run_number
        assert_frozen()
        directory = args.work / f"batch-{run_number:06d}"
        while directory.exists():
            run_number += 1
            directory = args.work / f"batch-{run_number:06d}"
        directory.mkdir(mode=0o700)
        run_number += 1
        env["CORPUS_INDEXES"] = ",".join(map(str, indexes))
        build = [
            "cargo", "bench", "--locked", "--manifest-path", str(PACKAGE / "Cargo.toml"),
            "--bench", "corpus", "--no-run", "--message-format=json",
        ]
        # Preserve JSON artifact messages together with stderr in the build log.
        cache = None
        build_environment = {key: value for key, value in focused.frozen_environment(env).items()
                             if key not in ("CORPUS_CASE", "CORPUS_HAYSTACK", "GUNGRAUN_HOME")}
        cache_identity = {
            "sources": source_hashes, "drivers": driver_sha256, "tools": tool_sha256,
            "indexes": indexes, "build": build, "environment": build_environment,
        }
        if getattr(args, "reuse_compiled_batches", False):
            cache = args.target_dir.resolve() / ".corpus-artifacts" / focused.identity_digest(cache_identity)
        if cache and (cache / "artifact.json").exists():
            record = load(cache / "artifact.json")
            if record["identity"] != cache_identity:
                raise ValueError("immutable batch source/tool/environment/recipe identity differs")
            binary = cache / "corpus"
            attest_binary(binary, record["sha256"])
            shutil.copy2(cache / "generated.rs", directory / "generated.rs")
            if sha((directory / "generated.rs").read_bytes()) != record["generated_source_sha256"]:
                raise ValueError("cached generated batch source differs")
            outcomes = {int(index): outcome for index, outcome in record["outcomes"].items()}
            code, log = 0, "Reused attested immutable batch ELF"
        else:
            code, log, binary, outcomes = compile_batch(
                build, directory, args.build_timeout_seconds, env, args.target_dir.resolve()
            )
            if code == 0 and cache:
                cache.mkdir(mode=0o700, parents=True)
                cached_binary = cache / "corpus"
                shutil.copy2(binary, cached_binary)
                shutil.copy2(directory / "generated.rs", cache / "generated.rs")
                cached_binary.chmod(0o555)
                save(cache / "artifact.json", {
                    "identity": cache_identity, "sha256": sha(cached_binary.read_bytes()),
                    "outcomes": outcomes,
                    "generated_source_sha256": sha((cache / "generated.rs").read_bytes()),
                })
                (cache / "artifact.json").chmod(0o444)
                binary = cached_binary
        assert_frozen()
        if code != 0:
            if len(indexes) > 1:
                middle = len(indexes) // 2
                build_batch(indexes[:middle])
                build_batch(indexes[middle:])
            else:
                for cell in groups[indexes[0]]:
                    cell.update(
                        status="resource_timeout" if code is None else "compile_failure",
                        reason=(
                            f"isolated pattern build watchdog ({args.build_timeout_seconds}s); "
                            "not timing evidence"
                        ) if code is None
                        else f"isolated pattern compiler exit {code}",
                        diagnostic_tail=log[-3000:], build_indexes=indexes,
                    )
                    if code is None:
                        cell["watchdog"] = {
                            "phase": "isolated_native_build",
                            "seconds": args.build_timeout_seconds,
                        }
                checkpoint()
            return
        binary_hash = sha(binary.read_bytes())
        generated_hash = sha((directory / "generated.rs").read_bytes())
        build_record = {
            "identity": cache_identity, "elf_sha256": binary_hash,
            "generated_source": str((directory / "generated.rs").relative_to(ROOT)),
            "generated_source_sha256": generated_hash,
        }
        build_id = focused.identity_digest({
            "identity": cache_identity, "elf_sha256": binary_hash,
            "generated_source_sha256": generated_hash,
        })
        report["builds"][build_id] = build_record
        for index in indexes:
            outcome = outcomes[index]
            for cell in groups[index]:
                cell["compile_outcome"] = outcome
                cell["build_id"] = build_id
                cell["build_indexes"] = indexes
                cell["executable_sha256"] = binary_hash
                cell["measured_executable"] = str(binary.relative_to(ROOT))
                cell["measurement_collection_options"] = report["collection_options"]
                if args.stage != "baseline":
                    prefix = "family_candidate" if args.stage == "candidate" else "final"
                    cell[f"{prefix}_compile_outcome"] = outcome
                    cell[f"{prefix}_executable_sha256"] = binary_hash
                    cell[f"{prefix}_build_indexes"] = indexes
                if outcome["status"] != "compiled":
                    cell.update(status="compile_failure", reason=outcome["error"])
                    if durable:
                        checkpoint()
                    continue
                measurement = directory / sha(cell["id"].encode())
                measurement.mkdir()
                data = materialize(manifest["inputs"][cell["input_recipe_ref"]])
                if len(data) != cell["input_bytes"] or sha(data) != cell["input_sha256"]:
                    raise ValueError(f"exact input mismatch: {cell['id']}")
                haystack = measurement / "haystack.txt"
                haystack.write_bytes(data)
                env.update(CORPUS_CASE=str(index), CORPUS_HAYSTACK=str(haystack.resolve()))
                invocation = [str(binary), "--save-summary=json", "--nocapture",
                              "--home", str((measurement / "gungraun").resolve())]
                cell["measured_profile_directory"] = str(
                    (measurement / "gungraun").relative_to(ROOT))
                runtime = expression_comparability.invocation_contract(cell, report)
                runtime.update(command=list(invocation), cwd=str(ROOT),
                               environment=focused.frozen_environment(env))
                if runtime != expression_comparability.invocation_contract(cell, report):
                    raise ValueError("actual runtime command/environment differs from exact cell contract")
                invocation_path = measurement / "invocation.json"
                save(invocation_path, runtime)
                try:
                    assert_frozen()
                    before = attest_binary(binary, binary_hash)
                    cell["executable_attestation"] = {
                        "scope": "paired invocation covering both engine named regions",
                        "before": before, "after": None,
                    }
                    code = invoke(invocation, measurement, args.timeout_seconds, env)
                    cell["executable_attestation"]["after"] = attest_binary(binary, binary_hash)
                    assert_frozen()
                    if haystack.read_bytes() != data:
                        raise ValueError("native input changed during paired collection")
                    log = (measurement / "driver.log").read_text()
                    if code:
                        cell.update(
                            status="semantic_failure" if "assertion" in log else "tool_failure",
                            reason=f"native runner exit {code}", diagnostic_tail=log[-3000:],
                        )
                        if durable:
                            checkpoint()
                        continue
                    raw = profiles(measurement / "gungraun", binary)
                    for profile in raw.values():
                        profile["executable_attestation"] = cell["executable_attestation"]
                    runtime["profiles"] = {
                        engine: {key: profile[key] for key in (
                            "profile", "sha256", "header_sha256", "Ir", "command")}
                        for engine, profile in raw.items()}
                    runtime["oracle_log_sha256"] = sha((measurement / "driver.log").read_bytes())
                    if load(invocation_path) != expression_comparability.invocation_contract(cell, report):
                        raise ValueError("runtime invocation record changed during collection")
                    save(invocation_path, runtime)
                    cell["runtime_invocation"] = {
                        "path": str(invocation_path.relative_to(ROOT)),
                        "sha256": sha(invocation_path.read_bytes()),
                    }
                    parity = expression_comparability.count_oracle_evidence(log)
                    ours, reference = raw["regexity"]["Ir"], raw["reference"]["Ir"]
                    cell.update(
                        status="measured", parity="matched", parity_evidence=parity,
                    )
                    comparison = "loss" if ours > reference else "win" if ours < reference else "tie"
                    if args.stage == "baseline":
                        cell.update(
                            measurement_commit=report["matcher_commit"],
                            baseline_regexity_ir=ours, current_regex_ir=reference,
                            raw_profiles=raw, baseline_reference_comparison=comparison,
                        )
                    else:
                        prefix = "family_candidate" if args.stage == "candidate" else "final"
                        cell.update({
                            f"{prefix}_regexity_ir": ours,
                            f"{prefix}_reference_ir": reference,
                            f"{prefix}_raw_profiles": raw,
                            f"{prefix}_measurement_commit": report["matcher_commit"],
                            f"{prefix}_reference_comparison": comparison,
                            f"{prefix}_status": "measured",
                            f"{prefix}_parity": "matched",
                            f"{prefix}_parity_evidence": parity,
                        })
                except subprocess.TimeoutExpired:
                    cell.update(
                        status="resource_timeout",
                        reason=(
                            f"native runner watchdog including setup ({args.timeout_seconds}s); "
                            "not timing evidence"
                        ),
                        watchdog={"phase": "native_runner_including_setup",
                                  "seconds": args.timeout_seconds},
                    )
                except (OSError, ValueError) as error:
                    cell.update(status="collection_failure", reason=str(error))
                if durable:
                    checkpoint()
            checkpoint()
        assert_frozen()

    checkpoint()
    indexes = list(groups)
    for start in range(0, len(indexes), args.batch_size):
        build_batch(indexes[start:start + args.batch_size])
    assert_frozen()
    report["source_unchanged"] = True
    checkpoint()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--manifest", type=Path,
                        default=HERE / "corpus_source_manifest.json.gz")
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--target-dir", type=Path, required=True)
    parser.add_argument("--shard-index", type=int, required=True)
    parser.add_argument("--shard-count", type=int, default=8)
    parser.add_argument("--partition-index", type=int, default=0)
    parser.add_argument("--partition-count", type=int, default=1)
    parser.add_argument("--resume-from", type=Path,
                        help="reuse exact source/tool-matched cells from a larger frozen report")
    parser.add_argument("--compile-census", type=Path,
                        help="separately committed source-bound census; never rewrites historical evidence")
    parser.add_argument("--adopt-attested-resume", action="store_true",
                        help="explicitly migrate retained 5685a1d measurements after full artifact validation")
    parser.add_argument("--attested-work-root", type=Path,
                        help="retained original 5685a1d work directory; required for explicit migration")
    parser.add_argument("--stage", choices=("baseline", "candidate", "final"), default="baseline",
                        help="final is reserved for the authorized frozen combined source")
    parser.add_argument("--expected-source-fingerprint",
                        help="required outside baseline: SHA256 of sorted compact JSON production "
                            "source_sha256 map (crates/ entries only)")
    parser.add_argument("--production-ref",
                        help="committed production source pin; baseline remains fixed at PIN")
    parser.add_argument("--approved-combined-source-ref",
                        help="required for final: explicit operator-approved combined source pin")
    parser.add_argument("--expression-index", type=int, action="append", default=[],
                        help="explicit diagnostic subset; omit for complete manifest replay")
    parser.add_argument("--expression-start", type=int, help="inclusive source index for bounded shards")
    parser.add_argument("--expression-end", type=int, help="exclusive source index for bounded shards")
    parser.add_argument("--durable-profiles", type=Path,
                        help="tracked-capable directory for per-cell raw paired profile archives")
    parser.add_argument("--commit-checkpoints", action="store_true",
                        help="commit each completed cell and archive immediately")
    parser.add_argument("--reuse-compiled-batches", action="store_true",
                        help="reuse private immutable byte/tool/environment/recipe-matched batch ELFs")
    parser.add_argument("--batch-size", type=int, choices=(8, 16, 32), default=16)
    parser.add_argument("--timeout-seconds", type=int, default=300)
    parser.add_argument("--build-timeout-seconds", type=int, default=900)
    args = parser.parse_args()
    if (args.expression_start is not None and args.expression_start < 0
            or args.expression_end is not None and args.expression_end <= (args.expression_start or 0)):
        parser.error("expression range must be nonnegative and nonempty")
    if args.stage != "baseline" and not args.expected_source_fingerprint:
        parser.error("candidate/final stages require --expected-source-fingerprint")
    if args.stage == "final" and not args.approved_combined_source_ref:
        parser.error("final requires --approved-combined-source-ref")
    if args.stage != "final" and args.approved_combined_source_ref:
        parser.error("--approved-combined-source-ref is only valid for final")
    if args.stage != "baseline" and (
            not args.production_ref or not re.fullmatch(r"[0-9a-f]{40}", args.production_ref)):
        parser.error("candidate/final stages require an explicit full --production-ref")
    args.production_ref = args.production_ref or PIN
    for path in (args.manifest, args.output, args.work, args.target_dir):
        if not path.resolve().is_relative_to(ROOT):
            parser.error("all files must remain inside repository")
    if not 0 <= args.shard_index < args.shard_count:
        parser.error("invalid pattern shard")
    if not 0 <= args.partition_index < args.partition_count:
        parser.error("invalid within-shard pattern partition")
    if args.resume_from and not args.resume_from.resolve().is_relative_to(ROOT):
        parser.error("resume report must remain inside repository")
    if args.adopt_attested_resume != bool(args.attested_work_root):
        parser.error("--adopt-attested-resume and --attested-work-root must be used together")
    if args.attested_work_root and not args.attested_work_root.resolve().is_relative_to(ROOT):
        parser.error("attested work must remain inside repository")
    if min(args.timeout_seconds, args.build_timeout_seconds) < 1:
        parser.error("timeouts must be positive")
    collect(args)


if __name__ == "__main__":
    main()
