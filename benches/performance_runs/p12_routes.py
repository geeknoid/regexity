#!/usr/bin/env python3
"""Export actual compiler route facts without measuring or recompiling matchers."""

import argparse
import csv
import io
import json
import os
from pathlib import Path
import subprocess

from p12_replay import PIN, ROOT, contracts, save, sha


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--compiler-rlib", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    for path in (args.compiler_rlib, args.output):
        if not path.resolve().is_relative_to(ROOT):
            parser.error("compiler artifact and output must remain inside repository")
    subprocess.run(["git", "diff", "--quiet", PIN, "--",
                    "crates/regexity_macros_impl/src"], cwd=ROOT, check=True)
    baseline = json.loads((ROOT / "crates/regexity/benches/instruction_baseline.json").read_text())
    families = sorted({key.split("/")[1] for key in baseline["counts"]
                       if key.startswith("p12_family_attribution/") and "/codegen/" not in key})
    assert len(families) == 42
    cases = contracts()
    lines = ["fn native_cases() -> Vec<(&'static str, RegexOperation, RegexBuilder, RegexBuilder)> {",
             "vec!["]
    for family in families:
        case = cases[family]
        operation = {"count": "Count", "find": "Find", "is_match": "IsMatch",
                     "captures": "Captures"}[case["operation"]]
        builder = (f'RegexBuilder::new("P12Plan", {json.dumps(case["pattern"], ensure_ascii=False)})'
                   f'.dialect(regexity_macros_impl::dialect::Dialect::{"Pcre" if case["pcre"] else "Rust"})'
                   f'.bytes({str(case["bytes"]).lower()}).unicode({str(not case["bytes"]).lower()})')
        forcing = (".force_backend(PlanBackend::Cps)" if case["force"].startswith("force_backend")
                   else f".force_operation_backend(RegexOperation::{operation}, {case['backend']})")
        lines.append(f'({json.dumps(family)}, RegexOperation::{operation}, {builder}, {builder}{forcing}),')
    lines.extend(["]", "}"])
    work = ROOT / "target/p12-route-inspector"
    work.mkdir(parents=True, exist_ok=True)
    table = work / "cases.rs"
    table.write_text("\n".join(lines) + "\n")
    artifact = args.compiler_rlib.resolve()
    fingerprint = (artifact.parent.parent / ".fingerprint" /
                   artifact.stem.removeprefix("lib") /
                   "lib-regexity_macros_impl.json")
    compiler_metadata = json.loads(fingerprint.read_text())
    if compiler_metadata["features"] != '["default"]':
        parser.error("use the native benchmark's default-feature runtime compiler artifact")
    source = ROOT / "tools/p12_routes.rs"
    executable = work / "routes"
    env = os.environ.copy()
    env["P12_ROUTE_TABLE"] = str(table)
    command = ["rustc", "--edition=2024", str(source), "-L", f"dependency={artifact.parent}",
               "--extern", f"regexity_macros_impl={artifact}", "-o", str(executable),
               *compiler_metadata["rustflags"]]
    subprocess.run(command, cwd=ROOT, env=env, check=True)
    output = subprocess.check_output([str(executable)], cwd=ROOT, text=True)
    rows = list(csv.DictReader(io.StringIO(output), delimiter="\t"))
    assert len(rows) == 84
    assert {(row["family"], row["variant"]) for row in rows} == {
        (family, variant) for family in families for variant in ("selected", "forced")}
    save(args.output, {
        "schema": "regexity-p12-native-routes-v1", "kind": "compiler_route_metadata_not_runtime",
        "matcher_pin": PIN, "families": 42, "records": 84,
        "compiler_artifact_sha256": sha(artifact.read_bytes()),
        "compiler_metadata": compiler_metadata, "inspector_source_sha256": sha(source.read_bytes()),
        "case_table_sha256": sha(table.read_bytes()),
        "rustc": subprocess.check_output(["rustc", "-vV"], text=True).strip(),
        "command": command, "cells": rows,
    })
    print(f"Exported {len(rows)} exact native compiler routes: {args.output}")


if __name__ == "__main__":
    main()
