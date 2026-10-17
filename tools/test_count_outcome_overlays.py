"""Downstream accounting tests; the independently tested archive boundary is mocked."""

import copy
import io
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
HERE = ROOT / "benches/performance_runs"
sys.path.insert(0, str(HERE))

import coverage_ledger as ledger
import expression_comparability as comparison
import expression_dispatch as dispatch
from all_expression_instructions import REGIMES
from test_expression_comparability import bound_identity
import test_expression_dispatch as dispatch_tests


class OutcomeOverlayTests(unittest.TestCase):
    def setUp(self):
        fixture = dispatch_tests.DispatchTests(
            "test_summary_retains_source_bindings_and_human_authorization"
        )
        fixture.setUp()
        self.dispatch_report = fixture.report
        self.expressions = fixture.expressions
        self.comparisons = fixture.comparisons
        for record in self.comparisons:
            record.update(reason="historical compiler evidence",
                          regexity_correctness_status="compile_evidence_pending")
        self.cells = [
            {
                "id": f"corpus/{index}/{regime}/count", "expression_index": index,
                "pattern": row["expression"],
                "pattern_sha256": comparison.sha(row["expression"].encode()),
                "operation": "count", "regime": regime, "dialect": "Rust",
                "input_sha256": "b" * 64, "input_bytes": 0,
                "input_recipe_ref": f"fixture/{regime}", "iterations": 1,
            }
            for index, row in enumerate(self.expressions) for regime in REGIMES
        ]
        self.contract = {
            "corpus": bound_identity(ROOT / "expressions.json"),
            "regimes": list(REGIMES), "cells": self.cells,
        }
        self.measured = copy.deepcopy(next(
            row for row in self.cells if row["expression_index"] == 4
        ))
        self.measured.update(
            status="measured", comparison_eligibility=comparison.CONFIRMED,
            comparison_reason="Count oracle confirmed for recorded input",
            regexity_correctness_status="matched_for_measured_count_input",
            regexity_correctness_obligation="satisfied_for_measured_count_input",
            census_comparison=copy.deepcopy(self.comparisons[4]),
            comparison_metadata_revision="source-bound-measured-count-v1",
            comparison_measurement_scope={
                "production_ref": "a" * 40, "stage": "candidate",
                "qualification": "Recorded source/input only; not current-checkout certification",
            },
            family_candidate_regexity_ir=7, family_candidate_reference_ir=11,
        )
        self.overlay = {
            "cells": {self.measured["id"]: self.measured},
            "reports": [{"path": "fixture-report.json", "sha256": "c" * 64}],
            "scope": {"production_ref": "a" * 40, "stage": "candidate"},
        }
        self.paths = [HERE / "fixture-report.json"]
        self.resources = HERE / "fixture-resources.json"

    def dispatch_update(self, paths=None, error=None):
        with (
            patch.object(dispatch, "load", return_value=self.dispatch_report),
            patch.object(dispatch, "syntax_inventory", return_value=(self.expressions, {})),
            patch.object(dispatch, "inventory", return_value=self.comparisons),
            patch.object(dispatch, "identity", side_effect=bound_identity),
            patch.object(dispatch, "reconciled_measurements",
                         return_value=self.overlay, side_effect=error) as reconcile,
            patch.object(dispatch, "save") as save,
        ):
            try:
                counts = dispatch.update(
                    HERE / "unused-dispatch.json", self.paths if paths is None else paths,
                    self.resources,
                )
            except ValueError:
                save.assert_not_called()
                raise
        return counts, save.call_args.args[1], reconcile

    def ledger_inventory(self, paths=None, error=None, census=None):
        with (
            patch.object(ledger, "load",
                         side_effect=[self.contract, self.expressions, {"cells": [], "sources": {}}]),
            patch.object(ledger, "expression_inventory", return_value=self.comparisons),
            patch.object(ledger, "identity", side_effect=bound_identity),
            patch.object(ledger, "production_fingerprint", return_value="current-fingerprint"),
            patch.object(ledger, "command", return_value="current-head"),
            patch("canonical_inventory.register_current_p12"),
            patch("canonical_inventory.register_current_operation_calibrations"),
            patch.object(ledger, "reconciled_measurements",
                         return_value=self.overlay, side_effect=error) as reconcile,
            patch.object(ledger, "save") as save,
            patch("sys.stdout", new_callable=io.StringIO),
        ):
            try:
                ledger.inventory(
                    HERE / "unused-ledger.json", self.paths if paths is None else paths,
                    self.resources, census,
                )
            except ValueError:
                save.assert_not_called()
                raise
        return save.call_args.args[1], reconcile

    def test_dispatch_moves_one_cell_not_all_regimes_or_whole_expression(self):
        census = copy.deepcopy(self.comparisons)
        counts, report, reconcile = self.dispatch_update()
        self.assertEqual(counts[comparison.CONFIRMED], 1)
        self.assertEqual(counts[comparison.Status.TOOL_FAILURE], len(REGIMES) - 1)
        self.assertEqual(sum(counts.values()), 78)
        self.assertEqual(report["confirmed_comparable_by_operation_oracle"], 1)
        self.assertEqual(report["regexity_correctness_required_cells"], 78)
        self.assertEqual(report["regexity_correctness_pending_cells"], 77)
        self.assertEqual(report["expression_comparison_statuses"][comparison.Status.TOOL_FAILURE], 1)
        self.assertEqual(report["measurement_reports"], self.overlay["reports"])
        self.assertEqual(report["measurement_scope"], self.overlay["scope"])
        self.assertEqual(self.comparisons, census)
        reconcile.assert_called_once_with(
            self.paths, dispatch.DISPATCH.parent / "sswork_all_expression_contracts.json.gz",
            self.comparisons, self.resources,
        )

    def test_dispatch_updates_only_the_hash_owned_partition(self):
        _, report, _ = self.dispatch_update()
        digest = int(self.measured["pattern_sha256"], 16)
        expected = digest % 3, (digest // 3) % 64
        changed = [row for row in report["partitions"] if row["measured_pairs"]]
        self.assertEqual(len(changed), 1)
        row = changed[0]
        self.assertEqual((row["shard_index"], row["partition_index"]), expected)
        self.assertEqual(row["confirmed_comparable_by_operation_oracle"], 1)
        self.assertEqual(sum(part["measured_pairs"] for part in report["partitions"]), 1)
        self.assertEqual(sum(part["jobs_requiring_compile_or_measurement"]
                             for part in report["partitions"]), 64)

    def test_dispatch_repeated_overlay_does_not_double_count_measurements(self):
        first, _, _ = self.dispatch_update()
        second, _, _ = self.dispatch_update()
        self.assertEqual(first, second)
        self.assertEqual(second[comparison.CONFIRMED], 1)

    def test_dispatch_removing_explicit_reports_clears_stale_observed_outcomes(self):
        _, measured, _ = self.dispatch_update()
        self.assertEqual(measured["observed_count_outcomes"], {"measured": 1})
        counts, pending, _ = self.dispatch_update(paths=[])
        self.assertNotIn(comparison.CONFIRMED, counts)
        self.assertEqual(pending.get("observed_count_outcomes", {}), {})
        self.assertEqual(pending["measurement_reports"], [])
        self.assertIsNone(pending["measurement_scope"])
        self.assertEqual(pending["confirmed_comparable_by_operation_oracle"], 0)
        self.assertEqual(pending["regexity_correctness_pending_cells"], 78)
        self.assertEqual(sum(row["measured_pairs"] for row in pending["partitions"]), 0)
        self.assertEqual(sum(row["confirmed_comparable_by_operation_oracle"]
                             for row in pending["partitions"]), 0)
        self.assertEqual(sum(row["jobs_requiring_compile_or_measurement"]
                             for row in pending["partitions"]), 65)

    def test_unmeasured_attempt_does_not_decrement_dispatch_jobs(self):
        self.measured.update(
            status="resource_timeout",
            comparison_eligibility=comparison.Status.TOOL_FAILURE,
            regexity_correctness_obligation="pending",
        )
        counts, report, _ = self.dispatch_update()
        self.assertNotIn(comparison.CONFIRMED, counts)
        self.assertEqual(report["confirmed_comparable_by_operation_oracle"], 0)
        self.assertEqual(report["observed_count_outcomes"], {"resource_timeout": 1})
        self.assertEqual(sum(part["jobs_requiring_compile_or_measurement"]
                             for part in report["partitions"]), 65)

    def test_no_explicit_reports_remains_pending_without_loading_any_evidence(self):
        counts, report, reconcile = self.dispatch_update(paths=[])
        self.assertNotIn(comparison.CONFIRMED, counts)
        self.assertEqual(report["measurement_reports"], [])
        self.assertIsNone(report["measurement_scope"])
        self.assertEqual(report["regexity_correctness_pending_cells"], 78)
        reconcile.assert_not_called()
        result, reconcile = self.ledger_inventory(paths=[])
        self.assertEqual(result["summary"]["measured"], 0)
        self.assertEqual(result["summary"]["regexity_correctness_pending_cells"], 78)
        reconcile.assert_not_called()

    def test_explicit_missing_census_cannot_publish_a_pending_success_ledger(self):
        path = HERE / ".missing-count-test-census.json"
        self.assertFalse(path.exists())
        with self.assertRaisesRegex(ValueError, "census.*existing|existing.*census"):
            self.ledger_inventory(paths=[], census=path)

    def test_ledger_loss_and_tie_remain_measured_but_never_strict_wins(self):
        for ours, reference in ((21133, 4683), (12, 11), (11, 11), (2 ** 128, 2 ** 128)):
            with self.subTest(ours=ours, reference=reference):
                self.measured.update(
                    family_candidate_regexity_ir=ours, family_candidate_reference_ir=reference,
                )
                report, _ = self.ledger_inventory()
                self.assertEqual(report["summary"]["measured"], 1)
                self.assertEqual(report["summary"]["strict_wins"], 0)
                self.assertEqual(report["summary"]["losses_including_ties"], 1)
                row = next(row for row in report["cells"] if row["id"] == self.measured["id"])
                self.assertTrue(row["measured"])
                self.assertFalse(row["win"])
                self.assertEqual(row["applicability"], comparison.CONFIRMED)

    def test_ledger_win_is_per_input_and_preserves_native_and_unsupported_gaps(self):
        report, reconcile = self.ledger_inventory()
        self.assertEqual(report["summary"]["measured"], 1)
        self.assertEqual(report["summary"]["strict_wins"], 1)
        self.assertEqual(report["summary"]["unmeasured_records"], 77)
        self.assertEqual(report["summary"]["unsupported_comparison_cells"], 13)
        self.assertEqual(report["summary"]["regexity_correctness_required_cells"], 78)
        self.assertEqual(report["summary"]["regexity_correctness_pending_cells"], 77)
        self.assertEqual(report["summary"]["cold_measured"], 0)
        self.assertEqual(report["production_ref"], "current-head")
        self.assertEqual(report["measurement_scope"], self.overlay["scope"])
        self.assertEqual(report["expression_compile_evidence"], self.comparisons)
        related = [row for row in report["cells"] if row["expression_index"] == 4]
        self.assertEqual(sum(row["measured"] for row in related), 1)
        self.assertTrue(all(row["regexity_correctness_required"] for row in related))
        reconcile.assert_called_once_with(
            self.paths, ledger.CORPUS, self.comparisons, self.resources,
        )

    def test_ledger_retains_unmeasured_compile_failure_instead_of_creating_a_win(self):
        self.measured.update(
            status="compile_failure", comparison_eligibility=comparison.Status.TOOL_FAILURE,
            regexity_correctness_obligation="pending",
        )
        report, _ = self.ledger_inventory()
        self.assertEqual(report["summary"]["measured"], 0)
        self.assertEqual(report["summary"]["strict_wins"], 0)
        self.assertEqual(report["summary"]["regexity_correctness_pending_cells"], 78)
        row = next(row for row in report["cells"] if row["id"] == self.measured["id"])
        self.assertEqual(row["status"], "compile_failure")
        self.assertFalse(row["measured"])
        self.assertFalse(row["win"])

    def test_verifier_failure_propagates_without_publishing_a_successful_overlay(self):
        for invoke in (self.dispatch_update, self.ledger_inventory):
            with self.subTest(invoke=invoke.__name__):
                with self.assertRaisesRegex(ValueError, "source scope differs"):
                    invoke(error=ValueError("source scope differs"))


class CompleteDispatchInventoryTests(unittest.TestCase):
    def test_full_inventory_keeps_all_contracts_pending_without_explicit_measurements(self):
        report = comparison.load(dispatch.DISPATCH)
        original_file_digest = comparison.sha(dispatch.DISPATCH.read_bytes())
        with patch.object(dispatch, "load", return_value=report), patch.object(dispatch, "save") as save:
            counts = dispatch.update(dispatch.DISPATCH)
        updated = save.call_args.args[1]
        self.assertEqual(updated["declared_count_cells"], 217464)
        self.assertEqual(sum(counts.values()), 217464)
        self.assertEqual(updated["regexity_correctness_required_cells"], 217464)
        self.assertEqual(updated["regexity_correctness_pending_cells"], 217464)
        self.assertEqual(updated["confirmed_comparable_by_operation_oracle"], 0)
        self.assertEqual(sum(row["declared_cells"] for row in updated["partitions"]), 217464)
        self.assertEqual(sum(row["measured_pairs"] for row in updated["partitions"]), 0)
        self.assertEqual(updated["measurement_reports"], [])
        self.assertIsNone(updated["measurement_scope"])
        self.assertEqual(updated["observed_count_outcomes"], {})
        self.assertEqual(comparison.sha(dispatch.DISPATCH.read_bytes()), original_file_digest)


if __name__ == "__main__":
    unittest.main()
