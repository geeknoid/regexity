#!/usr/bin/env python3
"""Exact native P12 contracts, grouped compilation and warmed named-region Ir.

Run each --shard 0, 1 and 2 to preserve all 756 original engine records.
The legacy p12_family_attribution.sh subtraction path is diagnostic-only and
disabled unless explicitly requested; its historical Ir is never acceptance.
"""

import argparse
from collections import Counter, defaultdict
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

from canonical_inventory import LITERALS, decode_rust
from family_replay import ROOT, save, sha
sys.path.insert(0, str(ROOT / "tools"))
from native_source import (
    FrozenSource, NativeBuildFailure, NativeProfileFailure, add_stage_arguments,
    configure_stage, writable_output,
)

HERE = Path(__file__).resolve().parent
SOURCE = ROOT / "crates/regexity/benches/p12_family_attribution.rs"
PACKAGE = ROOT / "tools/p12-instructions"
PIN = "1f46101dcaaa9fbea8a93d346768ffc6838b0c8c"


def split_top(text):
    """Split Rust argument/field lists without splitting strings or nested syntax."""
    result = []
    start = depth = at = 0
    while at < len(text):
        literal = LITERALS.match(text, at)
        if literal:
            at = literal.end()
            continue
        char = text[at]
        if char in "([{":
            depth += 1
        elif char in ")]}":
            depth -= 1
        elif char == "," and depth == 0:
            result.append(text[start:at].strip())
            start = at + 1
        at += 1
    if text[start:].strip():
        result.append(text[start:].strip())
    return result


def string(token, constants):
    token = token.strip()
    if token in constants:
        return string(constants[token], {})
    match = LITERALS.fullmatch(token)
    if not match:
        raise ValueError(f"not an exact Rust string: {token}")
    return match["raw"] if match["raw"] is not None else decode_rust(match["cooked"])


def contracts():
    text = SOURCE.read_text()
    constants = dict(re.findall(r"const (\w+): &str = (.*);", text))
    declarations = {}
    prefix = text[:text.index("#[derive(Clone, Copy)]")]
    for match in re.finditer(r"(?m)^(pair|byte_pair|pcre_pair|primary_pair|byte_primary_pair)!\(", prefix):
        at = match.end()
        start = at
        depth = 1
        while depth:
            literal = LITERALS.match(prefix, at)
            if literal:
                at = literal.end()
                continue
            if prefix[at] == "(":
                depth += 1
            elif prefix[at] == ")":
                depth -= 1
            at += 1
        args = split_top(prefix[start:at - 1])
        declarations[args[0]] = {
            "forced_type": args[1], "pattern": string(args[2], constants),
            "bytes": match[1].startswith("byte_"), "pcre": match[1] == "pcre_pair",
            "force": ("force_backend = Cps" if "primary_pair" in match[1]
                      else f"force_operation = {args[3]}"),
        }
    body = text.split("static CASES: &[Case] = &[", 1)[1].split("\n];", 1)[0]
    cases = {}
    for entry in split_top(body):
        if not entry:
            continue
        if entry.startswith(("count_case!", "primary_case!")):
            args = split_top(entry[entry.index("(") + 1:entry.rindex(")")])
            name, pattern, sample = (string(arg, constants) for arg in args[:3])
            is_count = entry.startswith("count_case!")
            selected = args[-2]
            operation = "count" if is_count else "find"
            backend = args[3] if is_count else "PlanBackend::Cps"
        elif entry.startswith("Case {"):
            fields = dict(field.split(":", 1) for field in split_top(entry[6:-1]))
            fields = {key.strip(): value.strip() for key, value in fields.items()}
            name, pattern, sample = (string(fields[key], constants)
                                     for key in ("name", "pattern", "sample"))
            selected = re.search(r"\b(\w+)\s*\.", fields["selected"])[1]
            kind = fields["kind"]
            if kind.startswith("Kind::Count("):
                operation = "count"
                backend = kind[len("Kind::Count("):-1]
            elif kind == "Kind::Primary":
                operation, backend = "find", "PlanBackend::Cps"
            else:
                op, backend = split_top(kind[len("Kind::Operation("):-1])
                operation = {"IsMatch": "is_match", "Find": "find", "Captures": "captures"}[
                    op.removeprefix("RegexOperation::")]
        else:
            raise ValueError(f"unknown native case entry {entry[:80]}")
        declaration = declarations[selected]
        if declaration["pattern"] != pattern:
            raise ValueError(f"native declaration/case pattern differs: {name}")
        cases[name] = dict(declaration, name=name, sample=sample,
                           operation=operation, backend=backend)
    return cases


