"""Migration contract tests with tiny synthetic artifacts, not performance evidence."""

import copy
from contextlib import redirect_stdout
import io
import json
import subprocess
import sys
import unittest
from unittest.mock import patch

import test_native_provenance as provenance
import corpus_batch_measure as corpus


LEGACY_DRIVER = "78cdc315b4a9a8ecd582e91dca97fde25cfd21ad69ae22b7c8d10ae08f20db1f"
DRIVER = "corpus_batch_measure.py"


class AttestedResumeTests(unittest.TestCase):
    def setUp(self):
        # Reuse only external process/identity fixtures. All admission, retained
        # artifact, input, profile, option and checkpoint guards execute unchanged.
        self.fixture = provenance.CorpusCollectorTests(
            "test_candidate_positive_preserves_baseline_and_attests_both_regions"
        )
        self.fixture.setUp()
        self.addCleanup(self.fixture.doCleanups)
        self.args = self.fixture.args

    def legacy(self, stage="candidate", pending=False):
        f = self.fixture
        self.args.stage = stage
        if stage == "baseline":
            f.reference = corpus.PIN
            manifest = json.loads(f.manifest.read_text())
            manifest["cells"][0].update(status="unmeasured", parity="not_run")
            f.manifest.write_text(json.dumps(manifest))
        if stage == "final":
            self.args.approved_combined_source_ref = f.reference
        if pending:
            manifest = json.loads(f.manifest.read_text())
            extra = dict(manifest["cells"][0], id="corpus_losses/0/tiny/second")
            manifest["cells"].append(extra)
            f.manifest.write_text(json.dumps(manifest))
        previous = f.collect()
        previous["driver_sha256"][DRIVER] = LEGACY_DRIVER
        previous.pop("collection_options")
        for cell in previous["cells"]:
            cell.pop("measured_executable")
            cell.pop("measured_profile_directory")
            cell.pop("measurement_collection_options")
        if pending:
            previous["cells"][1] = dict(
                manifest["cells"][1], status="unmeasured", parity="not_run"
            )
        self.old = f.directory / "original-report.json"
        self.save_old(previous)
        self.args.output.unlink()
        self.args.resume_from = self.old
        self.args.adopt_attested_resume = True
        self.args.attested_work_root = self.args.work
        f.invocations.clear()
        return previous

    def save_old(self, report):
        self.old.write_text(json.dumps(report))

    def reject(self, report=None):
        self.args.output.unlink(missing_ok=True)
        if report is not None:
            self.save_old(report)
        with self.assertRaises((ValueError, OSError, KeyError)):
            self.fixture.collect()
        self.assertEqual(self.fixture.invocations, [])
        self.assertFalse(self.args.output.exists())

    def artifact(self, suffix):
        return next(self.args.work.glob(f"batch-*/{suffix}"))

    def test_candidate_migration_preserves_counts_and_old_identity(self):
        previous = self.legacy()
        result = self.fixture.collect()
        cell, old = result["cells"][0], previous["cells"][0]
        self.assertEqual(self.fixture.invocations, [])
        self.assertEqual(cell["status"], "measured")
        self.assertEqual(cell["baseline_regexity_ir"], 101)
        self.assertEqual(cell["family_candidate_regexity_ir"], 7)
        self.assertEqual(cell["family_candidate_reference_ir"], 9)
        self.assertIsNone(cell["final_regexity_ir"])
        self.assertIsNone(cell["measurement_collection_options"])
        self.assertIsNone(result["attested_legacy_resume"]["collection_options"])
        self.assertEqual(cell["measurement_origin"], {
            "report_sha256": corpus.sha(self.old.read_bytes()),
            "driver_sha256": previous["driver_sha256"],
            "collection_options": None,
        })
        self.assertEqual(cell["build_indexes"], old["build_indexes"])
        self.assertEqual(cell["executable_attestation"], old["executable_attestation"])
        self.assertEqual(cell["executable_attestation"]["before"],
                         cell["executable_attestation"]["after"])
        for engine in ("regexity", "reference"):
            self.assertEqual(cell["family_candidate_raw_profiles"][engine],
                             old["family_candidate_raw_profiles"][engine])
        self.assertEqual(cell["family_candidate_status"], "measured")
        self.assertIsNone(result["whole_corpus_final_candidate_ir"])

    def test_baseline_migration_keeps_valid_paired_baseline_counts(self):
        self.legacy(stage="baseline")
        cell = self.fixture.collect()["cells"][0]
        self.assertEqual((cell["baseline_regexity_ir"], cell["current_regex_ir"]), (7, 9))
        self.assertEqual(cell["status"], "measured")
        self.assertNotIn("family_candidate_regexity_ir", cell)
        self.assertNotIn("final_regexity_ir", cell)
        self.assertIsNone(cell["measurement_collection_options"])

    def test_final_migration_requires_approved_source_and_retains_final_semantics(self):
        self.legacy(stage="final")
        cell = self.fixture.collect()["cells"][0]
        self.assertEqual((cell["final_regexity_ir"], cell["final_reference_ir"]), (7, 9))
        self.assertEqual(cell["baseline_regexity_ir"], 101)
        self.assertEqual(cell["final_status"], "measured")
        self.assertNotIn("family_candidate_regexity_ir", cell)

    def test_new_options_apply_only_to_new_measurements_not_adopted_cells(self):
        self.legacy(pending=True)
        self.args.batch_size = 16
        self.args.timeout_seconds = 11
        self.args.build_timeout_seconds = 13
        result = self.fixture.collect()
        old, new = result["cells"]
        self.assertIsNone(old["measurement_collection_options"])
        self.assertIsNone(old["measurement_origin"]["collection_options"])
        self.assertEqual(new["measurement_collection_options"], result["collection_options"])
        self.assertEqual(new["measurement_collection_options"]["timeout_seconds"], 11)
        self.assertNotIn("measurement_origin", new)
        self.assertEqual([old["status"], new["status"]], ["measured", "measured"])
        self.assertEqual(len(self.fixture.invocations), 2)

    def test_migrated_report_resumes_normally_without_relabeling_unknown_options(self):
        self.legacy()
        first = self.fixture.collect()
        self.args.adopt_attested_resume = False
        self.args.attested_work_root = None
        second = self.fixture.collect()
        self.assertEqual(first["cells"], second["cells"])
        self.assertIsNone(second["cells"][0]["measurement_collection_options"])
        self.assertEqual(self.fixture.invocations, [])

    def test_legacy_without_explicit_adoption_is_rejected(self):
        self.legacy()
        self.args.adopt_attested_resume = False
        self.reject()

    def test_adoption_requires_an_existing_original_report(self):
        self.legacy()
        self.args.resume_from = None
        self.reject()

    def test_unknown_driver_is_not_reinterpreted_as_approved_legacy(self):
        previous = self.legacy()
        previous["driver_sha256"][DRIVER] = "0" * 64
        self.reject(previous)

    def test_missing_legacy_driver_is_rejected(self):
        previous = self.legacy()
        previous["driver_sha256"].pop(DRIVER)
        self.reject(previous)

    def test_other_controller_change_is_rejected(self):
        previous = self.legacy()
        previous["driver_sha256"]["family_replay.py"] = "0" * 64
        self.reject(previous)

    def test_source_tool_environment_stage_and_approval_changes_are_rejected(self):
        original = self.legacy()
        for key in ("source_sha256", "tools", "environment", "stage",
                    "production_ref", "expected_source_fingerprint",
                    "approved_combined_source_ref", "manifest_sha256"):
            changed = copy.deepcopy(original)
            changed[key] = "changed"
            with self.subTest(key=key):
                self.reject(changed)

    def test_adoption_does_not_bypass_current_source_fingerprint(self):
        self.legacy()
        self.args.expected_source_fingerprint = "0" * 64
        self.reject()

    def test_adoption_does_not_bypass_committed_source_bytes(self):
        self.legacy()
        with patch.object(corpus.subprocess, "check_output", return_value=b"wrong source"):
            self.reject()

    def test_known_old_options_cannot_be_silently_overwritten(self):
        previous = self.legacy()
        previous["collection_options"] = {
            "batch_size": 32, "timeout_seconds": 99, "build_timeout_seconds": 99,
            "target_dir": str(self.args.target_dir.resolve()),
        }
        self.reject(previous)

    def test_missing_original_elf_is_rejected_without_rebuild(self):
        self.legacy()
        self.artifact("corpus").unlink()
        self.reject()

    def test_tampered_original_elf_is_rejected(self):
        self.legacy()
        binary = self.artifact("corpus")
        binary.chmod(0o755)
        binary.write_bytes(b"\x7fELFchanged")
        binary.chmod(0o555)
        self.reject()

    def test_writable_original_elf_is_rejected_even_with_unchanged_sha(self):
        self.legacy()
        self.artifact("corpus").chmod(0o755)
        self.reject()

    def test_nonprivate_original_batch_directory_is_rejected(self):
        self.legacy()
        self.artifact("corpus").parent.chmod(0o755)
        self.reject()

    def test_each_engine_profile_is_required_and_not_reclassified_as_measured(self):
        original = self.legacy()
        for engine in ("regexity", "reference"):
            profile = self.artifact(f"*/gungraun/{engine}/callgrind.out")
            data = profile.read_bytes()
            profile.unlink()
            with self.subTest(engine=engine):
                self.reject(original)
            profile.write_bytes(data)

    def test_profile_byte_header_and_ir_tampering_is_rejected(self):
        original = self.legacy()
        for engine in ("regexity", "reference"):
            profile = self.artifact(f"*/gungraun/{engine}/callgrind.out")
            data = profile.read_bytes()
            for replacement in (data + b"\n# changed body\n",
                                data.replace(b"cmd:", b"invalid:"),
                                data.replace(b"summary: 100", b"summary: 101")):
                profile.write_bytes(replacement)
                with self.subTest(engine=engine, replacement=replacement):
                    self.reject(original)
                profile.write_bytes(data)

    def test_each_engine_requires_original_paired_before_after_proof(self):
        original = self.legacy()
        for engine in ("regexity", "reference"):
            for phase in ("before", "after"):
                changed = copy.deepcopy(original)
                proof = changed["cells"][0]["family_candidate_raw_profiles"][engine][
                    "executable_attestation"
                ]
                proof[phase] = None
                with self.subTest(engine=engine, phase=phase):
                    self.reject(changed)

    def test_no_original_paired_attestation_is_not_invented(self):
        previous = self.legacy()
        previous["cells"][0].pop("executable_attestation")
        self.reject(previous)

    def test_retained_input_bytes_must_match_original_recipe(self):
        self.legacy()
        self.artifact("*/haystack.txt").write_bytes(b"bbb")
        self.reject()

    def test_missing_retained_input_is_rejected(self):
        self.legacy()
        self.artifact("*/haystack.txt").unlink()
        self.reject()

    def test_old_cell_input_identity_cannot_change(self):
        original = self.legacy()
        for key, value in (("input_sha256", "0" * 64), ("input_bytes", 0),
                           ("input_recipe_ref", "other"), ("pattern", "b+"),
                           ("expression_index", 1)):
            changed = copy.deepcopy(original)
            changed["cells"][0][key] = value
            with self.subTest(key=key):
                self.reject(changed)

    def test_original_build_group_must_contain_the_measured_expression(self):
        previous = self.legacy()
        previous["cells"][0]["build_indexes"] = [99]
        self.reject(previous)

    def test_adopted_scalar_counters_must_match_both_retained_profiles(self):
        original = self.legacy()
        for key in ("family_candidate_regexity_ir", "family_candidate_reference_ir"):
            changed = copy.deepcopy(original)
            changed["cells"][0][key] += 1000
            with self.subTest(key=key):
                self.reject(changed)

    def test_measured_cell_cannot_claim_failed_compilation(self):
        previous = self.legacy()
        previous["cells"][0]["compile_outcome"] = {
            "index": 0, "status": "compile_failure", "error": "fixture decline",
        }
        self.reject(previous)

    def test_missing_original_build_group_is_not_synthesized(self):
        previous = self.legacy()
        previous["cells"][0].pop("build_indexes")
        self.reject(previous)

    def test_empty_retained_work_does_not_invent_a_certificate(self):
        self.legacy()
        empty = self.fixture.directory / "empty-work"
        empty.mkdir()
        self.args.attested_work_root = empty
        self.reject()

    def test_work_root_cannot_escape_checkout(self):
        self.legacy()
        self.args.attested_work_root = self.fixture.directory.parent
        self.reject()


