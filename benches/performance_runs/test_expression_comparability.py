"""Source acceptance is not generated-code validation, parity, or a measured win."""

import argparse
import copy
import io
import json
from pathlib import Path
import subprocess
import sys
import unittest
from unittest.mock import Mock, patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import expression_comparability as comparability
from all_expression_instructions import REGIMES
import coverage_ledger


def accepted():
    return {"status": "accepted"}


def bound_identity(path):
    return {"path": str(path.relative_to(comparability.ROOT)), "sha256": "a" * 64}


class ClassificationTests(unittest.TestCase):
    def test_syntax_acceptance_without_actual_compilation_remains_pending(self):
        for reference, native in (
            (None, None), (accepted(), None), (None, accepted()),
        ):
            with self.subTest(reference=reference, native=native):
                status, _ = comparability.classify(reference, native, None)
                self.assertEqual(status, comparability.Status.PENDING)

    def test_approved_unsupported_syntax_retains_diagnostic(self):
        failure = {"error": "look-around is not supported"}
        for native in (
            None, accepted(),
            {"status": "source_generation_rejected", "diagnostic": {"display": "rejected"}},
        ):
            with self.subTest(native=native):
                status, reason = comparability.classify(None, native, failure)
                self.assertEqual(status, comparability.Status.UNSUPPORTED)
                self.assertEqual(reason, failure["error"])

    def test_reference_resource_and_tool_failures_are_not_syntax_exclusions(self):
        for reference_status, expected in (
            ("resource_failure", comparability.Status.RESOURCE),
            ("process_failure", comparability.Status.TOOL_FAILURE),
            ("timeout", comparability.Status.TOOL_FAILURE),
        ):
            for syntax in (None, {"error": "unsupported"}):
                with self.subTest(reference_status=reference_status, syntax=syntax):
                    status, _ = comparability.classify(
                        {"status": reference_status}, accepted(), syntax,
                    )
                    self.assertEqual(status, expected)

    def test_native_rejection_and_tool_failures_are_explicit_gaps(self):
        status, reason = comparability.classify(
            accepted(),
            {"status": "source_generation_rejected", "diagnostic": {"display": "native error"}},
            None,
        )
        self.assertEqual(status, comparability.Status.NATIVE_REJECTED)
        self.assertEqual(reason, "native error")
        for native_status in ("process_failure", "timeout"):
            with self.subTest(native_status=native_status):
                status, _ = comparability.classify(
                    accepted(), {"status": native_status}, None,
                )
                self.assertEqual(status, comparability.Status.TOOL_FAILURE)

    def test_frontend_acceptance_is_not_generated_rust_or_parity(self):
        status, reason = comparability.classify(accepted(), accepted(), None)
        self.assertEqual(status, comparability.Status.SOURCE_ACCEPTED)
        self.assertIn("generated Rust and parity pending", reason)

    def test_actual_acceptance_cannot_contradict_approved_syntax_census(self):
        with self.assertRaisesRegex(ValueError, "contradicts"):
            comparability.classify(accepted(), accepted(), {"error": "unsupported"})

    def test_actual_syntax_rejection_preserves_compiler_diagnostic(self):
        status, reason = comparability.classify(
            {"status": "syntax_rejected", "diagnostic": {"message": "unsupported look-around"}},
            None, {"error": "unsupported look-around"},
        )
        self.assertEqual(status, comparability.Status.UNSUPPORTED)
        self.assertEqual(reason, "unsupported look-around")