def generated(case):
    pattern = json.dumps(case["pattern"], ensure_ascii=False)
    sample = json.dumps(case["sample"], ensure_ascii=False)
    options = ", bytes" if case["bytes"] else ""
    if case["pcre"]:
        options += ", dialect = Pcre"
    operation = case["operation"]
    op_enum = {"count": "Count", "find": "Find", "is_match": "IsMatch",
               "captures": "Captures"}[operation]
    forced = ("builder.force_backend(PlanBackend::Cps)" if case["force"].startswith("force_backend")
              else f"builder.force_operation_backend(RegexOperation::{op_enum}, {case['backend']})")
    lines = [
        f"const PATTERN: &str = {pattern};", f"const SAMPLE: &str = {sample};",
        f'const OPERATION: &str = "{operation}";',
        f"const BYTES: bool = {str(case['bytes']).lower()};",
        f"const PCRE: bool = {str(case['pcre']).lower()};",
        f"regexity::regex!(Selected, {pattern}{options});",
        f"regexity::regex!(Forced, {pattern}{options}, {case['force']});",
        "fn native_builder(forced: bool) -> RegexBuilder {",
        'let builder = RegexBuilder::new("P12Plan", PATTERN)',
        f".dialect(regexity_macros_impl::dialect::Dialect::{'Pcre' if case['pcre'] else 'Rust'})",
        ".bytes(BYTES).unicode(!BYTES);",
        f"if forced {{ {forced} }} else {{ builder }}", "}",
    ]
    argument = "text.as_bytes()" if case["bytes"] else "text"
    for name, matcher in (("selected", "Selected"), ("forced", "Forced")):
        expression = {
            "count": f"{matcher}.count({argument})",
            "find": f"{matcher}.find({argument}).map_or(0, |m| m.end() + 1)",
            "is_match": f"usize::from({matcher}.is_match({argument}))",
            "captures": f"{matcher}.captures({argument}).map_or(0, |c| c.len())",
        }[operation]
        lines.extend([
            f"fn {name}_value(text: &str) -> usize {{ {expression} }}",
            f"fn {name}_spans(text: &str) -> Vec<(usize, usize)> {{",
            f"{matcher}.find_iter({argument}).map(|m| (m.start(), m.end())).collect() }}",
            f"fn {name}_captures(text: &str) -> Option<Vec<Option<(usize, usize)>>> {{",
            f"{matcher}.captures({argument}).map(|c| c.iter().map(|m|",
            "m.map(|m| (m.start(), m.end()))).collect()) }",
        ])
    return "\n".join(lines)


