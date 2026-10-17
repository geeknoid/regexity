"""Admission regressions using retained evidence, not fresh performance measurements."""

import copy
import json
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "benches/performance_runs"))

import expression_comparability as comparison
import corpus_coverage_summary as summary
from test_corpus_summary_guards import PortableFixture, oracle_log


REPORT = ROOT / "benches/performance_runs/sswork_expression_first8_warm.json.gz"
CONTROLLER = "benches/performance_runs/expression_comparability.py"
PINNED_CONTROLLER = "e993163d9a768e864aee1c6b7010da1ea43e9e31c6de3c1f5e1dac6e0b4eb9d1"
PREFIX = "family_candidate_"


class MeasuredCountEvidenceTests(PortableFixture):
    @classmethod
    def setUpClass(cls):
        cls.retained = comparison.load(REPORT)
        cls.historical_census = comparison.inventory()

    def setUp(self):
        super().setUp()
        self.enterContext(patch.object(comparison, "ROOT", self.root))
        self.cell, self.payload = self.cell(index=1, ours=66, reference=172)
        home = Path(self.cell["measured_profile_directory"]).parent
        self.manifest["inputs"]["tiny"] = {"kind": "text", "text": ""}
        self.payload[str(home / "haystack.txt")] = b""
        self.payload[str(home / "driver.log")] = oracle_log(0)
        self.cell.update(
            input_sha256=comparison.sha(b""), input_bytes=0,
            measurement_commit=self.report["production_ref"],
            parity_evidence=[
                "CORPUS_PARITY Count regexity=0 reference=0", "CORPUS_SPANS matched=0",
            ],
            compile_outcome={
                "status": "compiled", "index": 1, "pattern": "b+", "operation": "Count",
                "native_compile": {"accepted": True}, "reference_compile": {"accepted": True},
                "applicability": {"status": "applicable", "correctness_failure": False},
            },
        )
        self.build = self.report["builds"][self.cell["build_id"]]
        self.build["identity"]["indexes"] = self.cell["build_indexes"] = [0, 1]
        self.build["identity"]["environment"]["CORPUS_INDEXES"] = "0,1"
        self.bind_build(self.cell, self.build)
        self.report.update(stage="candidate",
                           expected_source_fingerprint=self.report["production_fingerprint"])
        for field in ("status", "parity", "measurement_commit", "parity_evidence", "raw_profiles"):
            self.cell[PREFIX + field] = copy.deepcopy(self.cell[field])
        self.cell.update(family_candidate_regexity_ir=66, family_candidate_reference_ir=172,
                         family_candidate_reference_comparison="WIN")
        self.report["inputs"] = copy.deepcopy(self.manifest["inputs"])
        self.census = copy.deepcopy(self.historical_census[:2])
        for index, record in enumerate(self.census):
            record["pattern_sha256"] = comparison.sha(f"{chr(97 + index)}+".encode())
        self.attest_invocation(self.cell, self.payload)
        self.archive(self.cell, self.payload)
        self.report["cells"] = [self.cell]
        self.assertTrue(comparison.measured_count_evidence(self.cell, self.report))

    def reject(self):
        try:
            admitted = comparison.measured_count_evidence(self.cell, self.report)
        except ValueError:
            with self.assertRaises(ValueError):
                comparison.annotate_cells([self.cell], self.census, self.report)
            return
        self.assertFalse(admitted)
        comparison.annotate_cells([self.cell], self.census, self.report)
        self.assertNotEqual(self.cell["comparison_eligibility"], comparison.CONFIRMED)
        self.assertTrue(self.cell["regexity_correctness_required"])

    def reject_portable(self, message=None):
        for verify in (
            lambda: comparison.measured_count_evidence(self.cell, self.report),
            lambda: summary.verify_cell(self.cell, self.report, self.report),
        ):
            with self.subTest(boundary=verify):
                with self.assertRaisesRegex(ValueError, message or "."):
                    verify()

    def rewrite_invocation(self, invocation):
        path = self.cell["runtime_invocation"]["path"]
        self.payload[path] = json.dumps(invocation, sort_keys=True).encode()
        self.cell["runtime_invocation"]["sha256"] = comparison.sha(self.payload[path])
        self.archive(self.cell, self.payload)

    def reject_both_boundaries(self):
        with self.subTest(boundary="metadata admission"):
            try:
                admitted = comparison.measured_count_evidence(self.cell, self.report)
            except ValueError:
                pass
            else:
                self.assertFalse(admitted)
        with self.subTest(boundary="portable archive"):
            with self.assertRaises(ValueError):
                summary.verify_cell(self.cell, self.report, self.report)

    def rebind_raw_command(self, engine, arguments):
        raw = self.cell[PREFIX + "raw_profiles"][engine]
        previous = raw["command"]
        command = "cmd: " + " ".join([str(self.root / self.cell["measured_executable"]), *arguments])
        data = self.payload[raw["profile"]].replace(previous.encode(), command.encode())
        self.payload[raw["profile"]] = data
        raw.update(command=command, sha256=comparison.sha(data),
                   header_sha256=comparison.sha(data.split(b"fn=")[0]))
        self.cell["raw_profiles"][engine] = copy.deepcopy(raw)
        self.attest_invocation(self.cell, self.payload)
        self.archive(self.cell, self.payload)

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
        report = copy.deepcopy(self.retained)
        before = copy.deepcopy(report["cells"])
        comparison.annotate_cells(report["cells"], self.historical_census, report)
        confirmed = [row for row in report["cells"]
                     if row["comparison_eligibility"] == comparison.CONFIRMED]
        unsupported = [row for row in report["cells"]
                       if row["comparison_eligibility"] == comparison.Status.UNSUPPORTED]
        self.assertEqual((len(report["cells"]), len(confirmed), len(unsupported)),
                         (104, 0, 78))
        measured = [row for row in report["cells"] if row["status"] == "measured"]
        self.assertEqual(len(measured), 26)
        self.assertEqual(sum(row[PREFIX + "regexity_ir"] < row[PREFIX + "reference_ir"]
                             for row in measured), 25)
        self.assertEqual(sum(row[PREFIX + "regexity_ir"] > row[PREFIX + "reference_ir"]
                             for row in measured), 1)
        loss = next(row for row in measured
                    if row[PREFIX + "regexity_ir"] > row[PREFIX + "reference_ir"])
        self.assertEqual((loss[PREFIX + "regexity_ir"], loss[PREFIX + "reference_ir"]),
                         (21133, 4683))
        for row, old in zip(report["cells"], before):
            self.assertTrue(row["regexity_correctness_required"])
            self.assertEqual(row.get(PREFIX + "reference_comparison"),
                             old.get(PREFIX + "reference_comparison"))
            self.assertFalse(row.get("win", False))
            self.assertEqual(row["regexity_correctness_obligation"], "pending")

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
        self.report["stage"] = "baseline"
        self.reject_portable("stage")
        for stage in ("final", "unknown"):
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

    def test_nested_historical_census_snapshots_are_isolated_between_regimes(self):
        neighbor = copy.deepcopy(self.cell)
        neighbor.update(id="corpus/1/other/count", regime="other", status="unmeasured")
        original = copy.deepcopy(self.census)
        comparison.annotate_cells([self.cell, neighbor], self.census, self.report)
        snapshot = self.cell["census_comparison"]
        snapshot["regexity_compile"]["status"] = "changed"
        snapshot["reference_compile"]["status"] = "changed"
        snapshot["census_provenance"]["corpus"]["sha256"] = "0" * 64
        self.assertEqual(self.census, original)
        self.assertEqual(neighbor["census_comparison"], original[1])

    def test_legacy_real_archive_cannot_be_promoted_or_portably_verified(self):
        row = next(row for row in self.retained["cells"] if row["status"] == "measured")
        self.assertNotIn("runtime_invocation", row)
        self.assertFalse(comparison.measured_count_evidence(row, self.retained))
        with self.assertRaisesRegex(ValueError, "legacy.*invocation"):
            summary.verify_cell(row, self.retained, self.retained)

    def test_real_same_batch_empty_archive_transplant_is_not_a_modern_certificate(self):
        original = next(row for row in self.retained["cells"]
                        if row["expression_index"] == 0 and row["regime"] == "empty")
        contract = next(row for row in self.retained["cells"]
                        if row["expression_index"] == 1 and row["regime"] == "empty")
        transplanted = copy.deepcopy(original)
        transplanted.update({key: contract[key] for key in comparison.CONTRACT_KEYS})
        transplanted["compile_outcome"] = copy.deepcopy(contract["compile_outcome"])
        self.assertEqual(original["input_sha256"], contract["input_sha256"])
        self.assertEqual(original["build_id"], contract["build_id"])
        self.assertEqual((original[PREFIX + "regexity_ir"], contract[PREFIX + "regexity_ir"]),
                         (122, 66))
        self.assertFalse(comparison.measured_count_evidence(transplanted, self.retained))
        with self.assertRaisesRegex(ValueError, "legacy.*invocation"):
            summary.verify_cell(transplanted, self.retained, self.retained)

    def test_same_batch_same_input_cannot_transplant_another_expression(self):
        self.cell.update(
            id="corpus/0/tiny/count", expression_index=0, pattern="a+",
            pattern_sha256=comparison.sha(b"a+"),
        )
        self.cell["compile_outcome"].update(index=0, pattern="a+")
        self.assertIn(0, self.cell["build_indexes"])
        self.reject_portable("exact cell identity")

    def test_same_input_bytes_do_not_allow_cross_regime_or_recipe_relabeling(self):
        original = copy.deepcopy(self.cell)
        for fields in (
            {"id": "corpus/1/other/count", "regime": "other"},
            {"input_recipe_ref": "same-bytes"},
        ):
            with self.subTest(fields=fields):
                self.cell.clear()
                self.cell.update(copy.deepcopy(original))
                self.report["inputs"]["same-bytes"] = {"kind": "text", "text": ""}
                self.cell.update(fields)
                self.reject_portable()

    def test_changed_input_cannot_borrow_empty_input_raw_evidence(self):
        self.report["inputs"]["tiny"] = {"kind": "text", "text": "prose"}
        self.cell.update(input_sha256=comparison.sha(b"prose"), input_bytes=5)
        self.reject_portable("runtime invocation")

    def test_relocated_measurement_cannot_hide_expression_transplant(self):
        old_home = Path(self.cell["measured_profile_directory"]).parent
        self.cell.update(id="corpus/0/tiny/count", expression_index=0, pattern="a+",
                         pattern_sha256=comparison.sha(b"a+"))
        self.cell["compile_outcome"].update(index=0, pattern="a+")
        new_home = old_home.parent / comparison.sha(self.cell["id"].encode())
        self.cell["measured_profile_directory"] = str(new_home / "gungraun")
        for name in list(self.payload):
            if Path(name).is_relative_to(old_home):
                self.payload[str(new_home / Path(name).relative_to(old_home))] = self.payload.pop(name)
        for profiles in (self.cell["raw_profiles"], self.cell[PREFIX + "raw_profiles"]):
            for profile in profiles.values():
                profile["profile"] = str(new_home / Path(profile["profile"]).relative_to(old_home))
        self.cell["runtime_invocation"]["path"] = str(new_home / "invocation.json")
        self.archive(self.cell, self.payload)
        self.reject_portable("runtime invocation")

    def test_archived_selector_command_environment_and_profile_certificate_are_bound(self):
        original = json.loads(self.payload[self.cell["runtime_invocation"]["path"]])
        mutations = (
            ("schema", "other"), ("stage", "baseline"), ("production_ref", "0" * 40),
            ("production_fingerprint", "0" * 64), ("build_id", "0" * 64),
            ("elf_sha256", "0" * 64), ("cwd", "/other"),
            ("command", ["/wrong/corpus", "--nocapture"]),
            ("oracle_log_sha256", "0" * 64),
        )
        for field, value in mutations:
            with self.subTest(field=field):
                invocation = copy.deepcopy(original)
                invocation[field] = value
                self.rewrite_invocation(invocation)
                self.reject_portable("runtime invocation")
        for field, value in (
            ("CORPUS_CASE", "0"), ("CORPUS_CASE", "0,1"), ("CORPUS_INDEXES", "1"),
            ("CORPUS_HAYSTACK", "/wrong/haystack.txt"), ("RUSTFLAGS", "-C opt-level=0"),
        ):
            with self.subTest(environment=field, value=value):
                invocation = copy.deepcopy(original)
                invocation["environment"][field] = value
                self.rewrite_invocation(invocation)
                self.reject_portable("runtime invocation")
        for field, value in (
            ("expression_index", 0), ("regime", "other"), ("operation", "find"),
            ("iterations", 2), ("input_recipe_ref", "other"),
        ):
            with self.subTest(contract=field):
                invocation = copy.deepcopy(original)
                invocation["contract"][field] = value
                self.rewrite_invocation(invocation)
                self.reject_portable("runtime invocation")
        for engine in ("regexity", "reference"):
            for field, value in (
                ("Ir", 1), ("sha256", "0" * 64), ("header_sha256", "0" * 64),
                ("command", "cmd: /wrong/corpus"), ("profile", "wrong/callgrind.out"),
            ):
                with self.subTest(engine=engine, profile_field=field):
                    invocation = copy.deepcopy(original)
                    invocation["profiles"][engine][field] = value
                    self.rewrite_invocation(invocation)
                    self.reject_portable("runtime invocation")

    def test_missing_binding_never_gets_reconstructed_from_claimed_metadata(self):
        self.cell.pop("runtime_invocation")
        self.reject()
        with self.assertRaisesRegex(ValueError, "legacy.*invocation"):
            summary.verify_cell(self.cell, self.report, self.report)

    def test_missing_or_tampered_invocation_archive_member_fails_closed(self):
        path = self.cell["runtime_invocation"]["path"]
        data = self.payload.pop(path)
        self.archive(self.cell, self.payload)
        self.reject_portable("archive lacks exact")
        self.payload[path] = data + b" "
        self.archive(self.cell, self.payload)
        self.reject_portable("invocation digest")

    def test_changed_oracle_log_without_rebinding_certificate_is_rejected(self):
        home = Path(self.cell["measured_profile_directory"]).parent
        self.payload[str(home / "driver.log")] = (
            b"CORPUS_PARITY Count regexity=1 reference=1\nCORPUS_SPANS matched=1\n"
        )
        self.archive(self.cell, self.payload)
        self.reject_portable("runtime invocation")

    def test_changed_raw_counter_cannot_be_admitted_by_rehashed_metadata(self):
        raw = self.cell[PREFIX + "raw_profiles"]["regexity"]
        self.cell[PREFIX + "regexity_ir"] = raw["Ir"] = 65
        self.reject_portable("runtime invocation")

    def test_stage_swap_cannot_reuse_a_candidate_invocation(self):
        self.report.update(stage="final", approved_combined_source_ref=self.report["production_ref"])
        for key, value in list(self.cell.items()):
            if key.startswith(PREFIX):
                self.cell["final_" + key.removeprefix(PREFIX)] = copy.deepcopy(value)
        self.cell["durable_raw_archive"]["stage"] = "final"
        self.reject_portable("runtime invocation")

    def test_other_valid_build_identity_cannot_replace_the_measured_build(self):
        build = copy.deepcopy(self.build)
        build["generated_source_sha256"] = comparison.sha(b"other generated source")
        self.bind_build(self.cell, build)
        self.cell["durable_raw_archive"]["build_id"] = self.cell["build_id"]
        generated = build["generated_source"]
        self.payload[generated] = b"other generated source"
        self.archive(self.cell, self.payload)
        self.reject_portable("runtime invocation")

    def test_engine_profile_requires_exact_gungraun_group_engine_and_case_selectors(self):
        original = copy.deepcopy(self.cell), copy.deepcopy(self.payload)
        for engine, selector in (("regexity", "00000"), ("reference", "00001")):
            for arguments in (
                ["--gungraun-run", "00000", "00001" if selector == "00000" else "00000", "00000"],
                ["--gungraun-run", "00001", selector, "00000"],
                ["--gungraun-run", "00000", selector, "00001"],
                ["--gungraun-run", "00000", selector],
                ["--gungraun-run", "00000", selector, "00000", "extra"],
                ["--gungraun-run", "00000", selector, "00000", "--gungraun-run", "00000", selector, "00000"],
                ["--nocapture", "--gungraun-run", "00000", selector, "00000"],
                ["--gungraun-run", "-1", selector, "00000"],
                ["--gungraun-run", "00000", "99999", "00000"],
                [],
            ):
                with self.subTest(engine=engine, arguments=arguments):
                    self.cell.clear()
                    self.cell.update(copy.deepcopy(original[0]))
                    self.payload = copy.deepcopy(original[1])
                    self.rebind_raw_command(engine, arguments)
                    self.reject_both_boundaries()

    def test_each_engine_requires_its_own_complete_count_and_ordered_span_oracle(self):
        original = copy.deepcopy(self.payload)
        complete = oracle_log(0)
        first, second = complete.split(b"corpus::corpus::reference\n")
        reference = b"corpus::corpus::reference\n" + second
        count = b"CORPUS_PARITY Count regexity=0 reference=0\n"
        spans = b"CORPUS_SPANS matched=0\n"
        contract = b"CORPUS_CONTRACT harness=corpus-count-v2 operation=Count\n"
        for log in (
            count + spans, first, reference, first + first + reference,
            first + b"corpus::corpus::reference\n- end of stdout/stderr\n",
            first + reference.replace(contract, b""),
            first + reference.replace(count, b""),
            first + reference.replace(spans, b""),
            first + reference.replace(b"corpus-count-v2", b"other-harness"),
            first + reference.replace(b"operation=Count", b"operation=Find"),
        ):
            with self.subTest(log=log):
                self.payload = copy.deepcopy(original)
                home = Path(self.cell["measured_profile_directory"]).parent
                self.payload[str(home / "driver.log")] = log
                self.attest_invocation(self.cell, self.payload)
                self.archive(self.cell, self.payload)
                self.reject_both_boundaries()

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

    def test_inventory_nested_mutations_cannot_modify_source_census_or_next_inventory(self):
        source = copy.deepcopy(self.report)
        first = self.inventory()
        first[0]["reference_compile"]["status"] = "changed"
        first[0]["regexity_compile"]["status"] = "changed"
        first[0]["census_provenance"]["corpus"]["sha256"] = "0" * 64
        self.assertEqual(self.report, source)
        second = self.inventory()
        self.assertEqual(second[0]["reference_compile"]["status"], "accepted")
        self.assertEqual(second[0]["regexity_compile"]["status"], "timeout")
        self.assertEqual(second[0]["census_provenance"]["corpus"], source["corpus"])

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