class InventoryTests(unittest.TestCase):
    def setUp(self):
        self.expressions = [
            {"expression": "(?=a)"}, {"expression": ""}, {"expression": "a"},
        ]
        self.failures = {0: {"error": "look-around is not supported"}}
        self.actual_path = Mock(spec=Path)
        self.actual_path.exists.return_value = True
        self.report = {
            "corpus": bound_identity(comparability.ROOT / "expressions.json"),
            "sources": [bound_identity(HERE / "expression_comparability.py")],
            "expressions": [
                {
                    "index": index,
                    "pattern_sha256": comparability.sha(row["expression"].encode()),
                }
                for index, row in enumerate(self.expressions)
            ],
        }

    def inventory(self, report=None):
        with (
            patch.object(comparability, "syntax_inventory",
                         return_value=(self.expressions, self.failures)),
            patch.object(comparability, "identity", side_effect=bound_identity),
            patch.object(comparability, "load",
                         return_value=self.report if report is None else report),
        ):
            return comparability.inventory(self.actual_path)

    def assert_obligations_retained(self, rows):
        self.assertEqual([row["index"] for row in rows], list(range(len(self.expressions))))
        self.assertEqual(
            [row["pattern_sha256"] for row in rows],
            [comparability.sha(row["expression"].encode()) for row in self.expressions],
        )
        for row in rows:
            self.assertTrue(row["regexity_correctness_required"])
            self.assertEqual(row["generated_rust_validation"], "not_run")
            self.assertEqual(row["parity"], "not_run")
            self.assertIs(row["measured"], False)
            self.assertIs(row["win"], False)

    def test_missing_census_keeps_unsupported_and_every_accepted_pending_entry(self):
        self.actual_path.exists.return_value = False
        rows = self.inventory()
        self.assert_obligations_retained(rows)
        self.assertEqual(
            [row["status"] for row in rows],
            [comparability.Status.UNSUPPORTED, comparability.Status.PENDING,
             comparability.Status.PENDING],
        )
        for row in rows:
            self.assertEqual(row["reference_compile"], {"status": "not_run"})
            self.assertEqual(row["regexity_compile"], {"status": "not_run"})

    def test_actual_source_acceptance_and_resource_gaps_never_become_wins(self):
        self.report["expressions"][1].update(reference=accepted(), regexity=accepted())
        self.report["expressions"][2].update(
            reference={"status": "resource_failure"}, regexity=accepted(),
        )
        rows = self.inventory()
        self.assert_obligations_retained(rows)
        self.assertEqual(rows[1]["status"], comparability.Status.SOURCE_ACCEPTED)
        self.assertEqual(rows[2]["status"], comparability.Status.RESOURCE)

    def test_partial_engine_evidence_does_not_remove_entries(self):
        self.report["expressions"][1]["reference"] = accepted()
        self.report["expressions"][2]["regexity"] = accepted()
        rows = self.inventory()
        self.assert_obligations_retained(rows)
        self.assertEqual([row["status"] for row in rows[1:]], [comparability.Status.PENDING] * 2)

    def test_explicit_pending_inventory_retains_indices_without_frontend_claims(self):
        self.report.update(schema=comparability.PENDING_SCHEMA,
                           compile_contract=comparability.PENDING_CONTRACT.copy())
        rows = self.inventory()
        self.assert_obligations_retained(rows)
        for row in rows:
            self.assertEqual(row["census_provenance"]["scope"], "source_bound_pending_inventory")
            self.assertEqual(row["reference_compile"], {"status": "not_run"})
            self.assertEqual(row["regexity_compile"], {"status": "not_run"})
        self.assertEqual([row["status"] for row in rows[1:]], [comparability.Status.PENDING] * 2)

    def test_pending_inventory_rejects_compiler_claims_and_changed_contract(self):
        self.report.update(schema=comparability.PENDING_SCHEMA,
                           compile_contract=comparability.PENDING_CONTRACT.copy())
        for mutation in (
            lambda report: report["expressions"][1].update(reference=accepted()),
            lambda report: report["expressions"][1].update(regexity=accepted()),
            lambda report: report["compile_contract"].update(measurements=1),
            lambda report: report["compile_contract"].update(frontend_compilation="accepted"),
            lambda report: report.update(sources=[]),
        ):
            with self.subTest(mutation=mutation):
                report = copy.deepcopy(self.report)
                mutation(report)
                with self.assertRaisesRegex(ValueError, "must not claim"):
                    self.inventory(report)

    def test_missing_duplicate_reordered_and_wrong_hash_records_fail_closed(self):
        mutations = [
            lambda rows: rows.pop(),
            lambda rows: rows.append(copy.deepcopy(rows[0])),
            lambda rows: rows.__setitem__(1, copy.deepcopy(rows[0])),
            lambda rows: rows.reverse(),
            lambda rows: rows[1].update(index=99),
            lambda rows: rows[1].update(pattern_sha256="0" * 64),
        ]
        for mutate in mutations:
            with self.subTest(mutation=mutate):
                report = copy.deepcopy(self.report)
                mutate(report["expressions"])
                with self.assertRaises(ValueError):
                    self.inventory(report)

    def test_changed_corpus_and_compiler_source_hashes_fail_closed(self):
        for field in ("corpus", "sources"):
            with self.subTest(field=field):
                report = copy.deepcopy(self.report)
                binding = report[field] if field == "corpus" else report[field][0]
                binding["sha256"] = "0" * 64
                with self.assertRaisesRegex(ValueError, "identity differs|source changed"):
                    self.inventory(report)

    def test_all_expression_regimes_remain_in_unmeasured_ledger(self):
        cells = [
            {
                "id": f"corpus/{index}/{regime}", "expression_index": index,
                "pattern_sha256": comparability.sha(row["expression"].encode()),
                "operation": "count", "regime": regime, "dialect": "Rust",
                "input_sha256": "b" * 64, "input_bytes": 0,
                "input_recipe_ref": f"fixture/{regime}", "iterations": 1,
            }
            for index, row in enumerate(self.expressions) for regime in REGIMES
        ]
        corpus = {
            "corpus": bound_identity(comparability.ROOT / "expressions.json"),
            "regimes": list(REGIMES), "cells": cells,
        }
        native = {"cells": [], "sources": {}}
        comparisons = self.inventory()
        with (
            patch.object(coverage_ledger, "load", side_effect=[corpus, self.expressions, native]),
            patch.object(coverage_ledger, "expression_inventory", return_value=comparisons),
            patch.object(coverage_ledger, "identity", side_effect=bound_identity),
            patch.object(coverage_ledger, "production_fingerprint", return_value="fixture"),
            patch.object(coverage_ledger, "command", return_value="fixture"),
            patch("canonical_inventory.register_current_p12"),
            patch("canonical_inventory.register_current_operation_calibrations"),
            patch.object(coverage_ledger, "save") as save,
            patch("sys.stdout", new_callable=io.StringIO),
        ):
            coverage_ledger.inventory(HERE / "unused-test-ledger.json")
        ledger = save.call_args.args[1]
        self.assertEqual(len(REGIMES), 13)
        self.assertEqual(len(ledger["cells"]), len(self.expressions) * 13)
        self.assertEqual(
            {(row["expression_index"], row["regime"]) for row in ledger["cells"]},
            {(index, regime) for index in range(len(self.expressions)) for regime in REGIMES},
        )
        self.assertEqual(ledger["summary"]["measured"], 0)
        self.assertEqual(ledger["summary"]["unsupported_comparison_cells"], 13)
        self.assertEqual(ledger["summary"]["regexity_correctness_required_cells"], 39)
        self.assertEqual(ledger["summary"]["confirmed_comparable_by_operation_oracle"], 0)
        for row in ledger["cells"]:
            comparison = comparisons[row["expression_index"]]
            self.assertEqual(
                row["status"],
                comparability.Status.UNSUPPORTED if row["expression_index"] == 0 else "unmeasured",
            )
            self.assertEqual(row["applicability"], comparison["status"])
            self.assertEqual(row["comparison_reason"], comparison["reason"])
            self.assertTrue(row["regexity_correctness_required"])
            self.assertIs(row["measured"], False)
            self.assertIs(row["win"], False)


