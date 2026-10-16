#!/usr/bin/env python3
"""Collect seven explicitly declared public-operation extensions, not native suites."""

import argparse
from collections import Counter
import os
from pathlib import Path
import sys

from family_replay import load
from pike_extensions import RUNS, extension_guard, focused_extension
from pike_native import (
    ROOT, add_stage_arguments, commit_checkpoint, configure_stage, write_json,
)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_stage_arguments(parser)
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--publish", type=Path, required=True)
    parser.add_argument("--commit-checkpoints", action="store_true")
    args = parser.parse_args()
    reference, fingerprint = configure_stage(parser, args)
    if args.print_source_fingerprint:
        print(fingerprint)
        return
    if args.stage == "baseline":
        parser.error("the original extension baseline is retained, not overwritten")
    sys.path.insert(0, str(ROOT / "tools"))
    from native_source import writable_output
    output = writable_output(args.publish)
    work = args.work.resolve()
    if not work.is_relative_to(ROOT / "target"):
        parser.error("extension work must remain inside target")
    work.mkdir(parents=True, exist_ok=True)
    source_path = RUNS / "pike_suite_extensions_family_cf08416.json.gz"
    source = load(source_path)
    cells = [dict(cell, status="unmeasured", parity="not_run",
                  family_candidate_ir=None, final_regexity_ir=None) for cell in source["cells"]]
    if len(cells) != 7:
        raise ValueError("the seven original declared operation extensions are missing")
    for cell in cells:
        if (cell["dialect"] != "Rust" or cell.get("flags") not in (None, "")
                or cell.get("force_backend") or cell.get("force_operation")
                or cell["operation"] not in ("is_match", "find") or cell["iterations"] != 1):
            raise ValueError("native or forced contracts cannot use a public-operation extension")
    env = dict(os.environ, RUSTC_WRAPPER="", CARGO_BUILD_JOBS="1", REGEXITY_MUTANTS="1",
               CARGO_TARGET_DIR=str(ROOT / "target/pike-suite-focus-build"))
    guard = extension_guard(args, reference, env, source_path)
    report = {
        "schema": "regexity-cell-results-v1", "stage": args.stage,
        "comparison_stage": args.stage, "native_source_identity": guard.identity,
        "measurement": "actual warmed Gungraun named-region Ir; no subtraction",
        "scope": "Seven declared public-operation extensions only; NOT native Sherlock/stress "
                 "benchmark acceptance, and never substitutes for their source wrappers",
        "cells": cells, "inputs": source["inputs"],
    }
    for cell in cells:
        cell.update(focused_extension(cell, source["inputs"], work, env, guard))
        cell["evidence_scope"] = "declared_public_operation_extension_not_native_suite"
        guard.assert_frozen()
        report["summary"] = dict(Counter(row["status"] for row in cells))
        write_json(output, report)
        if args.commit_checkpoints:
            commit_checkpoint()
    return int(any(cell["status"] != "measured" for cell in cells))


if __name__ == "__main__":
    raise SystemExit(main())
