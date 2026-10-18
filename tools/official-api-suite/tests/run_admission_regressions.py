"""Run admission tests against checked-out or historical collectors and retain logs."""

import argparse
import importlib.util
import io
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import types
import unittest


ROOT = Path(__file__).resolve().parents[3]
PACKAGES = {
    "api": "official-api-suite", "operation": "official-operation-suite",
    "family": "official-family-suite", "snapshot": "official-api-suite",
    "ast": "official-api-suite",
}


class CountedResult(unittest.TextTestResult):
    passed = 0

    def addSuccess(self, test):
        self.passed += 1
        super().addSuccess(test)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("suite", choices=PACKAGES)
    parser.add_argument("--collector-ref")
    parser.add_argument("--expect-failure", action="store_true")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    output = args.output.resolve()
    if output.parent != ROOT / "benches/performance_runs" or output.suffix != ".json":
        parser.error("evidence output must be a JSON directly under benches/performance_runs")
    if output.exists():
        parser.error("do not overwrite existing test evidence")
    if args.suite == "ast":
        if args.collector_ref or args.expect_failure:
            parser.error("AST mode records current real Rust tests only")
        manifest = "tools/official-api-suite/tests/ast-contract/Cargo.toml"
        commands = [
            ["cargo", "build", "--locked", "--manifest-path", manifest, "-j", "1"],
            ["cargo", "test", "--locked", "--manifest-path", manifest, "-j", "1"],
            ["cargo", "clippy", "--locked", "--manifest-path", manifest,
             "--workspace", "--all-targets", "-j", "1", "--", "-D", "warnings"],
        ]
        environment = os.environ | {
            "CARGO_BUILD_JOBS": "1", "CARGO_TARGET_DIR": str(ROOT / "target/collector-ast-contract")}
        records = []
        for command in commands:
            completed = subprocess.run(
                command, cwd=ROOT, env=environment, stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT, text=True, check=False)
            records.append({
                "command": command, "exit_status": completed.returncode,
                "raw_log": completed.stdout})
            sys.stdout.write(completed.stdout)
        counts = re.search(
            r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored", records[1]["raw_log"])
        passed = int(counts[1]) if counts else 0
        success = all(record["exit_status"] == 0 for record in records) and passed == 7
        output.write_text(json.dumps({
            "schema": "collector-rust-ast-regression-tests-v1",
            "tests": 7, "passed": passed, "expectation_met": success,
            "commands": records,
            "scope": "actual original callback AST extraction; no native performance claim",
        }, indent=2, sort_keys=True) + "\n")
        return 0 if success else 1
    package = ROOT / "tools" / PACKAGES[args.suite]
    sys.path.insert(0, str(package))
    test_path = package / (
        "test_snapshot_lock.py" if args.suite == "snapshot" else "test_admission_regressions.py")
    spec = importlib.util.spec_from_file_location("admission_regression_tests", test_path)
    tests = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(tests)
    if args.collector_ref:
        if args.suite == "snapshot":
            parser.error("historical snapshot interface is not supported")
        relative = str((package / "run.py").relative_to(ROOT))
        source = subprocess.check_output(
            ["git", "show", f"{args.collector_ref}:{relative}"], cwd=ROOT)
        historical = types.ModuleType("historical_admission_collector")
        historical.__file__ = str(package / "run.py")
        exec(compile(source, historical.__file__, "exec"), historical.__dict__)
        tests.collector = historical
    suite = unittest.defaultTestLoader.loadTestsFromModule(tests)
    stream = io.StringIO()
    result = unittest.TextTestRunner(
        stream=stream, verbosity=2, resultclass=CountedResult).run(suite)
    actual_status = 0 if result.wasSuccessful() else 1
    expected = not result.wasSuccessful() and not result.errors if args.expect_failure else result.wasSuccessful()
    evidence = {
        "schema": "collector-admission-regression-tests-v1",
        "suite": args.suite, "test_file": str(test_path.relative_to(ROOT)),
        "test_payload_commit": subprocess.check_output(
            ["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "collector_ref": args.collector_ref or "checkout",
        "test_process_status": actual_status, "failure_expected": args.expect_failure,
        "expectation_met": expected, "tests": result.testsRun, "passed": result.passed,
        "failed_assertions_including_subtests": len(result.failures), "errors": len(result.errors),
        "skipped": len(result.skipped), "raw_test_log": stream.getvalue(),
        "scope": "admission contract tests; synthetic evidence is not native regex or performance proof",
    }
    output.write_text(json.dumps(evidence, indent=2, sort_keys=True) + "\n")
    sys.stdout.write(stream.getvalue())
    return 0 if expected else 1


if __name__ == "__main__":
    raise SystemExit(main())
