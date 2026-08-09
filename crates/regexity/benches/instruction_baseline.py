#!/usr/bin/env python3
"""Record and compare deterministic instruction counts for every benchmark suite."""

from __future__ import annotations

import argparse
import csv
import datetime
import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[3]
BENCHES = ROOT / "crates" / "regexity" / "benches"
BASELINE = BENCHES / "instruction_baseline.json"
WORK_HOME = ROOT / "target" / "instruction-baseline-work"
FORMAT_VERSION = 2
DEFAULT_TOLERANCE = 1.0
DEFAULT_ABSOLUTE_TOLERANCE = 8

DIRECT_SUITES = {
    "sherlock_gungraun": False,
    "features_gungraun": False,
    "literal_set_gungraun": False,
    "performance_gungraun": False,
    "reverse_gungraun": False,
    "operation_attribution_gungraun": False,
    "stress_gungraun": False,
    "codegen_gungraun": True,
}
CUSTOM_SUITES = {
    "regime_matrix": "regime_matrix.sh",
    "backend_attribution": "backend_attribution.sh",
    "alternation_candidate_attribution": "alternation_candidate_attribution.sh",
    "count_family_attribution": "count_family_attribution.sh",
    "p12_family_attribution": "p12_family_attribution.sh",
    "pike_attribution": "pike_attribution.sh",
    "pike_geometric": "pike_geometric.sh",
    "cps_bound_geometric": "cps_bound_geometric.sh",
    "reduced_regressions": "reduced_regressions.sh",
}
ALL_SUITES = tuple(DIRECT_SUITES) + tuple(CUSTOM_SUITES)
BACKEND_ATTRIBUTION_CASES = {
    "2": "direct",
    "4": "direct",
    "8": "direct",
    "12": "table",
    "20": "table",
    "28": "table",
    "40": "table",
}
PIKE_ATTRIBUTION_CASES = {
    "compact-assertions-dense",
    "compact-assertions-sparse",
    "compact-class-dense",
    "compact-class-sparse",
    "compact-epsilon-dense",
    "compact-epsilon-sparse",
    "compact-tagged-class-dense",
    "compact-tagged-class-sparse",
    "compact-tagged-assertions-dense",
    "compact-tagged-assertions-sparse",
    "compact-tagged-epsilon-dense",
    "compact-tagged-epsilon-sparse",
    "literal-2",
    "alt-2",
    "alt-4",
    "alt-8",
    "alt-12",
    "tagged-literal",
    "tagged-alt-2",
    "tagged-alt-4",
    "tagged-alt-8",
    "tagged-look",
}
PIKE_GEOMETRIC_CASES = {
    "direct-erased": ("direct-erased", 12),
    "direct-tagged": ("direct-tagged", 12),
    "compact-erased": ("compact-erased", 256),
    "compact-tagged": ("compact-tagged", 256),
}
PIKE_GEOMETRIC_SIZES = (256, 4096, 65536)
PIKE_GEOMETRIC_SLOPE_TOLERANCE = 1.05
PIKE_GEOMETRIC_INTERVAL_OVERHEAD_PER_STATE = 64
CPS_BOUND_GEOMETRIC_CASES = {
    "quadratic-start-retries": ("Nfa", False),
    "ambiguous-loop": ("Nfa", False),
    "nullable-choice-paths": ("Dfa", False),
    "deterministic-cps": ("Cps", True),
    "deterministic-pike-control": ("Nfa", True),
}
CPS_BOUND_GEOMETRIC_SIZES = (256, 4096, 65536)
CPS_BOUND_GEOMETRIC_SLOPE_TOLERANCE = 1.05


class BaselineError(RuntimeError):
    """A malformed result or failed benchmark command."""


def run(
    command: list[str],
    *,
    env: dict[str, str] | None = None,
    capture: bool = False,
) -> str:
    print("+", " ".join(command), file=sys.stderr, flush=True)
    result = subprocess.run(
        command,
        cwd=ROOT,
        env=env,
        check=False,
        text=True,
        stdout=subprocess.PIPE if capture else None,
    )
    if result.returncode:
        raise BaselineError(f"command exited with status {result.returncode}")
    return result.stdout if capture else ""


def command_output(command: list[str]) -> str:
    try:
        result = subprocess.run(
            command,
            cwd=ROOT,
            check=False,
            text=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
        )
    except OSError:
        return "unavailable"
    if result.returncode:
        return f"unavailable (exit {result.returncode})"
    return result.stdout.strip()


def file_sha256(path: Path) -> str:
    digest = hashlib.sha256()
    digest.update(path.read_bytes())
    return digest.hexdigest()