class MigrationCliTests(provenance.CheckoutFixture):
    cli = provenance.CorpusCliTests.cli

    def test_adoption_and_work_flags_are_required_together(self):
        for arguments in (("--adopt-attested-resume",),
                          ("--attested-work-root", str(self.directory / "work"))):
            with self.subTest(arguments=arguments):
                result = self.cli(*arguments)
                self.assertEqual(result.returncode, 2, result.stderr)
                self.assertIn("must be used together", result.stderr)

    def test_adoption_does_not_relax_candidate_full_pin_and_fingerprint(self):
        common = ("--adopt-attested-resume", "--attested-work-root",
                  str(self.directory / "work"), "--stage", "candidate")
        for arguments, message in (
                ((), "expected-source-fingerprint"),
                (("--expected-source-fingerprint", "b" * 64), "production-ref"),
                (("--expected-source-fingerprint", "b" * 64,
                  "--production-ref", "HEAD"), "production-ref")):
            with self.subTest(arguments=arguments):
                result = self.cli(*common, *arguments)
                self.assertEqual(result.returncode, 2, result.stderr)
                self.assertIn(message, result.stderr)

    def test_adoption_does_not_relax_final_combined_source_approval(self):
        result = self.cli(
            "--adopt-attested-resume", "--attested-work-root", str(self.directory / "work"),
            "--stage", "final", "--production-ref", "a" * 40,
            "--expected-source-fingerprint", "b" * 64,
        )
        self.assertEqual(result.returncode, 2, result.stderr)
        self.assertIn("approved-combined-source-ref", result.stderr)

    def test_attested_work_root_outside_checkout_is_rejected(self):
        result = self.cli("--adopt-attested-resume", "--attested-work-root", "/")
        self.assertEqual(result.returncode, 2, result.stderr)
        self.assertIn("attested work must remain inside repository", result.stderr)


