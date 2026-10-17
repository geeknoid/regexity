#!/usr/bin/env python3
"""Source-bound comparison eligibility; missing compiler evidence remains a gap."""

import argparse
from collections import Counter
from copy import deepcopy
from enum import StrEnum
import json
from pathlib import Path
import re
import shlex
import subprocess
import time

from corpus_source_measure import ROOT, load, materialize, save, sha

SYNTAX = ROOT / "benches/performance_runs/sswork_rust_syntax_rejection_census.json.gz"
ACTUAL = ROOT / "benches/performance_runs/sswork_expression_compile_census.json.gz"
SOURCE_SHA = "414057bb61082145638a755c3f54d2b49352b1d64ac583eb63251078043ac031"
CENSUS_CONTROLLER_SHA = "e993163d9a768e864aee1c6b7010da1ea43e9e31c6de3c1f5e1dac6e0b4eb9d1"
CONFIRMED = "operation_oracle_confirmed"
PENDING_SCHEMA = "regexity-expression-pending-inventory-v1"
PENDING_CONTRACT = {
    "frontend_compilation": "not_run",
    "generated_rust_validation": "not_run",
    "parity": "not_run",
    "measurements": 0,
}
AUTHORIZATION = {
    "authority": "human via supervisor",
    "approved_at": "2026-10-17T17:02:00Z",
    "scope": "Report the 1,417 Rust regex syntax rejections as unsupported comparisons; "
             "retain Regexity correctness coverage and benchmark every directly comparable expression.",
    "not_authorized": "Excluding resource failures, Regexity rejections, missing evidence, "
                      "correctness failures, or treating unsupported/unmeasured cells as wins.",
}


class Status(StrEnum):
    UNSUPPORTED = "unsupported_syntax_comparison"
    PENDING = "compile_evidence_pending"
    RESOURCE = "reference_resource_failure"
    NATIVE_REJECTED = "regexity_compile_failure"
    TOOL_FAILURE = "compile_tool_failure"
    SOURCE_ACCEPTED = "source_generation_accepted"


def identity(path):
    path = path.resolve()
    if not path.is_relative_to(ROOT):
        raise ValueError(f"path escapes checkout: {path}")
    return {"path": str(path.relative_to(ROOT)), "sha256": sha(path.read_bytes())}


def syntax_inventory():
    corpus = ROOT / "expressions.json"
    if sha(corpus.read_bytes()) != SOURCE_SHA:
        raise ValueError("syntax rejection census belongs to a different expression source")
    expressions = load(corpus)
    census = load(SYNTAX)
    if (census["total"] != len(expressions)
            or census["statuses"] != {"parsed": 15311, "parse_failure": 1417}
            or census["provenance"]["parser_version"] != "0.8.11"):
        raise ValueError("unexpected syntax rejection census configuration/counts")
    failures = {}
    for failure in census["failures"]:
        index = failure["index"]
        if (type(index) is not int or not 0 <= index < len(expressions)
                or index in failures or failure["status"] != "parse_failure"
                or failure["expression"] != expressions[index]["expression"]
                or not failure["error"]):
            raise ValueError(f"invalid syntax rejection source binding: {index}")
        failures[index] = failure
    if (len(failures) != 1417 or sum(census["failure_reasons"].values()) != 1417
            or Counter(row["error"].splitlines()[-1] for row in failures.values())
            != census["failure_reasons"]):
        raise ValueError("syntax rejection diagnostics/counts differ")
    return expressions, failures