def materialize(case, length, density):
    sample = case["sample"].encode()
    if density == "dense":
        return (sample + b"~") * (length // (len(sample) + 1))
    text = bytearray(b"~" * length)
    if density == "sparse" and len(sample) <= length:
        at = (length - len(sample)) // 2
        text[at:at + len(sample)] = sample
    return bytes(text)


def inventory(shard):
    cells = sorted(
        (cell for index in range(3)
         for cell in json.loads((HERE / f"p12_shard{index}_inventory.json").read_text())["cells"]),
        key=lambda cell: cell["id"],
    )
    assert len(cells) == 756
    assert len({cell["id"] for cell in cells}) == 756
    cases = contracts()
    pair_ids = sorted({cell["native_key"].rsplit("/", 1)[0] for cell in cells})
    assert len(pair_ids) == 378
    pair_indices = {key: index for index, key in enumerate(pair_ids)}
    selected = []
    for index, original in enumerate(cells):
        pair_index = pair_indices[original["native_key"].rsplit("/", 1)[0]]
        if pair_index % 3 != shard:
            continue
        cell = dict(original, canonical_index=index, pair_index=pair_index, shard_index=shard)
        cell.update(baseline_regexity_ir=None, current_regex_ir=None,
                    final_regexity_ir=None, parity="not_run")
        cell["baseline_keys"] = [cell["native_key"]]
        descriptor = cell["native_descriptor"]
        compiler = cell["operation"] == "compilation"
        family = cell["regime"].split("/")[1] if compiler else descriptor["family"]
        case = cases[family]
        cell.update(native_family=family, pattern=case["pattern"],
                    pattern_sha256=sha(case["pattern"].encode()),
                    variant=cell["regime"].split("/")[-1], native_contract=case,
                    kind="compilation_and_static_cost" if compiler else "runtime",
                    operation="compilation" if compiler else case["operation"],
                    historical_ir_status="invalid_process_subtraction_not_acceptance",
                    resolution_status="exact_native_contract",
                    measurement_owner=("01a142d7-3cbc-762e-8da8-353fbd58af03" if shard == 0
                        else "01a142d7-8768-72c5-952a-5ad602882959" if shard == 1
                        else "01a142d7-cc25-733e-b4cf-20fdfae88343"))
        if not compiler:
            length, density = int(descriptor["length"]), descriptor["density"]
            data = materialize(case, length, density)
            cell.update(input_recipe={"kind": "native_p12_materialize", "sample": case["sample"],
                        "requested_length": length, "density": density,
                        "source_function": "p12_family_attribution.rs::materialize"},
                        input_sha256=sha(data), input_bytes=len(data))
        cell["input_recipe_sha256"] = (
            sha(json.dumps(cell["input_recipe"], sort_keys=True).encode())
            if cell["input_recipe"] else None)
        cell["native_contract_sha256"] = sha(json.dumps(case, sort_keys=True).encode())
        cell["status"] = "ready"
        selected.append(cell)
    assert len(selected) == 252
    return selected


def execute(args, report):
    env = os.environ.copy()
    env.update(RUSTC_WRAPPER="", CARGO_BUILD_JOBS="1", REGEXITY_MUTANTS="1",
               CARGO_TARGET_DIR=str(args.target_dir.resolve()))
    guard = FrozenSource(args, args.production_ref, PACKAGE, env,
                         extra=(SOURCE, Path(__file__), HERE / "canonical_inventory.py",
                                HERE / "family_replay.py"))
    if args.resume:
        guard.resume(report.get("native_source_identity"))
        for cell in report["cells"]:
            if cell["status"] == "measured":
                guard.verify_binary(cell["executable_record"])
                guard.verify_profiles(cell["engine_profiles"], cell["executable_record"])
                prefix = ("baseline" if args.stage == "baseline" else
                          "family_candidate" if args.stage == "candidate" else "final")
                metric = prefix + ("_regexity_ir" if cell["kind"] == "runtime" else "_compile_ir")
                if cell[metric] != cell["engine_profiles"]["regexity"]["Ir"]:
                    raise ValueError("resume P12 instruction counter differs from actual profile")
                if "reference" in cell["engine_profiles"]:
                    metric = ("current_regex_ir" if args.stage == "baseline"
                              else prefix + "_reference_ir")
                    if cell[metric] != cell["engine_profiles"]["reference"]["Ir"]:
                        raise ValueError("resume P12 reference counter differs from actual profile")
    report["native_source_identity"] = guard.identity
    groups = defaultdict(list)
    for cell in report["cells"]:
        groups[cell["native_family"]].append(cell)
    args.work.mkdir(parents=True, exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix="run-", dir=args.work.resolve()))
    report["tool"] = {name: subprocess.check_output(command, text=True).strip()
                      for name, command in (
                          ("rustc", ["rustc", "-vV"]), ("cargo", ["cargo", "-V"]),
                          ("valgrind", ["valgrind", "--version"]),
                          ("gungraun", ["gungraun-runner", "--version"]))}
    tooling_commit = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    report.setdefault("initial_tooling_commit", report.get("matcher_commit", tooling_commit))
    report["matcher_commit"] = args.production_ref
    report["reproducer_commit"] = tooling_commit
    report["baseline_matcher_commit"] = PIN
    report["engine_versions"] = {"regex": "1.13.1", "gungraun": "0.19.4",
                                 "reference_api": "regex::bytes::Regex; unicode(!native_bytes)"}
    report["harness_lock_sha256"] = sha((PACKAGE / "Cargo.lock").read_bytes())
    report["tool_executable_sha256"] = {
        name: sha(Path(shutil.which(name) or name).read_bytes())
        for name in ("valgrind", "gungraun-runner")}
    report["compiler_environment"] = {
        key: env.get(key, "") for key in (
            "RUSTFLAGS", "RUSTDOCFLAGS", "CARGO_ENCODED_RUSTFLAGS",
            "CARGO_BUILD_JOBS", "RUSTC_WRAPPER", "CARGO_TARGET_DIR",
            "CARGO_PROFILE_RELEASE_OPT_LEVEL", "CARGO_PROFILE_RELEASE_LTO",
            "CARGO_PROFILE_RELEASE_CODEGEN_UNITS", "REGEXITY_MUTANTS")}
    archive = ROOT / "target/p12-tools/valgrind-3.26.0.tar.bz2"
    expected_archive_sha = "8d54c717029106f1644aadaf802ab9692e53d93dd015cbd19e74190eba616bd7"
    actual_archive_sha = sha(archive.read_bytes()) if archive.exists() else None
    if actual_archive_sha and actual_archive_sha != expected_archive_sha:
        raise ValueError("Valgrind source archive checksum differs from the required pin")
    report["valgrind_source"] = {
        "url": "https://sourceware.org/pub/valgrind/valgrind-3.26.0.tar.bz2",
        "expected_sha256": expected_archive_sha, "verified_sha256": actual_archive_sha,
        "status": "verified" if actual_archive_sha else "archive_not_available_in_collector",
    }
    config = ROOT / ".cargo/config.toml"
    report["repository_cargo_config_sha256"] = sha(config.read_bytes()) if config.exists() else None
    source_paths = [ROOT / "Cargo.toml", ROOT / "Cargo.lock"]
    for crate in ("regexity", "regexity_macros", "regexity_macros_impl"):
        source_paths.extend(path for path in (ROOT / "crates" / crate).rglob("*.rs")
                            if "target" not in path.parts)
        source_paths.append(ROOT / "crates" / crate / "Cargo.toml")
    production_sources = {str(path.relative_to(ROOT)): sha(path.read_bytes())
                          for path in sorted(set(source_paths))}
    if report.get("production_source_sha256", production_sources) != production_sources:
        raise ValueError("resume production differs from the measured source fingerprint")
    report["production_source_sha256"] = production_sources
    if args.stage == "baseline":
        for path in source_paths:
            original = subprocess.check_output(["git", "show", f"{PIN}:{path.relative_to(ROOT)}"])
            if sha(original) != sha(path.read_bytes()):
                raise ValueError(f"baseline production differs from 1f46101: {path}")
    harness_sources = {
        str(path.relative_to(ROOT)): sha(path.read_bytes()) for path in sorted(PACKAGE.rglob("*"))
        if path.is_file() and path.suffix in (".rs", ".toml", ".lock")}
    if report.get("harness_source_sha256", harness_sources) != harness_sources:
        raise ValueError("resume harness differs from the measured source fingerprint")
    report["harness_source_sha256"] = harness_sources
    save(args.output, report)
    for family, cells in groups.items():
        if all(cell["status"] == "measured" for cell in cells):
            continue
        directory = work / family
        directory.mkdir(exist_ok=True)
        env["P12_GENERATED_SOURCE"] = generated(cells[0]["native_contract"])
        build = ["cargo", "bench", "--locked", "--manifest-path", str(PACKAGE / "Cargo.toml"),
                 "--bench", "native", "--no-run"]
        try:
            binary, executable = guard.build(
                build, env, directory, "native",
                {"native_contract": cells[0]["native_contract"],
                 "generated_source_sha256": sha(env["P12_GENERATED_SOURCE"].encode())})
        except NativeBuildFailure:
            for cell in cells:
                if cell["status"] == "measured":
                    continue
                preserve_previous_diagnostics(cell)
                cell.update(status="compile_failure",
                            diagnostic=(directory / "native-build.log").read_text()[-4000:])
            save(args.output, report)
            continue
        binary_sha = executable["sha256"]
        cache = {}
        for cell in cells:
            if cell["status"] == "measured":
                continue
            compiler = cell["kind"] != "runtime"
            descriptor = cell["native_descriptor"]
            length = 256 if compiler else descriptor["length"]
            density = "sparse" if compiler else descriptor["density"]
            engine = "compilation" if compiler else cell["variant"]
            benchmark = f"*::compilation::codegen_{cell['variant']}" if compiler else f"*::{engine}"
            key = (length, density, benchmark)
            if key not in cache:
                home = directory / sha(repr(key).encode())[:16]
                env.update(P12_LENGTH=str(length), P12_REGIME=density)
                code = 0
                try:
                    guard.profile(binary, executable, env, home, home.with_suffix(".log"), benchmark)
                except NativeProfileFailure as error:
                    code = error.returncode
                profiles = raw_instructions(home)
                guard.verify_profiles({str(index): profile for index, profile in enumerate(profiles)},
                                      executable)
                log = home.with_suffix(".log").read_text()
                cache[key] = (code, profiles, log, home)
            code, profiles, log, home = cache[key]
            cell.update(executable_sha256=binary_sha, generated_source_sha256=sha(env["P12_GENERATED_SOURCE"].encode()),
                        raw_profile_location=str(home.relative_to(ROOT)),
                        executable_record=executable)
            if code or len(profiles) != 1:
                cell.update(status="semantic_or_collection_failure", diagnostic=log[-4000:])
            else:
                raw = ROOT / profiles[0]["profile"]
                profile = raw.read_bytes()
                cell.update(status="measured", parity="not_applicable_compilation" if compiler
                            else "native_selected_forced_matched",
                            profile_sha256=sha(profile), parity_evidence=[
                                line for line in log.splitlines()
                                if line.startswith(("P12_PARITY", "P12_REFERENCE", "P12_SPANS", "P12_STATIC"))])
                prefix = ("baseline" if args.stage == "baseline" else
                          "family_candidate" if args.stage == "candidate" else "final")
                metric = prefix + ("_compile_ir" if compiler else "_regexity_ir")
                cell[metric] = profiles[0]["Ir"]
                cell["engine_profiles"] = {"regexity": profiles[0]}
                if compiler:
                    static = re.search(r"P12_STATIC source_bytes=(\d+)", log)
                    cell["source_bytes"] = int(static[1]) if static else None
                elif cell["native_contract"]["pcre"]:
                    cell["reference_status"] = "unsupported_pcre_backreference"
                else:
                    reference_key = (length, density, "reference")
                    if reference_key not in cache:
                        refhome = directory / sha(repr(reference_key).encode())[:16]
                        env.update(P12_LENGTH=str(length), P12_REGIME=density)
                        ref_code = 0
                        try:
                            guard.profile(binary, executable, env, refhome,
                                         refhome.with_suffix(".log"), "*::reference")
                        except NativeProfileFailure as error:
                            ref_code = error.returncode
                        references = raw_instructions(refhome)
                        guard.verify_profiles({str(index): profile
                                              for index, profile in enumerate(references)}, executable)
                        cache[reference_key] = (ref_code, references,
                                              refhome.with_suffix(".log").read_text(), refhome)
                    ref_code, ref_profiles, ref_log, refhome = cache[reference_key]
                    if ref_code or len(ref_profiles) != 1:
                        cell.update(status="reference_collection_failure", reference_diagnostic=ref_log[-4000:])
                    else:
                        reference_metric = ("current_regex_ir" if args.stage == "baseline"
                                            else prefix + "_reference_ir")
                        cell.update(parity="matched",
                                    reference_profile_sha256=ref_profiles[0]["profile_sha256"])
                        cell[reference_metric] = ref_profiles[0]["Ir"]
                        cell["engine_profiles"]["reference"] = ref_profiles[0]
                        cell["reference_raw_profile_location"] = str(refhome.relative_to(ROOT))
                        cell["reference_comparison"] = ("loss" if cell[metric] > cell[reference_metric] else
                            "win" if cell[metric] < cell[reference_metric] else "tie")
            report["summary"] = dict(Counter(cell["status"] for cell in report["cells"]))
            save(args.output, report)
            print(cell["canonical_index"], cell["id"], cell["status"], flush=True)
    guard.assert_frozen()
    report["production_source_unchanged"] = all(
        sha((ROOT / path).read_bytes()) == digest
        for path, digest in report["production_source_sha256"].items())
    report["summary"] = dict(Counter(cell["status"] for cell in report["cells"]))
    report["final_status"] = ("collected" if args.stage == "final"
                              else "not_collected_pending_integrated_candidate")
    save(args.output, report)
    if not report["production_source_unchanged"]:
        raise ValueError("production source changed during collection")