class CompilationStatusTests(unittest.TestCase):
    def setUp(self):
        self.fixture = provenance.CorpusCollectorTests(
            "test_candidate_positive_preserves_baseline_and_attests_both_regions"
        )
        self.fixture.setUp()
        self.addCleanup(self.fixture.doCleanups)

    def test_compiler_failure_is_not_a_measured_or_semantic_result(self):
        def failed(invocation, directory, timeout, env):
            (directory / "driver.log").write_text("compiler failure fixture\n")
            return 42
        with patch.object(corpus, "invoke", side_effect=failed):
            report = self.fixture.collect()
        cell = report["cells"][0]
        self.assertEqual(cell["status"], "compile_failure")
        self.assertEqual(cell["family_candidate_status"], "compile_failure")
        self.assertEqual(cell["build_indexes"], [0])
        self.assertEqual(cell["baseline_regexity_ir"], 101)
        self.assertNotIn("family_candidate_regexity_ir", cell)
        self.assertIsNone(cell["final_regexity_ir"])

    def test_build_timeout_remains_resource_failure_not_performance_evidence(self):
        def timeout(invocation, directory, seconds, env):
            (directory / "driver.log").write_text("build watchdog fixture\n")
            raise subprocess.TimeoutExpired(invocation, seconds)
        with patch.object(corpus, "invoke", side_effect=timeout):
            cell = self.fixture.collect()["cells"][0]
        self.assertEqual(cell["status"], "resource_timeout")
        self.assertEqual(cell["watchdog"]["phase"], "isolated_native_build")
        self.assertIn("not timing evidence", cell["reason"])
        self.assertNotIn("family_candidate_regexity_ir", cell)
        self.assertIsNone(cell["final_regexity_ir"])