def classify(reference, native, syntax_failure):
    if reference and reference["status"] == "resource_failure":
        return Status.RESOURCE, "Rust regex actual compilation exceeded its default size limit"
    if reference and reference["status"] in {"process_failure", "timeout"}:
        return Status.TOOL_FAILURE, "Rust regex actual compilation did not complete"
    if reference and reference["status"] == "syntax_rejected":
        return Status.UNSUPPORTED, reference["diagnostic"]["message"]
    if syntax_failure:
        if reference and reference["status"] == "accepted":
            raise ValueError("actual regex compilation contradicts the approved syntax census")
        return Status.UNSUPPORTED, syntax_failure["error"]
    if native and native["status"] == "source_generation_rejected":
        return Status.NATIVE_REJECTED, native["diagnostic"]["display"]
    if native and native["status"] in {"process_failure", "timeout"}:
        return Status.TOOL_FAILURE, "Regexity source generation did not complete"
    if reference and native and reference["status"] == native["status"] == "accepted":
        return Status.SOURCE_ACCEPTED, "Both compiler frontends accepted; generated Rust and parity pending"
    return Status.PENDING, "Actual engine compilation evidence incomplete; syntax acceptance is not comparability"


def inventory(actual_path=ACTUAL):
    expressions, failures = syntax_inventory()
    actual = load(actual_path) if actual_path.exists() else None
    pending_inventory = bool(actual and actual.get("schema") == PENDING_SCHEMA)
    if actual:
        if pending_inventory and (
            actual.get("compile_contract") != PENDING_CONTRACT
            or not actual.get("sources")
            or any(set(row) != {"index", "pattern_sha256"}
                   for row in actual["expressions"])
        ):
            raise ValueError("pending inventory must not claim compiler or measurement evidence")
        if actual["corpus"] != identity(ROOT / "expressions.json"):
            raise ValueError("actual compile census corpus identity differs")
        for source in actual["sources"]:
            # The immutable census predates metadata reconciliation, not compilation.
            if (source["path"] == "benches/performance_runs/expression_comparability.py"
                    and source["sha256"] == CENSUS_CONTROLLER_SHA):
                continue
            if identity(ROOT / source["path"]) != source:
                raise ValueError("actual compile census source changed")
        if len(actual["expressions"]) != len(expressions):
            raise ValueError("actual compile census must retain every index")
    rows = []
    for index, expression in enumerate(expressions):
        pattern = expression["expression"]
        digest = sha(pattern.encode())
        compiled = actual["expressions"][index] if actual else {}
        if actual and (compiled["index"] != index or compiled["pattern_sha256"] != digest):
            raise ValueError(f"actual compile census index/hash differs: {index}")
        reference, native = compiled.get("reference"), compiled.get("regexity")
        for engine, record in (("reference", reference), ("regexity", native)):
            allowed = {"accepted", "process_failure", "timeout"} | (
                {"syntax_rejected", "resource_failure"} if engine == "reference"
                else {"source_generation_rejected"})
            if record and record.get("status") not in allowed:
                raise ValueError(f"invalid {engine} compile status at {index}")
        status, reason = classify(reference, native, failures.get(index))
        rows.append({
            "index": index, "pattern_sha256": digest, "status": status, "reason": reason,
            "reference_compile": deepcopy(reference) if reference else {"status": "not_run"},
            "regexity_compile": deepcopy(native) if native else {"status": "not_run"},
            "regexity_correctness_required": True,
            "regexity_correctness_status": (
                "generated_rust_and_oracle_pending" if native and native["status"] == "accepted"
                else "compile_failure" if native else "compile_evidence_pending"),
            "generated_rust_validation": "not_run", "parity": "not_run",
            "measured": False, "win": False,
            "census_provenance": {
                "scope": ("source_bound_pending_inventory" if pending_inventory
                          else "historical_frontend_census"),
                "artifact": str(actual_path),
                "corpus": deepcopy(actual["corpus"]),
                "source_manifest_sha256": sha(json.dumps(
                    actual["sources"], sort_keys=True, separators=(",", ":")).encode()),
            } if actual else {"scope": "no_actual_compile_census"},
        })
    return rows


