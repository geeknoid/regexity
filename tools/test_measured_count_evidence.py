"""Admission regressions using retained evidence, not fresh performance measurements."""

import copy
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "benches/performance_runs"))

import expression_comparability as comparison


REPORT = ROOT / "benches/performance_runs/sswork_expression_first8_warm.json.gz"
CONTROLLER = "benches/performance_runs/expression_comparability.py"
PINNED_CONTROLLER = "e993163d9a768e864aee1c6b7010da1ea43e9e31c6de3c1f5e1dac6e0b4eb9d1"
PREFIX = "family_candidate_"


class MeasuredCountEvidenceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.retained = comparison.load(REPORT)
        cls.census = comparison.inventory()

    def setUp(self):
        self.report = copy.deepcopy(self.retained)
        self.cell = next(
            row for row in self.report["cells"]
            if row["expression_index"] == 1 and row["regime"] == "empty"
        )
        self.build = self.report["builds"][self.cell["build_id"]]

    def reject(self):
        self.assertFalse(comparison.measured_count_evidence(self.cell, self.report))
        comparison.annotate_cells([self.cell], self.census, self.report)
        self.assertNotEqual(self.cell["comparison_eligibility"], comparison.CONFIRMED)
        self.assertTrue(self.cell["regexity_correctness_required"])

    def test_historical_timeout_is_superseded_only_by_bound_measured_count(self):
        self.assertEqual(self.census[1]["status"], comparison.Status.TOOL_FAILURE)
        self.assertTrue(comparison.measured_count_evidence(self.cell, self.report))
        original = copy.deepcopy(self.cell)
        comparison.annotate_cells([self.cell], self.census, self.report)
        self.assertEqual(self.cell["comparison_eligibility"], comparison.CONFIRMED)
        self.assertEqual(self.cell["regexity_correctness_status"],
                         "matched_for_measured_count_input")
        self.assertEqual(self.cell["census_comparison"], self.census[1])
        self.assertIn("this measured input only", self.cell["comparison_reason"])
        self.assertTrue(self.cell["regexity_correctness_required"])
        for field in ("compile_outcome", "build_id", "executable_attestation",
                      PREFIX + "raw_profiles", PREFIX + "regexity_ir",
                      PREFIX + "reference_ir", PREFIX + "reference_comparison"):
            self.assertEqual(self.cell[field], original[field])

    def test_complete_retained_scope_keeps_actual_loss_and_unsupported_gaps(self):
        before = copy.deepcopy(self.report["cells"])
        comparison.annotate_cells(self.report["cells"], self.census, self.report)
        confirmed = [row for row in self.report["cells"]
                     if row["comparison_eligibility"] == comparison.CONFIRMED]
        unsupported = [row for row in self.report["cells"]
                       if row["comparison_eligibility"] == comparison.Status.UNSUPPORTED]
        self.assertEqual((len(self.report["cells"]), len(confirmed), len(unsupported)),
                         (104, 26, 78))
        self.assertEqual(sum(row[PREFIX + "regexity_ir"] < row[PREFIX + "reference_ir"]
                             for row in confirmed), 25)
        self.assertEqual(sum(row[PREFIX + "regexity_ir"] > row[PREFIX + "reference_ir"]
                             for row in confirmed), 1)
        for row, old in zip(self.report["cells"], before):
            self.assertTrue(row["regexity_correctness_required"])
            self.assertEqual(row.get(PREFIX + "reference_comparison"),
                             old.get(PREFIX + "reference_comparison"))
            self.assertFalse(row.get("win", False))

    def test_report_is_required_even_when_cell_has_parity_and_counters(self):
        self.assertFalse(comparison.measured_count_evidence(self.cell, None))
        comparison.annotate_cells([self.cell], self.census)
        self.assertEqual(self.cell["comparison_eligibility"], comparison.Status.TOOL_FAILURE)

    def test_annotation_is_idempotent_and_does_not_rewrite_census(self):
        census = copy.deepcopy(self.census)
        comparison.annotate_cells([self.cell], self.census, self.report)
        once = copy.deepcopy(self.cell)
        comparison.annotate_cells([self.cell], self.census, self.report)
        self.assertEqual(self.cell, once)
        self.assertEqual(self.census, census)

    def test_unmeasured_and_compile_only_cells_cannot_borrow_neighbor_evidence(self):
        for status in ("unmeasured", "compile_failure", "resource_timeout"):
            with self.subTest(status=status):
                self.cell["status"] = status
                self.reject()

    def test_source_generation_acceptance_is_not_compilation(self):
        self.cell["compile_outcome"]["status"] = "source_generation_accepted"
        self.reject()

    def test_exact_compile_pattern_index_and_operation_are_required(self):
        for field, value in (("pattern", "different"), ("index", 0),
                             ("operation", "Find"), ("status", "not_run")):
            with self.subTest(field=field):
                old = self.cell["compile_outcome"][field]
                self.cell["compile_outcome"][field] = value
                self.reject()
                self.cell["compile_outcome"][field] = old

    def test_both_engines_must_have_explicit_true_acceptance(self):
        for engine in ("native_compile", "reference_compile"):
            for accepted in (False, None, 1, "true"):
                with self.subTest(engine=engine, accepted=accepted):
                    self.cell["compile_outcome"][engine]["accepted"] = accepted
                    self.reject()
            self.cell["compile_outcome"][engine]["accepted"] = True

    def test_correctness_failure_and_missing_applicability_are_not_admitted(self):
        for applicability in ({}, {"status": "applicable"},
                              {"status": "applicable", "correctness_failure": True},
                              {"status": "not_applicable", "correctness_failure": False}):
            with self.subTest(applicability=applicability):
                self.cell["compile_outcome"]["applicability"] = applicability
                self.reject()

    def test_other_operations_and_dialects_do_not_inherit_count_confirmation(self):
        for field, value in (("operation", "find"), ("operation", "captures"),
                             ("dialect", "DotNet")):
            with self.subTest(field=field, value=value):
                old = self.cell[field]
                self.cell[field] = value
                self.reject()
                self.cell[field] = old

    def test_missing_stage_unknown_stage_and_wrong_stage_never_use_candidate_data(self):
        for stage in ("baseline", "final", "unknown"):
            with self.subTest(stage=stage):
                self.report["stage"] = stage
                self.reject()
        self.report.pop("stage")
        self.reject()

    def test_candidate_stage_requires_its_own_status_parity_and_commit(self):
        for field, value in ((PREFIX + "status", "unmeasured"),
                             (PREFIX + "parity", "not_run"),
                             (PREFIX + "measurement_commit", "0" * 40),
                             ("parity", "not_run")):
            with self.subTest(field=field):
                old = self.cell[field]
                self.cell[field] = value
                self.reject()
                self.cell[field] = old

    def test_missing_source_reference_is_not_a_measurement_identity(self):
        self.report["production_ref"] = None
        self.cell[PREFIX + "measurement_commit"] = None
        self.reject()

    def test_count_and_span_oracles_must_both_be_unique_and_agree(self):
        count = "CORPUS_PARITY Count regexity=0 reference=0"
        span = "CORPUS_SPANS matched=0"
        for evidence in ([], [count], [span], [count, count, span], [count, span, span],
                         ["CORPUS_PARITY Count regexity=1 reference=0", span],
                         [count, "CORPUS_SPANS matched=1"],
                         ["CORPUS_PARITY Find regexity=0 reference=0", span],
                         ["CORPUS_PARITY Count matched=0", span],
                         [count, "CORPUS_SPANS matched=true"]):
            with self.subTest(evidence=evidence):
                self.cell[PREFIX + "parity_evidence"] = evidence
                self.reject()

    def test_generic_parity_cannot_replace_missing_stage_specific_parity(self):
        self.cell.pop(PREFIX + "parity_evidence")
        self.reject()

    def test_empty_input_and_zero_matches_are_valid_with_positive_native_ir(self):
        self.assertEqual(self.cell["input_bytes"], 0)
        self.assertIn("CORPUS_PARITY Count regexity=0 reference=0",
                      self.cell[PREFIX + "parity_evidence"])
        self.assertTrue(comparison.measured_count_evidence(self.cell, self.report))

    def test_missing_or_unknown_build_id_is_not_compilation_proof(self):
        self.cell["build_id"] = "0" * 64
        self.reject()
        self.cell.pop("build_id")
        self.reject()

    def test_build_sources_drivers_tools_and_indexes_are_bound(self):
        for field in ("sources", "drivers", "tools", "indexes"):
            with self.subTest(field=field):
                old = self.build["identity"][field]
                self.build["identity"][field] = [] if field == "indexes" else {}
                self.reject()
                self.build["identity"][field] = old

    def test_report_source_tool_driver_and_fingerprint_changes_are_rejected(self):
        for field, value in (("source_sha256", {}), ("tool_sha256", {}),
                             ("driver_sha256", {}), ("production_fingerprint", "0" * 64)):
            with self.subTest(field=field):
                old = self.report[field]
                self.report[field] = value
                self.reject()
                self.report[field] = old

    def test_build_indexes_must_cover_the_exact_expression(self):
        self.cell["build_indexes"] = [0]
        self.reject()

    def test_changed_environment_and_exact_cargo_command_are_rejected(self):
        for field, value in (("environment", {}),
                             ("build", ["cargo", "bench", "--no-run"])):
            with self.subTest(field=field):
                old = self.build["identity"][field]
                self.build["identity"][field] = value
                self.reject()
                self.build["identity"][field] = old
        self.report["environment"]["RUSTFLAGS"] = "-C opt-level=0"
        self.reject()

    def test_wrong_raw_engine_path_is_not_a_valid_paired_profile(self):
        for engine in ("regexity", "reference"):
            raw = self.cell[PREFIX + "raw_profiles"][engine]
            old = raw["profile"]
            raw["profile"] = "target/wrong/callgrind.out"
            self.reject()
            raw["profile"] = old

    def test_confirmation_scope_is_historical_not_current_checkout_or_all_operations(self):
        comparison.annotate_cells([self.cell], self.census, self.report)
        scope = self.cell["comparison_measurement_scope"]
        self.assertEqual(scope["production_ref"], self.report["production_ref"])
        self.assertEqual(scope["production_fingerprint"], self.report["production_fingerprint"])
        self.assertEqual(scope["stage"], "candidate")
        self.assertEqual(scope["build_id"], self.cell["build_id"])
        self.assertEqual(scope["input_sha256"], self.cell["input_sha256"])
        self.assertIn("not current-checkout certification", scope["qualification"])
        self.assertEqual(self.cell["regexity_correctness_obligation"],
                         "satisfied_for_measured_count_input")
        self.cell["status"] = "unmeasured"
        comparison.annotate_cells([self.cell], self.census, self.report)
        self.assertNotIn("comparison_measurement_scope", self.cell)
        self.assertEqual(self.cell["regexity_correctness_obligation"], "pending")

    def test_elf_and_generated_source_hashes_cannot_be_changed(self):
        for field in ("elf_sha256", "generated_source_sha256"):
            with self.subTest(field=field):
                old = self.build[field]
                self.build[field] = "0" * 64
                self.reject()
                self.build[field] = old
        self.cell["executable_sha256"] = "0" * 64
        self.reject()

    def test_executable_requires_unchanged_read_only_before_and_after_attestation(self):
        for when in ("before", "after"):
            for field, value in (("sha256", "0" * 64), ("mode", "0o755")):
                with self.subTest(when=when, field=field):
                    old = self.cell["executable_attestation"][when][field]
                    self.cell["executable_attestation"][when][field] = value
                    self.reject()
                    self.cell["executable_attestation"][when][field] = old

    def test_input_recipe_hash_size_and_bytes_are_bound(self):
        for field, value in (("input_recipe_ref", "missing"), ("input_sha256", "0" * 64),
                             ("input_bytes", 1)):
            with self.subTest(field=field):
                old = self.cell[field]
                self.cell[field] = value
                self.reject()
                self.cell[field] = old
        self.report["inputs"][self.cell["input_recipe_ref"]] = {"kind": "text", "text": "x"}
        self.reject()

    def test_raw_profiles_require_exactly_both_engine_names(self):
        original = copy.deepcopy(self.cell[PREFIX + "raw_profiles"])
        for engine in ("regexity", "reference"):
            with self.subTest(missing=engine):
                self.cell[PREFIX + "raw_profiles"] = copy.deepcopy(original)
                self.cell[PREFIX + "raw_profiles"].pop(engine)
                self.reject()
        self.cell[PREFIX + "raw_profiles"] = dict(original, third={})
        self.reject()

    def test_each_native_ir_must_be_a_positive_integer_equal_to_raw_ir(self):
        for engine in ("regexity", "reference"):
            key = PREFIX + ("regexity_ir" if engine == "regexity" else "reference_ir")
            scalar = self.cell[key]
            raw = self.cell[PREFIX + "raw_profiles"][engine]
            original = raw["Ir"]
            for value in (None, 0, -1, True, False, 1.5, "7"):
                with self.subTest(engine=engine, value=value):
                    self.cell[key] = raw["Ir"] = value
                    self.reject()
            self.cell[key], raw["Ir"] = scalar, original + 1
            self.reject()
            raw["Ir"] = original

    def test_raw_profile_hash_header_executable_and_attestation_are_required(self):
        for engine in ("regexity", "reference"):
            raw = self.cell[PREFIX + "raw_profiles"][engine]
            for field, value in (("sha256", ""), ("header_sha256", "not-a-hash"),
                                 ("command", "cmd: /wrong/executable --bench"),
                                 ("executable_attestation", {})):
                with self.subTest(engine=engine, field=field):
                    old = raw[field]
                    raw[field] = value
                    self.reject()
                    raw[field] = old

    def test_unrelated_unmeasured_regime_keeps_historical_pending_obligation(self):
        neighbor = copy.deepcopy(self.cell)
        neighbor.update(id="all-expressions/1/not-measured/count", regime="not-measured",
                        status="unmeasured", parity="not_run")
        comparison.annotate_cells([self.cell, neighbor], self.census, self.report)
        self.assertEqual(self.cell["comparison_eligibility"], comparison.CONFIRMED)
        self.assertEqual(neighbor["comparison_eligibility"], comparison.Status.TOOL_FAILURE)
        self.assertTrue(neighbor["regexity_correctness_required"])

    def test_unsupported_reference_cannot_be_laundered_into_a_measured_win(self):
        census = copy.deepcopy(self.census)
        census[1]["status"] = comparison.Status.UNSUPPORTED
        with self.assertRaisesRegex(ValueError, "unsupported syntax.*measured"):
            comparison.annotate_cells([self.cell], census, self.report)