class AnnotationTests(unittest.TestCase):
    def setUp(self):
        self.comparisons = [
            {
                "index": index, "pattern_sha256": comparability.sha(pattern.encode()),
                "status": status, "reason": f"fixture {status}",
                "regexity_correctness_status": (
                    "generated_rust_and_oracle_pending"
                    if status == comparability.Status.SOURCE_ACCEPTED else "compile_evidence_pending"
                ),
            }
            for index, (pattern, status) in enumerate(zip(
                ("(?=a)", "", "a", "b", "c", "d"), comparability.Status,
            ))
        ]
        self.cells = [
            {
                "id": f"fixture/{index}/{regime}", "expression_index": index,
                "pattern": pattern, "regime": regime, "status": "unmeasured",
                "parity": "not_run", "native_contract": {"operation": "count"},
            }
            for index, pattern in enumerate(("(?=a)", "", "a", "b", "c", "d"))
            for regime in REGIMES
        ]

    def test_all_statuses_retain_every_regime_and_native_contract(self):
        original = copy.deepcopy(self.cells)
        result = comparability.annotate_cells(self.cells, self.comparisons)
        self.assertIs(result, self.cells)
        self.assertEqual(len(result), 6 * 13)
        self.assertEqual([row["id"] for row in result], [row["id"] for row in original])
        for row, before in zip(result, original, strict=True):
            comparison = self.comparisons[row["expression_index"]]
            self.assertEqual(row["native_contract"], before["native_contract"])
            self.assertEqual(row["pattern"], before["pattern"])
            self.assertEqual(row["comparison_eligibility"], comparison["status"])
            self.assertEqual(row["comparison_reason"], comparison["reason"])
            self.assertTrue(row["regexity_correctness_required"])
            self.assertEqual(row["regexity_correctness_status"],
                             comparison["regexity_correctness_status"])
            self.assertEqual(
                row["status"], comparability.Status.UNSUPPORTED
                if comparison["status"] == comparability.Status.UNSUPPORTED else "unmeasured",
            )

    def test_unsupported_is_terminal_only_for_comparison_and_never_a_win(self):
        row = dict(self.cells[0], parity="matched", measured=True, win=True)
        comparability.annotate_cells([row], self.comparisons)
        self.assertEqual(row["status"], comparability.Status.UNSUPPORTED)
        self.assertEqual(row["parity"], "not_run")
        self.assertIs(row["measured"], False)
        self.assertIs(row["win"], False)
        self.assertTrue(row["regexity_correctness_required"])

    def test_measured_unsupported_comparison_is_a_hard_error(self):
        row = dict(self.cells[0], status="measured", parity="matched")
        with self.assertRaisesRegex(ValueError, "unsupported syntax.*measured"):
            comparability.annotate_cells([row], self.comparisons)

    def test_nonunsupported_existing_failures_are_not_reclassified_or_removed(self):
        for status in ("resource_timeout", "compile_failure", "semantic_failure", "tool_failure"):
            with self.subTest(status=status):
                row = dict(self.cells[13], status=status, reason="retained native failure")
                comparability.annotate_cells([row], self.comparisons)
                self.assertEqual(row["status"], status)
                self.assertEqual(row["reason"], "retained native failure")
                self.assertTrue(row["regexity_correctness_required"])

    def test_syntax_and_source_acceptance_do_not_claim_compiled_rust_or_parity(self):
        for index in (1, 5):
            with self.subTest(index=index):
                row = copy.deepcopy(self.cells[index * 13])
                comparability.annotate_cells([row], self.comparisons)
                self.assertEqual(row["status"], "unmeasured")
                self.assertEqual(row["parity"], "not_run")
                self.assertNotIn("compile_outcome", row)
                self.assertFalse(row.get("measured", False))
                self.assertFalse(row.get("win", False))

    def test_invalid_indexes_fail_closed_including_boolean_and_negative_indexes(self):
        for index in (-1, len(self.comparisons), True, False, None, "0", 0.0):
            with self.subTest(index=index):
                row = dict(self.cells[0], expression_index=index)
                with self.assertRaisesRegex(ValueError, "invalid expression index"):
                    comparability.annotate_cells([row], self.comparisons)

    def test_changed_pattern_at_valid_index_fails_closed(self):
        row = dict(self.cells[0], pattern="different source")
        with self.assertRaisesRegex(ValueError, "comparison pattern differs"):
            comparability.annotate_cells([row], self.comparisons)

    def test_empty_collection_is_preserved(self):
        cells = []
        self.assertIs(comparability.annotate_cells(cells, []), cells)

    def test_default_inventory_is_loaded_and_annotation_is_idempotent(self):
        with patch.object(comparability, "inventory", return_value=self.comparisons) as inventory:
            comparability.annotate_cells(self.cells)
            first = copy.deepcopy(self.cells)
            comparability.annotate_cells(self.cells)
        self.assertEqual(inventory.call_count, 2)
        self.assertEqual(self.cells, first)


class SyntaxBindingTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.expressions, cls.failures = comparability.syntax_inventory()
        cls.census = comparability.load(comparability.SYNTAX)

    def test_committed_census_retains_every_expression_and_exact_diagnostics(self):
        self.assertEqual(len(self.expressions), 16728)
        self.assertEqual(len(self.failures), 1417)
        self.assertEqual(len(self.expressions) * len(REGIMES), 217464)
        for index, failure in self.failures.items():
            self.assertEqual(failure["expression"], self.expressions[index]["expression"])
            self.assertTrue(failure["error"])

    def test_duplicate_missing_out_of_range_and_changed_diagnostics_fail_closed(self):
        for mutation in ("duplicate", "missing", "index", "expression", "diagnostic"):
            with self.subTest(mutation=mutation):
                census = copy.deepcopy(self.census)
                failures = census["failures"]
                if mutation == "duplicate":
                    failures.append(copy.deepcopy(failures[0]))
                elif mutation == "missing":
                    failures.pop()
                elif mutation == "index":
                    failures[0]["index"] = len(self.expressions)
                elif mutation == "expression":
                    failures[0]["expression"] = "different source"
                else:
                    failures[0]["error"] = "different diagnostic"
                with patch.object(comparability, "load", side_effect=[self.expressions, census]):
                    with self.assertRaises(ValueError):
                        comparability.syntax_inventory()

    def test_source_sha_mismatch_fails_before_loading_census(self):
        with (
            patch.object(comparability, "SOURCE_SHA", "0" * 64),
            patch.object(comparability, "load") as load,
        ):
            with self.assertRaisesRegex(ValueError, "different expression source"):
                comparability.syntax_inventory()
        load.assert_not_called()