def write_pending_inventory(output):
    """Bind every source index without fabricating a frontend census result."""
    from corpus_batch_measure import fingerprints

    output = output.resolve()
    if not output.is_relative_to(ROOT) or output.exists():
        raise ValueError("pending inventory requires a new output inside checkout")
    expressions, _ = syntax_inventory()
    sources = fingerprints()
    sources[str(Path(__file__).relative_to(ROOT))] = sha(Path(__file__).read_bytes())
    report = {
        "schema": PENDING_SCHEMA,
        "corpus": identity(ROOT / "expressions.json"),
        "sources": [{"path": path, "sha256": digest}
                    for path, digest in sorted(sources.items())],
        "compile_contract": PENDING_CONTRACT.copy(),
        "expressions": [
            {"index": index, "pattern_sha256": sha(row["expression"].encode())}
            for index, row in enumerate(expressions)
        ],
        "scope": "All source indices retained; no frontend compilation attempted. "
                 "Native generated-code and per-input operation proofs must be collected separately.",
    }
    save(output, report)


CONTRACT_KEYS = (
    "id", "expression_index", "pattern", "pattern_sha256", "operation", "dialect",
    "regime", "iterations", "input_recipe_ref", "input_sha256", "input_bytes",
)


def validate_child_command(command, executable, engine):
    """Bind the child selectors to corpus.rs's sole group and ordered benchmarks."""
    selectors = {"regexity": "00000", "reference": "00001"}
    if engine not in selectors or not isinstance(command, str) or not command.startswith("cmd:"):
        raise ValueError("missing or invalid corpus child command")
    argv = shlex.split(command.removeprefix("cmd:"))
    if (not Path(executable).is_absolute()
            or argv != [str(executable), "--gungraun-run", "00000", selectors[engine], "00000"]):
        raise ValueError(f"corpus child command does not select the exact {engine} benchmark")
    return argv