class RelativeWorkCliTests(unittest.TestCase):
    def setUp(self):
        self.fixture = provenance.CorpusCollectorTests(
            "test_candidate_positive_preserves_baseline_and_attests_both_regions"
        )
        self.fixture.setUp()
        self.addCleanup(self.fixture.doCleanups)

    def test_relative_work_cli_collects_and_resumes_the_same_retained_artifacts(self):
        f = self.fixture
        args = f.args
        arguments = [
            str(corpus.__file__), "--manifest", str(args.manifest),
            "--output", str(args.output),
            "--work", str(args.work.relative_to(provenance.ROOT)),
            "--target-dir", str(args.target_dir),
            "--shard-index", "0", "--shard-count", "1",
            "--stage", "candidate", "--production-ref", f.reference,
            "--expected-source-fingerprint", f.fingerprint,
        ]
        with patch.object(sys, "argv", arguments), redirect_stdout(io.StringIO()):
            corpus.main()
        first = json.loads(args.output.read_text())
        cell = first["cells"][0]
        self.assertEqual(cell["status"], "measured")
        self.assertEqual(cell["family_candidate_regexity_ir"], 7)
        self.assertEqual(cell["family_candidate_reference_ir"], 9)
        corpus.verify_retained_measurement(cell, "candidate")
        f.invocations.clear()
        with patch.object(sys, "argv", arguments), redirect_stdout(io.StringIO()):
            corpus.main()
        second = json.loads(args.output.read_text())
        self.assertEqual(first["cells"], second["cells"])
        self.assertEqual(f.invocations, [])


if __name__ == "__main__":
    unittest.main()