class CollectorTests(unittest.TestCase):
    def setUp(self):
        self.expressions = [{"expression": ""}, {"expression": "a"}]
        self.args = argparse.Namespace(
            runner=HERE / "fixture-runner", output=HERE / "unused-test-census.json",
            timeout_seconds=1, native_budget_seconds=0,
        )

    def record(self, expression_index, **changes):
        return {
            "index": expression_index, "engine": "reference",
            "pattern": self.expressions[expression_index]["expression"],
            "status": "accepted", **changes,
        }

    def collect(self, records, returncode=0, error=None):
        result = subprocess.CompletedProcess(
            [], returncode, "\n".join(json.dumps(row) for row in records), "runner diagnostic",
        )
        with (
            patch.object(comparability, "syntax_inventory",
                         return_value=(self.expressions, {})),
            patch.object(comparability, "identity", side_effect=bound_identity),
            patch.object(Path, "exists", return_value=False),
            patch.object(comparability.subprocess, "run", return_value=result,
                         side_effect=error) as run,
            patch.object(comparability, "save") as save,
            patch("sys.stdout", new_callable=io.StringIO),
        ):
            comparability.collect(self.args)
        run.assert_called_once()
        return save.call_args.args[1]

    def test_zero_native_budget_keeps_all_reference_entries_and_native_gaps(self):
        report = self.collect([self.record(0), self.record(1)])
        self.assertEqual(len(report["expressions"]), 2)
        self.assertEqual(report["counts"]["reference"], {"accepted": 2})
        self.assertEqual(report["counts"]["regexity"], {"not_run": 2})
        self.assertEqual(report["compile_contract"]["measurements"], 0)
        self.assertEqual(report["compile_contract"]["parity"], "not_run")

    def test_invalid_duplicate_missing_and_source_mismatched_runner_records_fail(self):
        cases = [
            [self.record(0), self.record(0)],
            [self.record(0)],
            [self.record(0, index=2)],
            [self.record(0, pattern="changed")],
            [self.record(0, engine="regexity")],
            [self.record(0, status="unsupported")],
        ]
        for records in cases:
            with self.subTest(records=records):
                with self.assertRaises(ValueError):
                    self.collect(records)

    def test_process_failure_preserves_completed_entries_and_explicit_missing_gaps(self):
        report = self.collect([self.record(0)], returncode=1)
        self.assertEqual(report["expressions"][0]["reference"]["status"], "accepted")
        missing = report["expressions"][1]["reference"]
        self.assertEqual(missing["status"], "process_failure")
        self.assertEqual(missing["exit_code"], 1)
        self.assertEqual(missing["diagnostic"], "runner diagnostic")

    def test_timeout_preserves_partial_stdout_without_claiming_syntax_rejection(self):
        for output in (
            json.dumps(self.record(0)),
            json.dumps(self.record(0)).encode(),
        ):
            with self.subTest(output_type=type(output).__name__):
                report = self.collect(
                    [], error=subprocess.TimeoutExpired("fixture-runner", 1, output=output),
                )
                self.assertEqual(report["expressions"][0]["reference"]["status"], "accepted")
                missing = report["expressions"][1]["reference"]
                self.assertEqual(missing["status"], "timeout")
                self.assertEqual(missing["timeout_seconds"], 1)


if __name__ == "__main__":
    unittest.main()
