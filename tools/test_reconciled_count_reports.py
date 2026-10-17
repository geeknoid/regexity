"""Portable reconciliation contracts; synthetic profiles are not performance results."""

import copy
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "benches/performance_runs"))

import expression_comparability as comparison
import corpus_coverage_summary as summary
from test_corpus_summary_guards import PortableFixture


class ReconciledReportTests(PortableFixture):
    def setUp(self):
        super().setUp()
        self.enterContext(patch.object(comparison, "ROOT", self.root))
        self.row, self.payload = self.cell()
        self.report["inputs"] = copy.deepcopy(self.manifest["inputs"])
        self.row.update(
            measurement_commit=self.report["production_ref"],
            parity_evidence=[
                "CORPUS_PARITY Count regexity=1 reference=1", "CORPUS_SPANS matched=1",
            ],
            compile_outcome={
                "status": "compiled", "index": 0, "pattern": "a+", "operation": "Count",
                "native_compile": {"accepted": True},
                "reference_compile": {"accepted": True},
                "applicability": {"status": "applicable", "correctness_failure": False},
            },
        )
        for raw in self.row["raw_profiles"].values():
            before = raw["command"]
            raw["command"] = f"cmd: {self.root}/{self.row['measured_executable']}"
            data = self.payload[raw["profile"]].replace(before.encode(), raw["command"].encode())
            self.payload[raw["profile"]] = data
            raw["sha256"] = summary.sha(data)
            raw["header_sha256"] = summary.sha(data.split(b"fn=")[0])
        self.attest_invocation(self.row, self.payload)
        self.archive(self.row, self.payload)
        self.report["cells"] = [self.row]
        self.comparisons = [{
            "index": 0, "pattern_sha256": summary.sha(b"a+"),
            "status": comparison.Status.TOOL_FAILURE,
            "reason": "historical frontend timeout",
            "regexity_correctness_status": "compile_failure",
        }]
        self.report_path = self.root / "report.json"

    def reconcile(self, reports=None):
        paths = []
        for index, report in enumerate(reports or [self.report]):
            path = self.root / f"report-{index}.json"
            summary.save(path, report)
            paths.append(path)
        return comparison.reconciled_measurements(
            paths, self.manifest_path, self.comparisons, self.resources_path,
        )

    def test_valid_raw_archive_promotes_one_cell_with_immutable_report_identity(self):
        original = copy.deepcopy(self.report)
        result = self.reconcile()
        self.assertEqual(set(result["cells"]), {self.row["id"]})
        row = result["cells"][self.row["id"]]
        self.assertEqual(row["comparison_eligibility"], comparison.CONFIRMED)
        self.assertEqual(row["census_comparison"], self.comparisons[0])
        self.assertEqual(result["scope"]["production_ref"], self.report["production_ref"])
        self.assertEqual(result["reports"], [comparison.identity(self.root / "report-0.json")])
        self.assertEqual(summary.load(self.root / "report-0.json"), original)
        self.assertEqual(self.report, original)

    def test_no_measurement_paths_cannot_claim_measured_cells(self):
        result = comparison.reconciled_measurements(
            [], self.manifest_path, self.comparisons, self.resources_path,
        )
        self.assertEqual(result, {"cells": {}, "reports": [], "scope": None})

    def test_duplicate_identical_attempts_are_idempotent_not_extra_cells(self):
        result = self.reconcile([self.report, copy.deepcopy(self.report)])
        self.assertEqual(len(result["cells"]), 1)
        self.assertEqual(len(result["reports"]), 2)

    def test_conflicting_duplicate_attempts_do_not_silently_choose_a_winner(self):
        changed = copy.deepcopy(self.report)
        changed["cells"][0]["attempt_note"] = "conflicting record"
        with self.assertRaisesRegex(ValueError, "conflicting reconciled Count attempts"):
            self.reconcile([self.report, changed])

    def test_conflicting_duplicate_manifest_contracts_cannot_silently_choose_last(self):
        conflicting = dict(self.manifest["cells"][0], iterations=2)
        self.manifest["cells"].insert(0, conflicting)
        self.write_manifest()
        self.report["manifest_sha256"] = summary.sha(self.manifest_path.read_bytes())
        with self.assertRaisesRegex(ValueError, "duplicate|conflicting"):
            self.reconcile()

    def test_unmeasured_report_never_gets_promoted_from_present_old_counters(self):
        self.row.update(status="unmeasured", parity="not_run")
        result = self.reconcile()
        row = result["cells"][self.row["id"]]
        self.assertEqual(row["comparison_eligibility"], comparison.Status.TOOL_FAILURE)
        self.assertEqual(row["regexity_correctness_obligation"], "pending")

    def test_every_declared_cell_binding_is_checked_before_admission(self):
        original = copy.deepcopy(self.row)
        for field, value in (
            ("id", "unknown"), ("expression_index", 1), ("pattern", "b+"),
            ("pattern_sha256", "0" * 64), ("operation", "find"), ("dialect", ".NET"),
            ("regime", "other"), ("iterations", 2), ("input_sha256", "0" * 64),
            ("input_bytes", 4), ("input_recipe_ref", "other"),
        ):
            with self.subTest(field=field):
                self.row.clear()
                self.row.update(copy.deepcopy(original))
                self.row[field] = value
                with self.assertRaisesRegex(ValueError, "declared Count contract"):
                    self.reconcile()

    def test_missing_required_contract_fields_are_not_silent_defaults(self):
        original = copy.deepcopy(self.row)
        for field in ("operation", "dialect", "regime", "iterations", "input_recipe_ref"):
            with self.subTest(field=field):
                self.row.clear()
                self.row.update(copy.deepcopy(original))
                self.row.pop(field)
                with self.assertRaisesRegex(ValueError, "declared Count contract"):
                    self.reconcile()

    def test_raw_archive_is_required_even_when_all_recorded_metadata_matches(self):
        archive = self.root / self.row["durable_raw_archive"]["path"]
        archive.unlink()
        with self.assertRaises(FileNotFoundError):
            self.reconcile()

    def test_raw_archive_digest_tampering_is_rejected(self):
        archive = self.root / self.row["durable_raw_archive"]["path"]
        archive.write_bytes(archive.read_bytes() + b"tampered")
        with self.assertRaisesRegex(ValueError, "archive or executable digest"):
            self.reconcile()

    def test_forged_raw_scalar_cannot_be_admitted_by_metadata_alone(self):
        self.row["baseline_regexity_ir"] += 1
        self.row["raw_profiles"]["regexity"]["Ir"] += 1
        with self.assertRaises(ValueError):
            self.reconcile()

    def test_actual_ordered_span_log_mismatch_is_rejected(self):
        log = next(name for name in self.payload if name.endswith("/driver.log"))
        self.payload[log] = (
            b"CORPUS_PARITY Count regexity=1 reference=1\nCORPUS_SPANS matched=0\n"
        )
        self.attest_invocation(self.row, self.payload)
        self.archive(self.row, self.payload)
        with self.assertRaisesRegex(ValueError, "Count/span evidence differs|totals disagree"):
            self.reconcile()

    def test_changed_pinned_tools_fail_before_any_overlay_is_returned(self):
        self.report["tool_sha256"]["valgrind"]["sha256"] = "0" * 64
        with self.assertRaisesRegex(ValueError, "valgrind executable hash"):
            self.reconcile()

    def test_different_source_scopes_cannot_be_merged_into_one_current_report(self):
        changed = copy.deepcopy(self.report)
        changed["measurement"] = "a different measurement contract"
        with self.assertRaisesRegex(ValueError, "different measurement source/tool scopes"):
            self.reconcile([self.report, changed])

    def test_unknown_extra_controller_and_missing_required_driver_are_rejected(self):
        original = copy.deepcopy(self.report["driver_sha256"])
        for drivers in (
            dict(original, unknown="0" * 64),
            {key: value for key, value in original.items() if key != "corpus_batch_measure.py"},
        ):
            with self.subTest(drivers=drivers):
                self.report["driver_sha256"] = drivers
                with self.assertRaisesRegex(ValueError, "collector identity"):
                    self.reconcile()

    def test_partial_report_does_not_invent_missing_cell_measurements(self):
        self.manifest["cells"].append(dict(
            self.manifest["cells"][0], id="corpus/0/unmeasured/count", regime="unmeasured",
        ))
        self.write_manifest()
        self.report["manifest_sha256"] = summary.sha(self.manifest_path.read_bytes())
        result = self.reconcile()
        self.assertEqual(set(result["cells"]), {self.row["id"]})


if __name__ == "__main__":
    unittest.main()