class HistoricalControllerBindingTests(unittest.TestCase):
    def setUp(self):
        self.expressions = [{"expression": "a"}]
        self.current = lambda path: {
            "path": str(path.relative_to(comparison.ROOT)), "sha256": "a" * 64,
        }
        self.report = {
            "corpus": self.current(comparison.ROOT / "expressions.json"),
            "sources": [{"path": CONTROLLER, "sha256": PINNED_CONTROLLER}],
            "expressions": [{
                "index": 0, "pattern_sha256": comparison.sha(b"a"),
                "reference": {"status": "accepted"}, "regexity": {"status": "timeout"},
            }],
        }

    def inventory(self):
        with (
            patch.object(comparison, "syntax_inventory", return_value=(self.expressions, {})),
            patch.object(comparison, "load", return_value=self.report),
            patch.object(comparison, "identity", side_effect=self.current),
        ):
            return comparison.inventory(REPORT)

    def test_exact_pinned_controller_is_the_only_approved_historical_exception(self):
        rows = self.inventory()
        self.assertEqual(rows[0]["status"], comparison.Status.TOOL_FAILURE)
        self.assertEqual(rows[0]["census_provenance"]["scope"], "historical_frontend_census")
        self.assertFalse(rows[0]["measured"])
        self.assertFalse(rows[0]["win"])

    def test_unknown_empty_missing_and_changed_controller_hashes_are_rejected(self):
        for digest in ("", "0" * 64, "unknown", None):
            with self.subTest(digest=digest):
                self.report["sources"][0]["sha256"] = digest
                with self.assertRaisesRegex(ValueError, "source changed"):
                    self.inventory()

    def test_exception_hash_cannot_be_reused_for_any_other_source_path(self):
        for path in ("crates/regexity/src/lib.rs", "tools/corpus-instructions/build.rs",
                     "benches/performance_runs/corpus_batch_measure.py"):
            with self.subTest(path=path):
                self.report["sources"] = [{"path": path, "sha256": PINNED_CONTROLLER}]
                with self.assertRaisesRegex(ValueError, "source changed"):
                    self.inventory()

    def test_pinned_controller_does_not_hide_another_changed_production_source(self):
        self.report["sources"].append({
            "path": "crates/regexity/src/lib.rs", "sha256": "0" * 64,
        })
        with self.assertRaisesRegex(ValueError, "source changed"):
            self.inventory()

    def test_pinned_controller_does_not_hide_changed_expression_bytes(self):
        self.report["corpus"]["sha256"] = "0" * 64
        with self.assertRaisesRegex(ValueError, "corpus identity differs"):
            self.inventory()


if __name__ == "__main__":
    unittest.main()