def environment() -> dict[str, str]:
    cpu = "unknown"
    cpuinfo = Path("/proc/cpuinfo")
    if cpuinfo.exists():
        for line in cpuinfo.read_text(errors="replace").splitlines():
            if line.lower().startswith("model name") and ":" in line:
                cpu = line.split(":", 1)[1].strip()
                break
    return {
        "architecture": platform.machine(),
        "cpu": cpu,
        "os": platform.platform(),
        "rustc": command_output(["rustc", "-vV"]),
        "gungraun_runner": command_output(["gungraun-runner", "--version"]),
        "valgrind": command_output(["valgrind", "--version"]),
        "cargo_lock_sha256": file_sha256(ROOT / "Cargo.lock"),
        "cargo_config_sha256": file_sha256(ROOT / ".cargo" / "config.toml"),
        "rustflags": os.environ.get("RUSTFLAGS", ""),
    }


def metric_int(summary: dict[str, Any], event: str) -> int:
    found: list[int] = []
    for profile in summary.get("profiles", []):
        total = profile.get("summaries", {}).get("total", {}).get("summary", {})
        metric = total.get("Callgrind", {}).get(event, {}).get("metrics", {})
        value = metric.get("Left", {}).get("Int")
        if value is None:
            both = metric.get("Both")
            if isinstance(both, list) and both:
                value = both[0].get("Int")
        if isinstance(value, int):
            found.append(value)
    if len(found) != 1:
        raise BaselineError(
            f"{summary.get('module_path')}::{summary.get('id')}: "
            f"expected one Callgrind {event} metric, found {len(found)}"
        )
    return found[0]


def direct_key(suite: str, summary: dict[str, Any], labels: Path) -> str:
    module = summary.get("module_path")
    function = summary.get("function_name")
    case_id = summary.get("id") or "-"
    if not all(isinstance(value, str) and value for value in [module, function]):
        raise BaselineError(f"{suite}: incomplete benchmark identity in summary")
    label = case_id
    if re.fullmatch(r".*_[0-9]+", case_id):
        label_path = labels / f"{function}--{case_id}"
        if not label_path.is_file():
            raise BaselineError(f"{suite}: missing semantic label for {function}/{case_id}")
        label = label_path.read_text()
        if not label:
            raise BaselineError(f"{suite}: empty semantic label for {function}/{case_id}")
    return f"{suite}/{module}/{function}/{label}"