def count_oracle_evidence(log):
    """Require the original ordered setup/oracle block for each measured child."""
    lines = log.splitlines()
    engines = ("regexity", "reference")
    evidence = []
    position = 0
    count = None
    while position < len(lines):
        line = lines[position]
        if line.startswith("corpus::"):
            engine = engines[len(evidence) // 2] if len(evidence) < 4 else None
            block = lines[position + 1:position + 5]
            if (engine is None or line != f"corpus::corpus::{engine}" or len(block) != 4
                    or block[0] != "CORPUS_CONTRACT harness=corpus-count-v2 operation=Count"
                    or block[3] != "- end of stdout/stderr"):
                raise ValueError("missing, duplicate or reordered corpus child oracle section")
            parity = re.fullmatch(r"CORPUS_PARITY Count regexity=(\d+) reference=(\d+)", block[1])
            spans = re.fullmatch(r"CORPUS_SPANS matched=(\d+)", block[2])
            if (parity is None or spans is None
                    or parity[1] != parity[2] or parity[1] != spans[1]
                    or (count is not None and parity[1] != count)):
                raise ValueError("child Count and ordered-span oracle totals disagree or are missing")
            count = parity[1]
            evidence.extend(block[1:3])
            position += 5
            continue
        if "CORPUS_" in line or "- end of stdout/stderr" in line:
            raise ValueError("unbound or duplicate corpus child oracle evidence")
        position += 1
    if len(evidence) != 4:
        raise ValueError("both corpus child oracle sections are required")
    return list(dict.fromkeys(evidence))


def invocation_contract(cell, report):
    """Expected retained invocation, never a substitute for collecting one."""
    missing = set(CONTRACT_KEYS) | {
        "measured_profile_directory", "measured_executable", "build_id",
        "executable_sha256", "build_indexes",
    }
    missing -= cell.keys()
    if missing:
        raise ValueError(f"runtime invocation contract missing fields: {', '.join(sorted(missing))}")
    missing = {
        "checkout_root", "stage", "production_ref", "production_fingerprint", "environment",
    } - report.keys()
    if missing:
        raise ValueError(f"runtime invocation report missing fields: {', '.join(sorted(missing))}")
    if report["stage"] not in {"baseline", "candidate", "final"}:
        raise ValueError("runtime invocation requires an explicit valid measurement stage")
    if (type(cell["expression_index"]) is not int or cell["expression_index"] < 0
            or cell["operation"] != "count" or cell["dialect"] != "Rust"
            or type(cell["iterations"]) is not int or cell["iterations"] != 1
            or cell["pattern_sha256"] != sha(cell["pattern"].encode())):
        raise ValueError("runtime invocation requires the exact single-iteration Rust Count contract")
    home = Path(cell["measured_profile_directory"])
    if (home.is_absolute() or ".." in home.parts or home.name != "gungraun"
            or home.parent.name != sha(cell["id"].encode())):
        raise ValueError("measurement directory is not bound to the exact cell identity")
    binary = Path(cell["measured_executable"])
    if binary.is_absolute() or ".." in binary.parts:
        raise ValueError("measured executable must remain inside the frozen checkout")
    root = Path(report["checkout_root"])
    if not root.is_absolute() or ".." in root.parts or root == Path("/"):
        raise ValueError("invalid frozen invocation checkout root")
    if set(report["environment"]) & {"CORPUS_INDEXES", "CORPUS_CASE", "CORPUS_HAYSTACK", "GUNGRAUN_HOME"}:
        raise ValueError("frozen base environment contains per-invocation runtime selectors")
    return {
        "schema": "regexity-corpus-invocation-v1",
        "contract": {key: cell[key] for key in CONTRACT_KEYS},
        "stage": report["stage"],
        "production_ref": report["production_ref"],
        "production_fingerprint": report["production_fingerprint"],
        "build_id": cell["build_id"],
        "elf_sha256": cell["executable_sha256"],
        "command": [str(root / binary), "--save-summary=json", "--nocapture",
                    "--home", str(root / home)],
        "cwd": str(root),
        "environment": dict(
            report["environment"],
            CORPUS_INDEXES=",".join(map(str, cell["build_indexes"])),
            CORPUS_CASE=str(cell["expression_index"]),
            CORPUS_HAYSTACK=str(root / home.parent / "haystack.txt")),
    }


def measured_count_evidence(cell, report):
    """Require positive portable invocation/raw proof, not claimed metadata alone."""
    if not _recorded_count_evidence(cell, report):
        return False
    from corpus_coverage_summary import verify_cell

    verify_cell(cell, report, report)
    return True


def _recorded_count_evidence(cell, report):
    """Check the recorded contract before opening its retained evidence."""
    if report is None or cell.get("status") != "measured":
        return False
    if not cell.get("runtime_invocation") or not cell.get("durable_raw_archive"):
        return False
    stage = report.get("stage")
    if stage not in {"baseline", "candidate", "final"}:
        return False
    prefix = {"baseline": "", "candidate": "family_candidate_", "final": "final_"}[stage]
    if (stage != "baseline" and report.get("expected_source_fingerprint")
            != report.get("production_fingerprint")):
        return False
    if stage == "final" and report.get("approved_combined_source_ref") != report.get("production_ref"):
        return False
    outcome = cell.get("compile_outcome", {})
    if (outcome.get("status") != "compiled"
            or outcome.get("index") != cell["expression_index"]
            or outcome.get("pattern") != cell["pattern"]
            or outcome.get("operation") != "Count"
            or outcome.get("native_compile", {}).get("accepted") is not True
            or outcome.get("reference_compile", {}).get("accepted") is not True
            or outcome.get("applicability", {}).get("status") != "applicable"
            or outcome.get("applicability", {}).get("correctness_failure") is not False
            or cell.get("operation") != "count" or cell.get("dialect") != "Rust"):
        return False
    if (cell.get("parity") != "matched"
            or (prefix and (cell.get(prefix + "status") != "measured"
                            or cell.get(prefix + "parity") != "matched"))
            or cell.get(prefix + "measurement_commit") != report.get("production_ref")
            or not report.get("production_ref")):
        return False
    evidence = cell.get(prefix + "parity_evidence", [])
    counts = [re.fullmatch(r"CORPUS_PARITY Count regexity=(\d+) reference=(\d+)", line)
              for line in evidence]
    counts = [match.groups() for match in counts if match]
    spans = [re.fullmatch(r"CORPUS_SPANS matched=(\d+)", line) for line in evidence]
    spans = [match.group(1) for match in spans if match]
    if (len(counts) != 1 or len(spans) != 1
            or counts[0][0] != counts[0][1] or counts[0][0] != spans[0]):
        return False
    build = report.get("builds", {}).get(cell.get("build_id"), {})
    identity_record = build.get("identity", {})
    sources = report.get("source_sha256")
    production = {path: digest for path, digest in (sources or {}).items()
                  if path.startswith("crates/")}
    if (not production or identity_record.get("sources") != sources
            or identity_record.get("drivers") != report.get("driver_sha256")
            or not report.get("driver_sha256")
            or identity_record.get("tools") != report.get("tool_sha256")
            or not report.get("tool_sha256")
            or sha(json.dumps(production, sort_keys=True, separators=(",", ":")).encode())
            != report.get("production_fingerprint")
            or identity_record.get("indexes") != cell.get("build_indexes")
            or cell["expression_index"] not in identity_record.get("indexes", [])):
        return False
    indexes = identity_record["indexes"]
    if (identity_record.get("environment") != dict(
            report.get("environment", {}), CORPUS_INDEXES=",".join(map(str, indexes)))
            or identity_record.get("build") != [
                "cargo", "bench", "--locked", "--manifest-path",
                str(Path(report.get("checkout_root", str(ROOT)))
                    / "tools/corpus-instructions/Cargo.toml"),
                "--bench", "corpus", "--no-run", "--message-format=json",
            ]):
        return False
    build_digest = sha(json.dumps({
        "identity": identity_record, "elf_sha256": build.get("elf_sha256"),
        "generated_source_sha256": build.get("generated_source_sha256"),
    }, sort_keys=True, separators=(",", ":")).encode())
    elf = cell.get("executable_sha256")
    if (build_digest != cell.get("build_id") or build.get("elf_sha256") != elf
            or not isinstance(elf, str) or not re.fullmatch(r"[0-9a-f]{64}", elf)
            or not re.fullmatch(r"[0-9a-f]{64}", build.get("generated_source_sha256", ""))):
        return False
    attestation = cell.get("executable_attestation", {})
    expected = {"sha256": elf, "mode": "0o555"}
    if attestation.get("before") != expected or attestation.get("after") != expected:
        return False
    recipe = report.get("inputs", {}).get(cell.get("input_recipe_ref"))
    if recipe is None:
        return False
    data = materialize(recipe)
    if sha(data) != cell.get("input_sha256") or len(data) != cell.get("input_bytes"):
        return False
    raw = cell.get(prefix + "raw_profiles", {})
    ours = cell.get("baseline_regexity_ir" if not prefix else prefix + "regexity_ir")
    reference = cell.get("current_regex_ir" if not prefix else prefix + "reference_ir")
    if set(raw) != {"regexity", "reference"}:
        return False
    executable = str(Path(report.get("checkout_root", str(ROOT))) / cell.get("measured_executable", ""))
    for engine, scalar in (("regexity", ours), ("reference", reference)):
        profile = raw[engine]
        try:
            validate_child_command(profile.get("command"), executable, engine)
        except ValueError:
            return False
        if (type(scalar) is not int or scalar <= 0
                or type(profile.get("Ir")) is not int or profile["Ir"] != scalar
                or profile.get("executable_attestation") != attestation
                or engine not in Path(profile.get("profile", "")).parts
                or any(not re.fullmatch(r"[0-9a-f]{64}", profile.get(key, ""))
                       for key in ("sha256", "header_sha256"))):
            return False
    return True


def annotate_cells(cells, comparisons=None, report=None):
    """Retain every contract; only approved unsupported pairs leave the work queue."""
    comparisons = inventory() if comparisons is None else comparisons
    for cell in cells:
        index = cell["expression_index"]
        if type(index) is not int or not 0 <= index < len(comparisons):
            raise ValueError(f"invalid expression index: {index}")
        comparison = comparisons[index]
        if sha(cell["pattern"].encode()) != comparison["pattern_sha256"]:
            raise ValueError(f"comparison pattern differs at index {index}")
        cell["comparison_eligibility"] = comparison["status"]
        cell["comparison_reason"] = comparison["reason"]
        cell["regexity_correctness_required"] = True
        cell["regexity_correctness_status"] = comparison["regexity_correctness_status"]
        cell["regexity_correctness_obligation"] = "pending"
        cell["census_comparison"] = deepcopy(comparison)
        cell["comparison_metadata_revision"] = "source-bound-measured-count-v2"
        cell.pop("comparison_measurement_scope", None)
        if comparison["status"] == Status.UNSUPPORTED:
            if cell["status"] == "measured":
                raise ValueError("unsupported syntax cannot have a measured comparison")
            cell.update(status=Status.UNSUPPORTED, parity="not_run", measured=False, win=False)
        elif measured_count_evidence(cell, report):
            cell["comparison_eligibility"] = CONFIRMED
            cell["comparison_reason"] = (
                "Source-bound generated Rust compiled; Count and ordered span oracle matched "
                "for this measured input only; no performance verdict implied")
            cell["regexity_correctness_status"] = "matched_for_measured_count_input"
            cell["regexity_correctness_obligation"] = "satisfied_for_measured_count_input"
            cell["comparison_measurement_scope"] = {
                "production_ref": report["production_ref"],
                "production_fingerprint": report["production_fingerprint"],
                "stage": report.get("stage", "baseline"),
                "build_id": cell["build_id"],
                "input_sha256": cell["input_sha256"],
                "qualification": "Recorded source/input only; not current-checkout certification",
            }
        elif cell["status"] == "measured":
            cell["comparison_reason"] = (
                comparison["reason"] + "; retained exact runtime invocation proof missing or incomplete")
    return cells


def reconciled_measurements(paths, manifest_path, comparisons=None, resources_path=None):
    """Read immutable archives through the existing verifier, without rewriting them."""
    from corpus_coverage_summary import inside, verify_cell, verify_report

    comparisons = inventory() if comparisons is None else comparisons
    manifest = load(manifest_path)
    contracts = {cell["id"]: cell for cell in manifest["cells"]}
    if len(contracts) != len(manifest["cells"]):
        raise ValueError("duplicate declared Count contract identity")
    resources = load(resources_path or ROOT / "benches/performance_runs/sswork_pinned_tools.json")
    cells, sources, scope = {}, [], None
    keys = ("expression_index", "pattern", "pattern_sha256", "operation", "dialect",
            "regime", "iterations", "input_sha256", "input_bytes", "input_recipe_ref")
    for path in paths:
        path = inside(path)
        report = load(path)
        current_scope = verify_report(report, manifest_path, resources)
        if scope is not None and scope != current_scope:
            raise ValueError("cannot reconcile different measurement source/tool scopes")
        scope = current_scope
        source = identity(path)
        sources.append(source)
        for original in report["cells"]:
            cell = deepcopy(original)
            contract = contracts.get(cell["id"])
            if contract is None or any(cell.get(key) != contract.get(key) for key in keys):
                raise ValueError(f"measurement differs from declared Count contract: {cell['id']}")
            annotate_cells([cell], comparisons, report)
            if cell["status"] == "measured":
                verify_cell(cell, report, manifest)
                if cell["comparison_eligibility"] != CONFIRMED:
                    raise ValueError(f"measured Count reconciliation evidence incomplete: {cell['id']}")
            previous = cells.get(cell["id"])
            if previous is not None and previous != cell:
                raise ValueError(f"conflicting reconciled Count attempts: {cell['id']}")
            cells[cell["id"]] = cell
    return {"cells": cells, "reports": sources, "scope": scope}


def collect(args):
    runner = args.runner.resolve()
    output = args.output.resolve()
    if not output.is_relative_to(ROOT):
        raise ValueError("output escapes checkout")
    expressions, _ = syntax_inventory()
    runner_identity = identity(runner)
    sources = [identity(Path(__file__)),
               identity(ROOT / "tools/expression-bench/src/inventory_compile.rs"),
               identity(ROOT / "tools/expression-bench/Cargo.lock")]
    for crate in ("regexity", "regexity_macros_impl"):
        sources.extend(identity(path) for path in sorted((ROOT / "crates" / crate / "src").rglob("*.rs")))
        sources.append(identity(ROOT / "crates" / crate / "Cargo.toml"))
    corpus = identity(ROOT / "expressions.json")
    if output.exists():
        report = load(output)
        if (report["sources"] != sources or report["corpus"] != corpus
                or report["runner"] != runner_identity):
            raise ValueError("cannot resume census from different sources or executable")
    else:
        report = {
            "schema": "regexity-expression-compile-census-v1",
            "corpus": corpus, "sources": sources, "authorization": AUTHORIZATION,
            "runner": runner_identity,
            "compile_contract": {
                "reference": "regex 1.13.1 RegexBuilder::new(pattern).build(), all defaults; "
                             "equivalent to official regex::Regex::new",
                "regexity": "RegexBuilder::new(...).dialect(Dialect::Rust).build_reporting(); "
                            "unicode-properties; default options",
                "generated_rust_validation": "not_run; source generation acceptance is not a successful cargo build",
                "parity": "not_run", "measurements": 0,
            },
            "expressions": [
                {"index": index, "pattern_sha256": sha(row["expression"].encode())}
                for index, row in enumerate(expressions)
            ],
        }
    def checkpoint():
        report["counts"] = {
            engine: dict(Counter(row.get(engine, {}).get("status", "not_run")
                                 for row in report["expressions"]))
            for engine in ("reference", "regexity")
        }
        save(output, report)

    def run(engine, start, length):
        try:
            result = subprocess.run(
                [str(runner), str(ROOT / "expressions.json"), engine, str(start), str(length)],
                cwd=ROOT, capture_output=True, text=True, timeout=args.timeout_seconds,
                check=False,
            )
        except subprocess.TimeoutExpired as error:
            text = error.stdout or b""
            text = text.decode() if isinstance(text, bytes) else text
            failure = {"status": "timeout", "timeout_seconds": args.timeout_seconds}
        else:
            text = result.stdout
            failure = {"status": "process_failure", "exit_code": result.returncode,
                       "diagnostic": result.stderr[-8000:]}
            if result.returncode == 0:
                failure = None
        seen = set()
        for line in text.splitlines():
            record = json.loads(line)
            index = record["index"]
            if (index in seen or not start <= index < start + length
                    or record["engine"] != engine
                    or record["pattern"] != expressions[index]["expression"]
                    or record["status"] not in {
                        "accepted", "syntax_rejected", "resource_failure", "source_generation_rejected"}):
                raise ValueError("runner emitted invalid/duplicate compile record")
            seen.add(index)
            record.pop("pattern")
            report["expressions"][index][engine] = record
        missing = set(range(start, start + length)) - seen
        if missing and failure is None:
            raise ValueError("successful runner omitted compile records")
        for index in missing:
            report["expressions"][index][engine] = failure
        if engine == "reference" or start % 32 == 31:
            checkpoint()

    if any("reference" not in row for row in report["expressions"]):
        run("reference", 0, len(expressions))
    deadline = time.monotonic() + args.native_budget_seconds
    for index, row in enumerate(report["expressions"]):
        if time.monotonic() >= deadline:
            break
        if "regexity" not in row:
            run("regexity", index, 1)
    checkpoint()
    print(json.dumps(report["counts"], sort_keys=True))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--runner", type=Path)
    mode.add_argument("--pending-inventory", action="store_true",
                      help="write a source-bound full-index inventory with no compiler claims")
    parser.add_argument("--output", type=Path, default=ACTUAL)
    parser.add_argument("--timeout-seconds", type=float, default=120)
    parser.add_argument("--native-budget-seconds", type=float, default=120)
    args = parser.parse_args()
    if args.timeout_seconds <= 0 or args.native_budget_seconds < 0:
        parser.error("timeout must be positive and native budget nonnegative")
    if args.pending_inventory:
        write_pending_inventory(args.output)
    else:
        collect(args)


if __name__ == "__main__":
    main()