def raw_instructions(home):
    records = []
    for path in sorted(home.rglob("*")):
        if not path.is_file() or ".out" not in path.name:
            continue
        events = summary = None
        for line in path.read_text().splitlines():
            if line.startswith("events:"):
                events = line.split()[1:]
            elif line.startswith("summary:"):
                summary = line.split()[1:]
        if events and summary and "Ir" in events:
            data = path.read_bytes()
            header = []
            for line in data.splitlines(keepends=True):
                if line.startswith((b"ob=", b"fl=", b"fn=")):
                    break
                header.append(line)
            command = next((line for line in data.decode().splitlines()
                            if line.startswith("cmd:")), "")
            records.append({"profile": str(path.relative_to(ROOT)),
                            "Ir": int(summary[events.index("Ir")]),
                            "profile_sha256": sha(data), "header_sha256": sha(b"".join(header)),
                            "command": command})
    return records


def preserve_previous_diagnostics(cell):
    for attempt in cell.get("previous_attempts", []):
        if attempt["status"] == "measured":
            attempt["status"] = "superseded_failure_diagnostic"
    diagnostics = {key: cell.pop(key) for key in ("diagnostic", "reference_diagnostic")
                   if key in cell}
    if diagnostics:
        cell.setdefault("previous_attempts", []).append({
            "status": ("superseded_failure_diagnostic" if cell["status"] == "measured"
                       else cell["status"]), **diagnostics,
            "note": "Earlier collection attempt; not the current result status.",
        })


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--shard", type=int, choices=range(3), required=True)
    add_stage_arguments(parser)
    parser.add_argument("--work", type=Path)
    parser.add_argument("--target-dir", type=Path, default=ROOT / "target/p12-build")
    parser.add_argument("--family", action="append", default=[],
                        help="explicit native-family diagnostic subset; omit for full original shard")
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--inventory-only", action="store_true")
    parser.add_argument("--resume", action="store_true")
    parser.add_argument("--losses-output", type=Path)
    args = parser.parse_args()
    if not args.output.resolve().is_relative_to(ROOT):
        parser.error("output must be inside repository")
    if args.losses_output and not args.losses_output.resolve().is_relative_to(ROOT):
        parser.error("losses-output must be inside repository")
    args.work = args.work or args.output.with_name(args.output.stem + "-work")
    for path in (args.work, args.target_dir):
        if not path.resolve().is_relative_to(ROOT):
            parser.error("work and target directories must remain inside repository")
    if not args.inventory_only:
        reference = configure_stage(parser, args)
        if reference is None:
            return 0
        args.production_ref = reference
        writable_output(args.output)
    cells = inventory(args.shard)
    if args.family:
        unknown = set(args.family) - {cell["native_family"] for cell in cells}
        if unknown:
            parser.error("families absent from selected shard: " + ", ".join(sorted(unknown)))
        cells = [cell for cell in cells if cell["native_family"] in args.family]
    report = {"schema": "regexity-p12-native-v1", "stage": args.stage,
              "shard_index": args.shard, "shard_count": 3,
              "family_filter": sorted(set(args.family)),
              "selection": "sorted distinct native-key pair index mod3; selected/forced paired first",
              "source_sha256": sha(SOURCE.read_bytes()), "cells": cells,
              "measurement": "actual warmed Gungraun named-region Ir; no subtraction"}
    if args.resume:
        existing = json.loads(args.output.read_text())
        if (existing["stage"] != args.stage or existing["shard_index"] != args.shard
                or existing["source_sha256"] != report["source_sha256"]
                or [cell["id"] for cell in existing["cells"]] != [cell["id"] for cell in cells]):
            raise ValueError("resume inventory, stage or source differs")
        report = existing
        for cell, contract in zip(report["cells"], cells, strict=True):
            for key in ("pattern", "input_sha256", "input_bytes", "input_recipe",
                        "native_contract", "native_descriptor", "operation", "variant", "native_key"):
                if cell.get(key) != contract.get(key):
                    raise ValueError(f"resume P12 native contract differs: {cell['id']}/{key}")
            preserve_previous_diagnostics(cell)
            cell.pop("raw_profile_zlib_base64", None)
            cell.pop("reference_raw_profile_zlib_base64", None)
            for key in ("baseline_keys", "input_recipe_sha256", "native_contract_sha256",
                        "historical_ir_status"):
                cell[key] = contract[key]
            if cell["kind"] == "compilation_and_static_cost":
                descriptor = cell["native_descriptor"]
                cell["static_costs"] = {
                    "historical_source_bytes": descriptor["source_bytes"],
                    "historical_benchmark_text_data_bytes": descriptor["benchmark_text_data_bytes"],
                    "historical_benchmark_file_bytes": descriptor["benchmark_file_bytes"],
                    "original_benchmark_size_status": "historical_only_not_fresh_measurement",
                    "fresh_generated_source_bytes": cell.get("source_bytes"),
                    "fresh_source_size_status": "measured" if cell.get("source_bytes") else "not_run",
                }
    if args.inventory_only:
        save(args.output, report)
    else:
        execute(args, report)
    if args.losses_output:
        save(args.losses_output, {
            "schema": "regexity-p12-native-losses-v1", "stage": args.stage,
            "baseline_matcher": PIN,
            "cells": [{key: cell.get(key) for key in (
                "id", "native_key", "pair_index", "pattern", "pattern_sha256",
                "native_family", "operation", "variant", "native_contract",
                "native_descriptor", "input_sha256", "input_recipe_sha256",
                "baseline_regexity_ir", "current_regex_ir", "reference_comparison",
                "family_candidate_regexity_ir", "family_candidate_reference_ir",
                "final_regexity_ir", "final_reference_ir", "status", "parity",
                "executable_record", "engine_profiles",
            )} for cell in report["cells"] if cell.get("reference_comparison") == "loss"],
        })
    return 0


if __name__ == "__main__":
    sys.exit(main())