def collect_direct(
    suite: str, needs_codegen: bool, home: Path, jobs: int
) -> tuple[dict[str, int], dict[str, dict[str, str]]]:
    suite_home = home / suite
    shutil.rmtree(suite_home, ignore_errors=True)
    labels = suite_home / "labels"
    command = ["cargo", "bench", "--quiet", "-p", "regexity"]
    if needs_codegen:
        command += ["--features", "codegen"]
    command += [
        "--bench",
        suite,
        "--",
        "--home",
        str(suite_home),
        f"--parallel={jobs}",
        f"--envs=REGEXITY_INSTRUCTION_LABEL_DIR={labels}",
        "--save-summary=json",
    ]
    run(command)

    counts: dict[str, int] = {}
    descriptors: dict[str, dict[str, str]] = {}
    summaries = sorted(suite_home.rglob("summary.json"))
    if not summaries:
        raise BaselineError(f"{suite}: Gungraun produced no summary.json files")
    for path in summaries:
        summary = json.loads(path.read_text())
        if summary.get("version") != "6":
            raise BaselineError(
                f"{path}: unsupported Gungraun summary version {summary.get('version')!r}"
            )
        key = direct_key(suite, summary, labels)
        if key in counts:
            raise BaselineError(f"{suite}: duplicate benchmark key {key}")
        counts[key] = metric_int(summary, "Ir")
        descriptors[key] = {
            "details": str(summary.get("details") or ""),
            "gungraun_id": str(summary.get("id") or ""),
        }
    if suite == "operation_attribution_gungraun":
        by_function = {
            key.rsplit("::", 1)[-1].split("/", 1)[0]: value
            for key, value in counts.items()
        }
        for size in (2, 4):
            selected = by_function[f"heldout_{size}_selected_is_match"]
            onepass = by_function[f"heldout_{size}_onepass_is_match"]
            if selected != onepass:
                raise BaselineError(
                    f"{suite}: held-out {size}-group selection retired "
                    f"{selected} instructions, forced one-pass retired {onepass}"
                )
        if by_function["selected_is_match"] >= by_function["inherited_is_match"]:
            raise BaselineError(
                f"{suite}: calibration selection did not beat forced one-pass"
            )
        for name, selected in by_function.items():
            if not name.startswith("selected_") or name.startswith("selected_is_match"):
                continue
            inherited_name = f"inherited_{name.removeprefix('selected_')}"
            if inherited_name not in by_function:
                continue
            inherited = by_function[inherited_name]
            dead_band = max(96, inherited * 5 // 100)
            if selected > inherited + dead_band:
                raise BaselineError(
                    f"{suite}: {name} retired {selected} instructions, forced-family "
                    f"{inherited_name} retired {inherited}; exceeds the {dead_band}-instruction "
                    "held-out dead band"
                )
    return counts, descriptors


def parse_custom(
    suite: str, path: Path
) -> tuple[dict[str, int], dict[str, dict[str, str]]]:
    counts: dict[str, int] = {}
    descriptors: dict[str, dict[str, str]] = {}

    def add(key: str, value: str, descriptor: dict[str, str]) -> None:
        if key in counts:
            raise BaselineError(f"{suite}: duplicate benchmark key {key}")
        try:
            counts[key] = int(value)
        except (TypeError, ValueError) as error:
            raise BaselineError(f"{suite}: invalid instruction count for {key}") from error
        descriptors[key] = descriptor

    with path.open(newline="") as stream:
        rows = csv.DictReader(stream, delimiter="\t")
        expected = {
            "regime_matrix": {
                "partition",
                "cell",
                "regexity_instructions",
                "regex_instructions",
                "ratio",
            },
            "backend_attribution": {
                "groups",
                "form",
                "regexity_instructions",
                "regex_instructions",
                "deficit",
            },
            "alternation_candidate_attribution": {
                "partition",
                "branches",
                "selected_instructions",
                "forced_cps_instructions",
                "regex_instructions",
                "selected_vs_cps_ratio",
                "regex_vs_selected_ratio",
            },
            "count_family_attribution": {
                "partition",
                "family",
                "length",
                "density",
                "variant",
                "instructions",
            },
            "p12_family_attribution": {
                "partition",
                "family",
                "length",
                "density",
                "variant",
                "instructions",
                "predicted_work",
                "responsible_term",
            },
            "pike_attribution": {
                "name",
                "form",
                "regexity_instructions",
                "regex_instructions",
                "deficit",
            },
            "pike_geometric": {
                "name",
                "form",
                "regime",
                "bytes",
                "state_bound",
                "instructions",
            },
            "cps_bound_geometric": {
                "name",
                "backend",
                "complexity",
                "bytes",
                "instructions",
            },
            "reduced_regressions": {
                "name",
                "regexity_instructions",
                "regex_instructions",
                "deficit",
            },
        }[suite]
        if set(rows.fieldnames or []) != expected:
            raise BaselineError(
                f"{suite}: unexpected TSV columns {rows.fieldnames!r}; "
                f"expected {sorted(expected)!r}"
            )
        if suite == "regime_matrix":
            for row in rows:
                key = f"{suite}/{row['cell']}"
                descriptor = {"partition": row["partition"]}
                add(f"{key}/regexity", row["regexity_instructions"], descriptor)
                add(f"{key}/regex", row["regex_instructions"], descriptor)
        elif suite == "backend_attribution":
            cases: dict[str, str] = {}
            for row in rows:
                cases[row["groups"]] = row["form"]
                key = f"{suite}/{row['groups']}"
                descriptor = {"form": row["form"]}
                add(f"{key}/regexity", row["regexity_instructions"], descriptor)
                add(f"{key}/regex", row["regex_instructions"], descriptor)
            if cases != BACKEND_ATTRIBUTION_CASES:
                raise BaselineError(
                    f"{suite}: state/code-size forms changed: got {cases!r}, "
                    f"expected {BACKEND_ATTRIBUTION_CASES!r}"
                )
        elif suite == "alternation_candidate_attribution":
            cases: set[int] = set()
            for row in rows:
                branches = int(row["branches"])
                cases.add(branches)
                key = f"{suite}/{branches}"
                descriptor = {
                    "branches": row["branches"],
                    "partition": row["partition"],
                }
                add(f"{key}/selected", row["selected_instructions"], descriptor)
                add(f"{key}/forced-cps", row["forced_cps_instructions"], descriptor)
                add(f"{key}/regex", row["regex_instructions"], descriptor)
            expected_cases = {16, 32, 64, 96}
            if cases != expected_cases:
                raise BaselineError(
                    f"{suite}: branch geometries changed: got {sorted(cases)!r}, "
                    f"expected {sorted(expected_cases)!r}"
                )
        elif suite in {"count_family_attribution", "p12_family_attribution"}:
            seen: set[tuple[str, int, str, str]] = set()
            partitions: set[str] = set()
            for row in rows:
                partitions.add(row["partition"])
                identity = (
                    row["family"],
                    int(row["length"]),
                    row["density"],
                    row["variant"],
                )
                if identity in seen:
                    raise BaselineError(f"{suite}: duplicate case {identity!r}")
                seen.add(identity)
                add(
                    f"{suite}/{row['family']}/{row['length']}/"
                    f"{row['density']}/{row['variant']}",
                    row["instructions"],
                    {
                        "partition": row["partition"],
                        "family": row["family"],
                        "length": int(row["length"]),
                        "density": row["density"],
                        "variant": row["variant"],
                        **(
                            {
                                "predicted_work": row["predicted_work"],
                                "responsible_term": row["responsible_term"],
                            }
                            if suite == "p12_family_attribution"
                            else {}
                        ),
                    },
                )
            families = {family for family, _, _, _ in seen}
            if partitions != {"calibration", "held-out"}:
                raise BaselineError(
                    f"{suite}: expected calibration and held-out partitions, "
                    f"got {sorted(partitions)!r}"
                )
            for family in families:
                lengths = {length for name, length, _, _ in seen if name == family}
                if suite == "p12_family_attribution" and lengths != {
                    256,
                    257,
                    4096,
                    4097,
                }:
                    raise BaselineError(
                        f"{suite}: {family} has unexpected boundary cells "
                        f"{sorted(lengths)!r}"
                    )
                variants = (
                    ("selected", "forced")
                    if suite == "p12_family_attribution"
                    else ("selected", "fixed-4096", "common-prefix", "literal-set")
                )
                expected_cases = {
                    (family, length, density, variant)
                    for length in lengths
                    for density in ("sparse", "dense")
                    for variant in variants
                }
                actual = {case for case in seen if case[0] == family}
                if (
                    suite == "count_family_attribution"
                    and len(lengths) < 5
                    or actual != expected_cases
                ):
                    raise BaselineError(
                        f"{suite}: {family} cases changed: got {sorted(actual)!r}, "
                        f"expected {sorted(expected_cases)!r}"
                    )
            codegen_path = path.with_name(path.stem + ".codegen.tsv")
            if not codegen_path.is_file():
                raise BaselineError(f"{suite}: missing {codegen_path.name}")
            with codegen_path.open(newline="") as codegen_stream:
                codegen_rows = csv.DictReader(codegen_stream, delimiter="\t")
                expected_codegen = (
                    {
                        "family",
                        "variant",
                        "macro_instructions",
                        "source_bytes",
                        "benchmark_text_data_bytes",
                        "benchmark_file_bytes",
                    }
                    if suite == "p12_family_attribution"
                    else {
                        "family",
                        "variant",
                        "decision",
                        "macro_instructions",
                        "source_bytes",
                        "binary_text_data_bytes",
                        "binary_file_bytes",
                        "emitted_functions",
                        "generated_units",
                        "descriptor_bytes",
                        "dispatch_functions",
                        "dispatch_units",
                        "dispatch_descriptors",
                        "dispatch_source",
                        "dispatch_binary",
                        "dispatch_macro",
                        "branch_cost",
                        "predicted_savings",
                        "amortization_calls",
                    }
                )
                if set(codegen_rows.fieldnames or []) != expected_codegen:
                    raise BaselineError(
                        f"{suite}: unexpected codegen columns "
                        f"{codegen_rows.fieldnames!r}"
                    )
                codegen_seen = set()
                for row in codegen_rows:
                    identity = (row["family"], row["variant"])
                    if identity in codegen_seen:
                        raise BaselineError(
                            f"{suite}: duplicate codegen case {identity!r}"
                        )
                    codegen_seen.add(identity)
                    descriptor = (
                        {
                            "source_bytes": int(row["source_bytes"]),
                            "benchmark_text_data_bytes": int(
                                row["benchmark_text_data_bytes"]
                            ),
                            "benchmark_file_bytes": int(row["benchmark_file_bytes"]),
                        }
                        if suite == "p12_family_attribution"
                        else {
                            "decision": row["decision"],
                            "source_bytes": int(row["source_bytes"]),
                            "binary_text_data_bytes": int(
                                row["binary_text_data_bytes"]
                            ),
                            "binary_file_bytes": int(row["binary_file_bytes"]),
                            "emitted_functions": int(row["emitted_functions"]),
                            "generated_units": int(row["generated_units"]),
                            "descriptor_bytes": int(row["descriptor_bytes"]),
                            "dispatch_functions": int(row["dispatch_functions"]),
                            "dispatch_units": int(row["dispatch_units"]),
                            "dispatch_descriptors": int(
                                row["dispatch_descriptors"]
                            ),
                            "dispatch_source": int(row["dispatch_source"]),
                            "dispatch_binary": int(row["dispatch_binary"]),
                            "dispatch_macro": int(row["dispatch_macro"]),
                            "branch_cost": int(row["branch_cost"]),
                            "predicted_savings": int(row["predicted_savings"]),
                            "amortization_calls": int(row["amortization_calls"]),
                        }
                    )
                    add(
                        f"{suite}/codegen/{row['family']}/{row['variant']}",
                        row["macro_instructions"],
                        descriptor,
                    )
            expected_codegen_cases = {
                (family, variant)
                for family in families
                for variant in (
                    ("selected", "forced")
                    if suite == "p12_family_attribution"
                    else ("selected", "common-prefix", "literal-set")
                )
            }
            if codegen_seen != expected_codegen_cases:
                raise BaselineError(
                    f"{suite}: codegen cases changed: got {sorted(codegen_seen)!r}"
                )
            if suite == "p12_family_attribution":
                census_path = path.with_name(path.stem + ".census.tsv")
                if not census_path.is_file():
                    raise BaselineError(f"{suite}: missing {census_path.name}")
                with census_path.open(newline="") as census_stream:
                    census_rows = list(csv.DictReader(census_stream, delimiter="\t"))
                expected_census_columns = {
                    "family",
                    "kind",
                    "selected",
                    "forced",
                    "classification",
                    "decision",
                    "thresholds",
                    "density_probe",
                    "selected_material_cells",
                    "forced_material_cells",
                    "dead_band_cells",
                    "selected_instructions",
                    "forced_instructions",
                    "source_delta",
                    "proof",
                }
                if set(census_rows[0].keys() if census_rows else ()) != expected_census_columns:
                    raise BaselineError(f"{suite}: unexpected crossover census columns")
                crossovers = [
                    row["family"]
                    for row in census_rows
                    if row["classification"] == "generated-crossover"
                ]
                if crossovers != ["count-common-prefix"]:
                    raise BaselineError(
                        f"{suite}: uncovered crossover census changed: {crossovers!r}"
                    )
                if len(census_rows) != 15:
                    raise BaselineError(
                        f"{suite}: crossover census has {len(census_rows)} rows, expected 15"
                    )
        elif suite == "pike_attribution":
            names = set()
            for row in rows:
                names.add(row["name"])
                key = f"{suite}/{row['name']}"
                descriptor = {"form": row["form"]}
                add(f"{key}/regexity", row["regexity_instructions"], descriptor)
                add(f"{key}/regex", row["regex_instructions"], descriptor)
            if names != PIKE_ATTRIBUTION_CASES:
                raise BaselineError(
                    f"{suite}: named cases changed: got {sorted(names)!r}, "
                    f"expected {sorted(PIKE_ATTRIBUTION_CASES)!r}"
                )
        elif suite == "pike_geometric":
            samples: dict[tuple[str, str], dict[int, int]] = {}
            for row in rows:
                name = row["name"]
                if name not in PIKE_GEOMETRIC_CASES:
                    raise BaselineError(f"{suite}: unknown case {name!r}")
                expected_form, expected_state_bound = PIKE_GEOMETRIC_CASES[name]
                try:
                    size = int(row["bytes"])
                    state_bound = int(row["state_bound"])
                    instructions = int(row["instructions"])
                except ValueError as error:
                    raise BaselineError(
                        f"{suite}: non-integer geometry for {name}"
                    ) from error
                if row["form"] != expected_form:
                    raise BaselineError(
                        f"{suite}: {name} form {row['form']!r}, "
                        f"expected {expected_form!r}"
                    )
                if state_bound != expected_state_bound:
                    raise BaselineError(
                        f"{suite}: {name} state bound {state_bound}, "
                        f"expected {expected_state_bound}"
                    )
                if row["regime"] not in {"sparse", "dense"}:
                    raise BaselineError(
                        f"{suite}: {name} has unknown regime {row['regime']!r}"
                    )
                series = samples.setdefault((name, row["regime"]), {})
                if size in series:
                    raise BaselineError(
                        f"{suite}: duplicate {name}/{row['regime']}/{size}"
                    )
                series[size] = instructions
                key = f"{suite}/{name}/{row['regime']}/{size}/regexity"
                descriptor = {
                    "form": row["form"],
                    "state_bound": row["state_bound"],
                }
                add(key, row["instructions"], descriptor)
            expected_series = {
                (name, regime)
                for name in PIKE_GEOMETRIC_CASES
                for regime in ("sparse", "dense")
            }
            if set(samples) != expected_series:
                raise BaselineError(
                    f"{suite}: geometric series changed: got {sorted(samples)!r}"
                )
            for (name, regime), series in sorted(samples.items()):
                if tuple(sorted(series)) != PIKE_GEOMETRIC_SIZES:
                    raise BaselineError(
                        f"{suite}: {name}/{regime} sizes changed: "
                        f"got {sorted(series)!r}"
                    )
                low, middle, high = PIKE_GEOMETRIC_SIZES
                first_delta = series[middle] - series[low]
                second_delta = series[high] - series[middle]
                if first_delta <= 0 or second_delta <= 0:
                    raise BaselineError(
                        f"{suite}: {name}/{regime} has non-positive incremental "
                        f"work ({first_delta}, {second_delta})"
                    )
                interval_ratio = (high - middle) // (middle - low)
                state_bound = PIKE_GEOMETRIC_CASES[name][1]
                allowed = (
                    first_delta
                    * interval_ratio
                    * PIKE_GEOMETRIC_SLOPE_TOLERANCE
                    + state_bound * PIKE_GEOMETRIC_INTERVAL_OVERHEAD_PER_STATE
                )
                first_slope = first_delta / ((middle - low) * state_bound)
                second_slope = second_delta / ((high - middle) * state_bound)
                verdict = "PASS" if second_delta <= allowed else "FAIL"
                print(
                    f"{suite}: {name}/{regime}: "
                    f"counts={series[low]}/{series[middle]}/{series[high]} "
                    f"normalized_slopes={first_slope:.6f}/{second_slope:.6f} "
                    f"limit={PIKE_GEOMETRIC_SLOPE_TOLERANCE:.2f}x+"
                    f"{PIKE_GEOMETRIC_INTERVAL_OVERHEAD_PER_STATE}"
                    f"*state={allowed:.0f} {verdict}",
                    file=sys.stderr,
                )
                if verdict == "FAIL":
                    raise BaselineError(
                        f"{suite}: {name}/{regime} exceeds the linear "
                        f"O(bytes*states) incremental-work bound"
                    )
        elif suite == "cps_bound_geometric":
            samples: dict[str, dict[int, int]] = {}
            for row in rows:
                name = row["name"]
                if name not in CPS_BOUND_GEOMETRIC_CASES:
                    raise BaselineError(f"{suite}: unknown case {name!r}")
                expected_backend, _control = CPS_BOUND_GEOMETRIC_CASES[name]
                if row["backend"] != expected_backend:
                    raise BaselineError(
                        f"{suite}: {name} selected {row['backend']!r}, "
                        f"expected {expected_backend!r}"
                    )
                try:
                    size = int(row["bytes"])
                    instructions = int(row["instructions"])
                except ValueError as error:
                    raise BaselineError(
                        f"{suite}: non-integer geometry for {name}"
                    ) from error
                series = samples.setdefault(name, {})
                if size in series:
                    raise BaselineError(f"{suite}: duplicate {name}/{size}")
                series[size] = instructions
                add(
                    f"{suite}/{name}/{size}/regexity",
                    row["instructions"],
                    {
                        "backend": row["backend"],
                        "complexity": row["complexity"],
                    },
                )
            if set(samples) != set(CPS_BOUND_GEOMETRIC_CASES):
                raise BaselineError(
                    f"{suite}: geometric cases changed: got {sorted(samples)!r}"
                )
            low, middle, high = CPS_BOUND_GEOMETRIC_SIZES
            for name, series in sorted(samples.items()):
                if tuple(sorted(series)) != CPS_BOUND_GEOMETRIC_SIZES:
                    raise BaselineError(
                        f"{suite}: {name} sizes changed: got {sorted(series)!r}"
                    )
                if CPS_BOUND_GEOMETRIC_CASES[name][1]:
                    continue
                first_delta = series[middle] - series[low]
                second_delta = series[high] - series[middle]
                if first_delta <= 0 or second_delta <= 0:
                    raise BaselineError(
                        f"{suite}: {name} has non-positive incremental work "
                        f"({first_delta}, {second_delta})"
                    )
                interval_ratio = (high - middle) // (middle - low)
                allowed = (
                    first_delta
                    * interval_ratio
                    * CPS_BOUND_GEOMETRIC_SLOPE_TOLERANCE
                )
                first_slope = first_delta / (middle - low)
                second_slope = second_delta / (high - middle)
                verdict = "PASS" if second_delta <= allowed else "FAIL"
                print(
                    f"{suite}: {name}: "
                    f"counts={series[low]}/{series[middle]}/{series[high]} "
                    f"slopes={first_slope:.6f}/{second_slope:.6f} "
                    f"limit={CPS_BOUND_GEOMETRIC_SLOPE_TOLERANCE:.2f}x "
                    f"{verdict}",
                    file=sys.stderr,
                )
                if verdict == "FAIL":
                    raise BaselineError(
                        f"{suite}: {name} exceeds the linear incremental-work bound"
                    )
            selected = samples["deterministic-cps"]
            forced = samples["deterministic-pike-control"]
            for size in CPS_BOUND_GEOMETRIC_SIZES:
                if selected[size] >= forced[size]:
                    raise BaselineError(
                        f"{suite}: deterministic CPS control is not faster at "
                        f"{size} bytes ({selected[size]} >= {forced[size]})"
                    )
        elif suite == "reduced_regressions":
            for row in rows:
                key = f"{suite}/{row['name']}"
                add(f"{key}/regexity", row["regexity_instructions"], {})
                add(f"{key}/regex", row["regex_instructions"], {})
        else:
            raise BaselineError(f"no parser for custom suite {suite}")
    if not counts:
        raise BaselineError(f"{suite}: custom benchmark produced no rows")
    return counts, descriptors


def collect_custom(
    suite: str, script: str, home: Path
) -> tuple[dict[str, int], dict[str, dict[str, str]]]:
    output = home / f"{suite}.tsv"
    env = os.environ.copy()
    env["GUNGRAUN_HOME"] = str(home / suite / "gungraun")
    run([str(BENCHES / script), str(output)], env=env)
    return parse_custom(suite, output)


def collect(
    suites: list[str], jobs: int, keep_results: Path | None
) -> tuple[dict[str, int], dict[str, dict[str, str]]]:
    home = WORK_HOME
    destination = keep_results.resolve() if keep_results is not None else None
    if destination is not None:
        if destination.exists():
            raise BaselineError(
                f"--keep-results destination already exists: {destination}"
            )
        if destination == home or home in destination.parents:
            raise BaselineError("--keep-results must be outside the working result directory")
    shutil.rmtree(home, ignore_errors=True)
    home.mkdir(parents=True)
    try:
        counts: dict[str, int] = {}
        descriptors: dict[str, dict[str, str]] = {}
        for suite in suites:
            print(f"\n== {suite} ==", file=sys.stderr, flush=True)
            if suite in DIRECT_SUITES:
                current = collect_direct(suite, DIRECT_SUITES[suite], home, jobs)
            else:
                current = collect_custom(suite, CUSTOM_SUITES[suite], home)
            current_counts, current_descriptors = current
            overlap = counts.keys() & current_counts.keys()
            if overlap:
                raise BaselineError(f"duplicate keys: {', '.join(sorted(overlap))}")
            counts.update(current_counts)
            descriptors.update(current_descriptors)
        if destination is not None:
            shutil.copytree(home, destination)
        return dict(sorted(counts.items())), dict(sorted(descriptors.items()))
    finally:
        shutil.rmtree(home, ignore_errors=True)


def load_baseline() -> dict[str, Any]:
    if not BASELINE.exists():
        raise BaselineError(f"{BASELINE} does not exist; run `instruction_baseline.py write`")
    data = json.loads(BASELINE.read_text())
    if data.get("format_version") != FORMAT_VERSION:
        raise BaselineError(
            f"unsupported baseline format version {data.get('format_version')!r}"
        )
    if not isinstance(data.get("counts"), dict):
        raise BaselineError("baseline has no count map")
    if not isinstance(data.get("environments"), dict):
        raise BaselineError("baseline has no per-suite environment map")
    if not isinstance(data.get("descriptors"), dict):
        raise BaselineError("baseline has no descriptor map")
    return data


def selected_counts(counts: dict[str, int], suites: list[str]) -> dict[str, int]:
    prefixes = tuple(f"{suite}/" for suite in suites)
    return {key: value for key, value in counts.items() if key.startswith(prefixes)}


def comparable_environment(metadata: dict[str, Any] | None) -> dict[str, Any]:
    return {
        key: value
        for key, value in (metadata or {}).items()
        if key != "measured_at_utc"
    }


def write_baseline(
    measured: dict[str, int],
    descriptors: dict[str, dict[str, str]],
    suites: list[str],
    metadata: dict[str, str],
) -> None:
    partial = set(suites) != set(ALL_SUITES)
    if partial and not BASELINE.exists():
        raise BaselineError(
            "cannot create a partial baseline; run `instruction_baseline.py write` first"
        )

    environments: dict[str, dict[str, str | int]]
    if partial:
        previous = load_baseline()
        counts = {
            key: int(value)
            for key, value in previous["counts"].items()
            if not key.startswith(tuple(f"{suite}/" for suite in suites))
        }
        counts.update(measured)
        all_descriptors = {
            key: value
            for key, value in previous.get("descriptors", {}).items()
            if not key.startswith(tuple(f"{suite}/" for suite in suites))
        }
        all_descriptors.update(descriptors)
        environments = dict(previous["environments"])
    else:
        counts = measured
        all_descriptors = descriptors
        environments = {}
    measured_at = datetime.datetime.now(datetime.UTC).isoformat()
    for suite in suites:
        environments[suite] = {**metadata, "measured_at_utc": measured_at}

    data = {
        "format_version": FORMAT_VERSION,
        "file_written_at_utc": measured_at,
        "environments": dict(sorted(environments.items())),
        "counts": dict(sorted(counts.items())),
        "descriptors": dict(sorted(all_descriptors.items())),
    }
    temporary = BASELINE.with_suffix(".json.tmp")
    temporary.write_text(json.dumps(data, indent=2, sort_keys=False) + "\n")
    temporary.replace(BASELINE)
    print(f"wrote {BASELINE} ({len(measured)} measured, {len(counts)} total)")


def compare(
    baseline: dict[str, int],
    measured: dict[str, int],
    tolerance: float,
    absolute_tolerance: int,
) -> int:
    missing = sorted(baseline.keys() - measured.keys())
    added = sorted(measured.keys() - baseline.keys())
    regressions = 0

    print(f"{'DELTA':>10} {'BASELINE':>14} {'CURRENT':>14}  CASE")
    for key in sorted(baseline.keys() & measured.keys()):
        old = int(baseline[key])
        new = measured[key]
        percent = 0.0 if old == 0 and new == 0 else float("inf") if old == 0 else (new - old) * 100 / old
        marker = ""
        delta = new - old
        reference = key.endswith("/regex")
        if reference and delta:
            marker = " reference"
        elif percent > tolerance and delta > absolute_tolerance:
            marker = " REGRESSION"
            regressions += 1
        elif percent < -tolerance:
            marker = " improvement"
        shown = "inf" if percent == float("inf") else f"{percent:+.3f}%"
        print(f"{shown:>10} {old:>14} {new:>14}  {key}{marker}")

    for key in missing:
        print(f"{'missing':>10} {baseline[key]:>14} {'-':>14}  {key}")
    for key in added:
        print(f"{'new':>10} {'-':>14} {measured[key]:>14}  {key}")

    if missing or added:
        print(
            f"\ncase inventory changed: {len(missing)} missing, {len(added)} new",
            file=sys.stderr,
        )
    if regressions:
        print(
            f"\n{regressions} case(s) exceeded both the {tolerance:.3f}% and "
            f"{absolute_tolerance}-instruction tolerances",
            file=sys.stderr,
        )
    return 1 if missing or added or regressions else 0


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=["write", "check", "show"])
    parser.add_argument(
        "--suite",
        action="append",
        choices=ALL_SUITES,
        help="measure only this suite; repeat for several (default: all)",
    )
    parser.add_argument(
        "--jobs",
        type=int,
        default=int(os.environ.get("REGEXITY_INSTRUCTION_JOBS", "4")),
        help="parallel Gungraun cases for direct suites (default: 4)",
    )
    parser.add_argument(
        "--tolerance",
        type=float,
        default=DEFAULT_TOLERANCE,
        help="maximum permitted instruction increase in percent (default: 1)",
    )
    parser.add_argument(
        "--absolute-tolerance",
        type=int,
        default=DEFAULT_ABSOLUTE_TOLERANCE,
        help="minimum absolute increase required to fail (default: 8)",
    )
    parser.add_argument(
        "--keep-results",
        type=Path,
        help="retain raw Gungraun summaries and custom TSV files here",
    )
    parser.add_argument(
        "--allow-environment-mismatch",
        action="store_true",
        help="measure despite differing baseline environment metadata",
    )
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    suites = args.suite or list(ALL_SUITES)
    if args.jobs < 1:
        raise BaselineError("--jobs must be at least 1")
    if args.tolerance < 0:
        raise BaselineError("--tolerance cannot be negative")
    if args.absolute_tolerance < 0:
        raise BaselineError("--absolute-tolerance cannot be negative")

    if args.command == "show":
        baseline = load_baseline()
        for key, value in sorted(selected_counts(baseline["counts"], suites).items()):
            print(f"{value}\t{key}")
        return 0

    metadata = environment()
    baseline = load_baseline() if args.command == "check" else None
    if baseline is not None:
        mismatched = [
            suite
            for suite in suites
            if comparable_environment(baseline["environments"].get(suite)) != metadata
        ]
        if mismatched and not args.allow_environment_mismatch:
            raise BaselineError(
                "baseline environment differs for "
                + ", ".join(mismatched)
                + "; use --allow-environment-mismatch only when this is intentional"
            )
    measured, descriptors = collect(suites, args.jobs, args.keep_results)
    if args.command == "write":
        write_baseline(measured, descriptors, suites, metadata)
        return 0

    assert baseline is not None
    environment_changed = False
    for suite in suites:
        old_environment = comparable_environment(baseline["environments"].get(suite))
        if old_environment != metadata:
            environment_changed = True
            print(
                f"warning: {suite} environment differs from the baseline; "
                "review metadata before attributing deltas to source changes",
                file=sys.stderr,
            )
            old_environment = old_environment or {}
            for key in sorted(set(old_environment) | set(metadata)):
                if old_environment.get(key) == metadata.get(key):
                    continue
                print(
                    f"  {key}: {old_environment.get(key)!r} -> {metadata.get(key)!r}",
                    file=sys.stderr,
                )
    old_descriptors = selected_counts(baseline["descriptors"], suites)
    descriptors_changed = False
    for key in sorted(set(old_descriptors) | set(descriptors)):
        if old_descriptors.get(key) != descriptors.get(key):
            descriptors_changed = True
            print(
                f"descriptor changed: {key}: "
                f"{old_descriptors.get(key)!r} -> {descriptors.get(key)!r}",
                file=sys.stderr,
            )
    expected = selected_counts(baseline["counts"], suites)
    result = compare(expected, measured, args.tolerance, args.absolute_tolerance)
    return 1 if result or descriptors_changed or environment_changed else 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (BaselineError, OSError, ValueError, json.JSONDecodeError) as error:
        print(f"error: {error}", file=sys.stderr)
        raise SystemExit(2) from error
