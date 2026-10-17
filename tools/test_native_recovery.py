"""Recovery guard contracts; synthetic counters are never benchmark evidence."""

import argparse
from contextlib import ExitStack, redirect_stderr, redirect_stdout
import copy
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch


ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "benches/performance_runs"))

import current_native_adapter as adapter
import current_native_attribution as attribution
import current_native_features as features
import current_native_suites as suites
import current_native_stress as stress
import current_native_regimes as regimes
import current_snapshot as snapshot


REFERENCE = subprocess.check_output(
    ["git", "rev-parse", "HEAD"], cwd=ROOT, text=True
).strip()
OLD_ADAPTER = "1" * 64
NEW_ADAPTER = adapter.sha(Path(adapter.__file__).read_bytes())
STATUSES = (
    "measured", "unmeasured", "compile_failure", "runtime_failure",
    "collection_failure", "tool_failure", "semantic_failure", "resource_timeout",
    "unsupported_reference", "unsupported_operation", "unsupported_contract",
    "not_applicable_matching_ir", "blocked_source_exclusion_not_approved",
    "pending", "attempted",
)


class RecoveryFixture(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.identity = snapshot.production_identity(REFERENCE)
        cls.identity.update(
            expected_source_fingerprint=cls.identity["production_fingerprint"],
            approved_combined_source_ref=REFERENCE,
        )

    def setUp(self):
        self.originals = [{
            "id": "recovery-contract/" + status,
            "family": "recovery_contract_test",
            "grain": "operation_cell", "operation": "count",
            "pattern": "a", "iterations": 1,
            "input_recipe": {"kind": "text", "text": "a"},
            "input_sha256": adapter.sha(b"a"), "input_bytes": 1,
        } for status in STATUSES]
        inputs = {}
        cells = []
        for original in self.originals:
            row = snapshot.compact_cell(original, {}, inputs, {})
            native_proof = adapter.proof(original)
            row.update(
                native_proof=native_proof,
                native_proof_sha256=adapter.sha(
                    json.dumps(native_proof, sort_keys=True).encode()),
            )
            cells.append(row)
        self.planned = {
            "schema": "regexity-cell-results-v1", "stage": "final",
            "production_ref": REFERENCE, "source_ref": REFERENCE,
            "source_identity": copy.deepcopy(self.identity),
            "ids_sha256": adapter.sha(
                "\n".join(sorted(row["id"] for row in cells)).encode()),
            "registry_sha256": "2" * 64,
            "partition_kind": "native", "partition_index": 0, "partition_count": 8,
            "inputs": inputs, "cells": cells, "adapter_sha256": NEW_ADAPTER,
            "measurement": "actual warmed Gungraun named-region Ir; no subtraction",
        }
        self.previous = copy.deepcopy(self.planned)
        self.previous.update(
            adapter_sha256=OLD_ADAPTER, features_adapter_sha256="3" * 64,
            suites_adapter_sha256="4" * 64, source_unchanged=True,
            evidence_contexts={"old-context": {"tools": {"runner": "old-runner"}}},
        )
        for row, status in zip(self.previous["cells"], STATUSES):
            row["status"] = status
            if status != "unmeasured":
                row.update(
                    reason="retained original outcome",
                    attempts=[{"adapter": "original-collector", "exit_code": 7}],
                    provenance={
                        "executables": {"paired": "5" * 64},
                        "context_ref": "old-context",
                        "tools": {"runner": "old-runner"},
                    },
                )
        self.measured = self.previous["cells"][0]
        self.measured.update(
            parity="matched", parity_evidence={"expected": 1, "reference": 1},
            final_regexity_ir=7, current_regex_ir=9, final_reference_ir=9,
            comparison="win",
            final_raw_profiles={
                engine: {"Ir": count, "sha256": digest * 64,
                         "header_sha256": "8" * 64}
                for engine, count, digest in
                (("regexity", 7, "6"), ("reference", 9, "7"))
            },
        )

    def recover(self):
        return adapter.recover_report(self.previous, self.planned, REFERENCE)


class RecoverReportTests(RecoveryFixture):
    def test_recovery_preserves_every_canonical_id_and_order(self):
        before = [row["id"] for row in self.previous["cells"]]
        result = self.recover()
        self.assertEqual([row["id"] for row in result["cells"]], before)
        self.assertEqual(len(result["cells"]), len(STATUSES))
        self.assertEqual(result["ids_sha256"], self.planned["ids_sha256"])

    def test_measured_and_error_rows_are_unchanged_except_collector_annotation(self):
        before = copy.deepcopy(self.previous)
        result = self.recover()
        for old, retained in zip(before["cells"], result["cells"]):
            with self.subTest(status=old["status"]):
                retained = copy.deepcopy(retained)
                if old["status"] != "unmeasured":
                    collector = retained["provenance"].pop("collector_identity")
                    self.assertEqual(collector, {
                        "adapter_sha256": OLD_ADAPTER,
                        "features_adapter_sha256": "3" * 64,
                        "suites_adapter_sha256": "4" * 64,
                    })
                self.assertEqual(retained, old)
        self.assertEqual(result["evidence_contexts"], before["evidence_contexts"])

    def test_old_elf_tools_and_profiles_are_not_rebound_to_new_collector(self):
        before = copy.deepcopy(self.measured)
        result = self.recover()
        retained = result["cells"][0]
        self.assertEqual(result["adapter_sha256"], NEW_ADAPTER)
        self.assertEqual(result["previous_adapter_sha256"], [OLD_ADAPTER])
        for field in ("final_raw_profiles", "final_regexity_ir", "current_regex_ir",
                      "final_reference_ir", "parity_evidence", "comparison"):
            self.assertEqual(retained[field], before[field])
        self.assertEqual(retained["provenance"]["executables"],
                         before["provenance"]["executables"])
        self.assertEqual(retained["provenance"]["tools"], {"runner": "old-runner"})
        self.assertEqual(retained["provenance"]["collector_identity"]["adapter_sha256"],
                         OLD_ADAPTER)

    def test_existing_per_cell_collector_identity_survives_repeated_recovery(self):
        original_identity = {"adapter_sha256": "9" * 64, "features_adapter_sha256": "a" * 64}
        self.measured["provenance"]["collector_identity"] = original_identity.copy()
        self.recover()
        self.planned["adapter_sha256"] = "b" * 64
        result = self.recover()
        self.assertEqual(result["cells"][0]["provenance"]["collector_identity"],
                         original_identity)
        self.assertEqual(result["previous_adapter_sha256"], [OLD_ADAPTER, NEW_ADAPTER])
        self.assertEqual(result["cells"][2]["provenance"]["collector_identity"]
                         ["adapter_sha256"], OLD_ADAPTER)

    def test_unmeasured_rows_do_not_acquire_fake_measurement_provenance(self):
        row = self.recover()["cells"][1]
        self.assertEqual(row["status"], "unmeasured")
        self.assertNotIn("provenance", row)
        self.assertIsNone(row["final_regexity_ir"])
        self.assertIsNone(row["current_regex_ir"])

    def test_planned_inventory_is_not_mutated(self):
        before = copy.deepcopy(self.planned)
        self.recover()
        self.assertEqual(self.planned, before)

    def test_same_adapter_does_not_add_false_migration_history(self):
        self.previous["adapter_sha256"] = NEW_ADAPTER
        self.assertNotIn("previous_adapter_sha256", self.recover())

    def test_changed_report_identity_fields_are_rejected(self):
        for field in ("ids_sha256", "source_identity", "registry_sha256",
                      "partition_kind", "partition_index", "partition_count", "inputs"):
            with self.subTest(field=field):
                previous = copy.deepcopy(self.previous)
                previous[field] = None
                with patch.object(adapter, "validate_report") as validate:
                    with self.assertRaisesRegex(ValueError, "changed " + field):
                        adapter.recover_report(previous, self.planned, REFERENCE)
                    validate.assert_not_called()

    def test_missing_report_identity_fields_are_rejected(self):
        for field in ("ids_sha256", "source_identity", "registry_sha256", "inputs"):
            with self.subTest(field=field):
                previous = copy.deepcopy(self.previous)
                del previous[field]
                with self.assertRaisesRegex(ValueError, "changed " + field):
                    adapter.recover_report(previous, self.planned, REFERENCE)

    def test_missing_canonical_member_is_rejected(self):
        self.previous["cells"].pop()
        with self.assertRaisesRegex(ValueError, "canonical membership"):
            self.recover()

    def test_duplicate_member_cannot_replace_another_id(self):
        self.previous["cells"][-1] = copy.deepcopy(self.previous["cells"][-2])
        with self.assertRaisesRegex(ValueError, "canonical membership"):
            self.recover()

    def test_extra_canonical_member_is_rejected(self):
        self.previous["cells"].append(copy.deepcopy(self.previous["cells"][-1]))
        with self.assertRaisesRegex(ValueError, "canonical membership"):
            self.recover()

    def test_foreign_member_is_rejected_even_with_same_size(self):
        self.previous["cells"][-1]["id"] = "foreign/id"
        with self.assertRaisesRegex(ValueError, "canonical membership"):
            self.recover()

    def test_order_does_not_change_membership_admission(self):
        self.previous["cells"].reverse()
        expected = [row["id"] for row in self.previous["cells"]]
        self.assertEqual([row["id"] for row in self.recover()["cells"]], expected)

    def test_changed_native_proof_or_digest_is_rejected_for_all_statuses(self):
        for index, status in enumerate(STATUSES):
            for field in ("native_proof", "native_proof_sha256"):
                with self.subTest(status=status, field=field):
                    previous = copy.deepcopy(self.previous)
                    previous["cells"][index][field] = None
                    with self.assertRaisesRegex(ValueError, "changed native contract"):
                        adapter.recover_report(previous, self.planned, REFERENCE)

    def test_consistently_rehashed_but_changed_native_contract_is_rejected(self):
        row = self.previous["cells"][-1]
        row["native_proof"]["iterations"] = 2
        row["native_proof_sha256"] = adapter.sha(
            json.dumps(row["native_proof"], sort_keys=True).encode())
        with self.assertRaisesRegex(ValueError, "changed native contract"):
            self.recover()

    def test_changed_shared_input_recipe_is_rejected(self):
        recipe = next(iter(self.previous["inputs"].values()))
        recipe["text"] = "different"
        with self.assertRaisesRegex(ValueError, "changed inputs"):
            self.recover()

    def test_changed_source_map_is_rejected_even_if_both_reports_match(self):
        for report in (self.previous, self.planned):
            path = next(iter(report["source_identity"]["source_sha256"]))
            report["source_identity"]["source_sha256"][path] = "0" * 64
        with self.assertRaisesRegex(ValueError, "source differs from its pin"):
            self.recover()

    def test_changed_production_fingerprint_is_rejected(self):
        for report in (self.previous, self.planned):
            report["source_identity"]["expected_source_fingerprint"] = "0" * 64
        with self.assertRaisesRegex(ValueError, "fingerprint differs"):
            self.recover()

    def test_wrong_operator_approved_source_is_rejected(self):
        with self.assertRaisesRegex(ValueError, "matching operator approval"):
            adapter.recover_report(self.previous, self.planned, "0" * 40)

    def test_changed_source_during_collection_is_rejected(self):
        self.previous["source_unchanged"] = False
        with self.assertRaisesRegex(ValueError, "changed sources"):
            self.recover()

    def test_nonfinal_evidence_is_not_promoted_to_final(self):
        self.previous["stage"] = "candidate"
        with self.assertRaisesRegex(ValueError, "only guarded final"):
            self.recover()

    def test_fake_measurement_descriptions_are_rejected(self):
        for description in ("wall clock", "warmed Gungraun subtraction",
                            "Gungraun no subtraction", "warm no subtraction"):
            with self.subTest(description=description):
                self.previous["measurement"] = description
                with self.assertRaisesRegex(ValueError, "actual warmed Gungraun"):
                    self.recover()

    def test_measured_status_without_counters_is_rejected(self):
        self.measured.update(final_regexity_ir=None, final_reference_ir=None,
                             current_regex_ir=None)
        with self.assertRaisesRegex(ValueError, "measured status without counters"):
            self.recover()

    def test_counters_on_error_status_are_rejected(self):
        self.measured["status"] = "tool_failure"
        with self.assertRaisesRegex(ValueError, "measured oracle parity"):
            self.recover()

    def test_missing_or_failed_oracle_parity_is_rejected(self):
        for field, value in (("parity", "mismatch"), ("parity_evidence", {})):
            with self.subTest(field=field):
                old = self.measured[field]
                self.measured[field] = value
                with self.assertRaisesRegex(ValueError, "measured oracle parity"):
                    self.recover()
                self.measured[field] = old

    def test_unpaired_profiles_are_rejected(self):
        del self.measured["final_raw_profiles"]["reference"]
        with self.assertRaisesRegex(ValueError, "both engine profiles"):
            self.recover()

    def test_profile_scalar_mismatch_is_rejected(self):
        self.measured["final_raw_profiles"]["regexity"]["Ir"] += 1
        with self.assertRaisesRegex(ValueError, "scalar/profile instructions differ"):
            self.recover()

    def test_profile_and_header_hashes_are_required(self):
        for engine in ("regexity", "reference"):
            for field in ("sha256", "header_sha256"):
                with self.subTest(engine=engine, field=field):
                    profile = self.measured["final_raw_profiles"][engine]
                    old = profile[field]
                    profile[field] = "not-a-hash"
                    with self.assertRaisesRegex(ValueError, "profile"):
                        self.recover()
                    profile[field] = old

    def test_missing_executable_identity_is_rejected(self):
        self.measured["provenance"].pop("executables")
        with self.assertRaisesRegex(ValueError, "lack executable identity"):
            self.recover()

    def test_invalid_executable_hash_is_rejected(self):
        self.measured["provenance"]["executables"]["paired"] = "not-a-hash"
        with self.assertRaisesRegex(ValueError, "executable hash"):
            self.recover()

    def test_guard_exception_propagates_before_relabeling_adapter(self):
        before = copy.deepcopy(self.previous)
        with patch.object(adapter, "validate_report", side_effect=ValueError("invalid proof")):
            with self.assertRaisesRegex(ValueError, "invalid proof"):
                self.recover()
        self.assertEqual(self.previous, before)

    def test_empty_inventory_remains_empty_without_inventing_measurements(self):
        self.previous["cells"] = []
        self.planned["cells"] = []
        result = self.recover()
        self.assertEqual(result["cells"], [])
        self.assertNotIn("summary", result)


class RecoveryCommandTests(RecoveryFixture):
    def setUp(self):
        super().setUp()
        target = ROOT / "target"
        target.mkdir(exist_ok=True)
        temporary = tempfile.TemporaryDirectory(prefix="recovery-tests-", dir=target)
        self.addCleanup(temporary.cleanup)
        self.directory = Path(temporary.name)
        self.output = self.directory / "recovered.json"
        self.source = self.directory / "previous.json"
        self.registry = self.directory / "registry.json"
        self.registry.write_text(json.dumps({"cells": self.originals, "inputs": {}}))
        self.previous["registry_sha256"] = adapter.sha(self.registry.read_bytes())
        self.source.write_text(json.dumps(self.previous))

    def invoke(self, *options, feature_effect=None):
        arguments = [
            "current_native_adapter.py", "--stage", "final",
            "--partition-index", "0", "--output", str(self.output),
            "--work", str(self.directory / "work"),
            "--target-dir", str(self.directory / "build"), *options,
        ]

        def configure(parser, args):
            args.expected_source_fingerprint = self.identity["production_fingerprint"]
            return REFERENCE

        with ExitStack() as stack:
            stack.enter_context(patch.object(sys, "argv", arguments))
            stack.enter_context(patch.object(adapter, "configure_stage", side_effect=configure))
            stack.enter_context(patch.object(adapter, "production_identity",
                                            return_value=copy.deepcopy(self.identity)))
            stack.enter_context(patch.object(adapter, "REGISTRY", self.registry))
            stack.enter_context(patch.object(adapter, "partition_cells",
                                            return_value=self.originals))
            self.runners = [
                stack.enter_context(patch.object(module, name))
                for module, name in (
                    (features, "run_features"), (suites, "run_suites"),
                    (stress, "run_stress"),
                    (regimes, "run_regimes"),
                    (adapter, "run_focused"), (adapter, "run_batch"),
                    (attribution, "run_attribution"),
                )
            ]
            self.runners[0].side_effect = feature_effect
            stack.enter_context(redirect_stdout(io.StringIO()))
            stack.enter_context(redirect_stderr(io.StringIO()))
            return adapter.main()

    def test_recover_dispatches_only_truly_unmeasured_ids_to_every_adapter(self):
        source_bytes = self.source.read_bytes()
        self.assertEqual(self.invoke("--recover-from", str(self.source)), 0)
        for runner in self.runners:
            runner.assert_called_once()
            self.assertEqual([row["id"] for row in runner.call_args.args[0]],
                             ["recovery-contract/unmeasured"])
        result = adapter.load(self.output)
        self.assertTrue(result["pending_only"])
        self.assertEqual([row["id"] for row in result["cells"]],
                         [row["id"] for row in self.previous["cells"]])
        self.assertEqual(result["summary"]["statuses"],
                         {status: 1 for status in STATUSES})
        self.assertEqual(result["summary"]["comparisons"], {"win": 1})
        self.assertEqual(result["recovery_sources"], [{
            "path": str(self.source.relative_to(ROOT)),
            "sha256": adapter.sha(source_bytes),
        }])
        self.assertEqual(self.source.read_bytes(), source_bytes)
        self.assertEqual(result["cells"][0]["provenance"]["collector_identity"]
                         ["adapter_sha256"], OLD_ADAPTER)

    def test_recovered_pending_only_policy_survives_resume(self):
        self.invoke("--recover-from", str(self.source), "--plan-only")
        self.assertEqual(self.invoke("--resume"), 0)
        for runner in self.runners:
            self.assertEqual([row["status"] for row in runner.call_args.args[0]],
                             ["unmeasured"])

    def test_new_native_failure_is_not_overwritten_by_a_later_adapter(self):
        def fail(cells, originals, args, report):
            cells[0].update(status="compile_failure", reason="original native build failed")

        self.invoke("--recover-from", str(self.source), feature_effect=fail)
        for runner in self.runners[1:]:
            self.assertEqual(runner.call_args.args[0], [])
        result = adapter.load(self.output)
        row = next(row for row in result["cells"] if row["id"] == "recovery-contract/unmeasured")
        self.assertEqual(row["status"], "compile_failure")
        self.assertEqual(row["reason"], "original native build failed")

    def test_no_pending_cells_never_reschedules_old_errors_or_measurements(self):
        self.previous["cells"][1]["status"] = "collection_failure"
        self.source.write_text(json.dumps(self.previous))
        self.invoke("--recover-from", str(self.source))
        for runner in self.runners:
            self.assertEqual(runner.call_args.args[0], [])
        result = adapter.load(self.output)
        self.assertEqual(result["summary"]["statuses"]["collection_failure"], 2)
        self.assertEqual(result["summary"]["statuses"]["measured"], 1)

    def test_plan_only_never_calls_native_collectors(self):
        self.invoke("--recover-from", str(self.source), "--plan-only")
        for runner in self.runners:
            runner.assert_not_called()
        self.assertTrue(adapter.load(self.output)["pending_only"])

    def test_recovery_and_resume_are_mutually_exclusive(self):
        with self.assertRaises(SystemExit):
            self.invoke("--recover-from", str(self.source), "--resume")
        self.assertFalse(self.output.exists())

    def test_recovery_cannot_overwrite_existing_output(self):
        self.output.write_text("original output")
        with self.assertRaises(SystemExit):
            self.invoke("--recover-from", str(self.source))
        self.assertEqual(self.output.read_text(), "original output")
        for runner in self.runners:
            runner.assert_not_called()

    def test_recovery_source_cannot_be_the_output(self):
        with self.assertRaises(SystemExit):
            self.invoke("--recover-from", str(self.output))
        self.assertFalse(self.output.exists())

    def test_recovery_path_outside_checkout_is_rejected_before_loading(self):
        with self.assertRaises(SystemExit):
            self.invoke("--recover-from", str(ROOT.parent / "outside-recovery.json"))
        self.assertFalse(self.output.exists())

    def test_missing_checkpoint_is_not_treated_as_empty_success(self):
        with self.assertRaises(FileNotFoundError):
            self.invoke("--recover-from", str(self.directory / "missing.json"))
        self.assertFalse(self.output.exists())

    def test_changed_adapter_resume_requires_explicit_extension(self):
        self.output.write_text(json.dumps(self.previous))
        with self.assertRaisesRegex(ValueError, "without --extend-adapters"):
            self.invoke("--resume")
        for runner in self.runners:
            runner.assert_not_called()

    def test_valid_extension_retains_old_measurement_and_collector_identity(self):
        self.previous["pending_only"] = True
        self.output.write_text(json.dumps(self.previous))
        self.assertEqual(self.invoke("--resume", "--extend-adapters"), 0)
        result = adapter.load(self.output)
        retained = result["cells"][0]
        self.assertEqual(retained["final_regexity_ir"], 7)
        self.assertEqual(retained["final_reference_ir"], 9)
        self.assertEqual(retained["final_raw_profiles"], self.measured["final_raw_profiles"])
        self.assertEqual(retained["provenance"]["executables"],
                         self.measured["provenance"]["executables"])
        self.assertEqual(retained["provenance"]["collector_identity"]["adapter_sha256"],
                         OLD_ADAPTER)
        self.assertEqual(result["previous_adapter_sha256"], [OLD_ADAPTER])
        for runner in self.runners:
            self.assertEqual([row["status"] for row in runner.call_args.args[0]],
                             ["unmeasured"])

    def test_extension_rejects_changed_native_contract_before_dispatch(self):
        self.previous["cells"][-1]["native_proof"]["input_sha256"] = "0" * 64
        self.output.write_text(json.dumps(self.previous))
        before = self.output.read_bytes()
        with self.assertRaisesRegex(ValueError, "changed native contract"):
            self.invoke("--resume", "--extend-adapters")
        self.assertEqual(self.output.read_bytes(), before)
        for runner in self.runners:
            runner.assert_not_called()

    def test_extension_requires_resume(self):
        with self.assertRaises(SystemExit):
            self.invoke("--extend-adapters")
        self.assertFalse(self.output.exists())

    def test_extension_uses_recovery_source_guard_before_any_dispatch(self):
        self.previous["source_unchanged"] = False
        self.output.write_text(json.dumps(self.previous))
        before = self.output.read_bytes()
        with self.assertRaisesRegex(ValueError, "changed sources"):
            self.invoke("--resume", "--extend-adapters")
        self.assertEqual(self.output.read_bytes(), before)
        for runner in self.runners:
            runner.assert_not_called()

    def test_rejected_recovery_does_not_publish_or_dispatch(self):
        self.previous["inputs"] = {}
        self.source.write_text(json.dumps(self.previous))
        with self.assertRaisesRegex(ValueError, "changed inputs"):
            self.invoke("--recover-from", str(self.source))
        self.assertFalse(self.output.exists())
        for runner in self.runners:
            runner.assert_not_called()


class OriginalInputGuardTests(unittest.TestCase):
    def setUp(self):
        self.recipe = {"kind": "text", "text": "a"}
        self.original = {
            "input_recipe": self.recipe, "input_bytes": 1,
            "input_sha256": adapter.sha(b"a"),
        }

    def test_original_inline_input_is_returned_without_substitution(self):
        self.assertEqual(adapter.input_bytes(self.original, {"inputs": {}}),
                         (b"a", self.recipe))

    def test_original_registry_recipe_is_resolved_by_exact_reference(self):
        del self.original["input_recipe"]
        self.original["input_recipe_ref"] = "original-input"
        self.assertEqual(adapter.input_bytes(
            self.original, {"inputs": {"original-input": self.recipe}}),
            (b"a", self.recipe))

    def test_missing_recipe_is_rejected_instead_of_using_empty_input(self):
        del self.original["input_recipe"]
        with self.assertRaisesRegex(ValueError, "no original input recipe"):
            adapter.input_bytes(self.original, {"inputs": {}})

    def test_changed_input_hash_is_rejected(self):
        self.original["input_sha256"] = "0" * 64
        with self.assertRaisesRegex(ValueError, "input hash or length differs"):
            adapter.input_bytes(self.original, {"inputs": {}})

    def test_changed_input_length_is_rejected(self):
        self.original["input_bytes"] = 0
        with self.assertRaisesRegex(ValueError, "input hash or length differs"):
            adapter.input_bytes(self.original, {"inputs": {}})

    def test_declared_zero_length_input_is_preserved(self):
        self.original.update(
            input_recipe={"kind": "text", "text": ""},
            input_bytes=0, input_sha256=adapter.sha(b""),
        )
        data, recipe = adapter.input_bytes(self.original, {"inputs": {}})
        self.assertEqual(data, b"")
        self.assertEqual(recipe, {"kind": "text", "text": ""})

    def test_non_utf8_input_is_not_silently_replaced(self):
        self.original.update(
            input_recipe={"kind": "hex", "hex": "ff"},
            input_sha256=adapter.sha(b"\xff"),
        )
        with self.assertRaises(UnicodeDecodeError):
            adapter.input_bytes(self.original, {"inputs": {}})


class ExtensionSourceGuardTests(unittest.TestCase):
    def setUp(self):
        self.args = argparse.Namespace(
            production_ref=REFERENCE, expected_source_fingerprint="c" * 64)
        self.report = {
            "native_source_identity": {
                "production_ref": REFERENCE, "production_fingerprint": "c" * 64,
            },
            "provenance": {
                "measured_commit": REFERENCE, "source_unchanged": True,
                "tools_unchanged": True, "source_sha256": {},
            },
            "cells": [],
        }

    def test_features_reject_wrong_source_or_tool_guards_before_artifact_use(self):
        cases = (
            ("native_source_identity", "production_ref", "0" * 40),
            ("native_source_identity", "production_fingerprint", "0" * 64),
            ("provenance", "measured_commit", "0" * 40),
            ("provenance", "source_unchanged", False),
            ("provenance", "tools_unchanged", False),
        )
        for section, key, value in cases:
            with self.subTest(section=section, key=key):
                report = copy.deepcopy(self.report)
                report[section][key] = value
                with patch.object(features, "load", return_value=report), \
                        patch.object(features, "verify") as verify, \
                        patch.object(features, "require_committed_source") as require:
                    with self.assertRaisesRegex(ValueError, "frozen source identity"):
                        features.result(ROOT / "target", {}, self.args)
                    verify.assert_not_called()
                    require.assert_not_called()

    def test_features_propagate_live_committed_source_rejection(self):
        with patch.object(features, "load", return_value=self.report), \
                patch.object(features, "require_committed_source",
                             side_effect=RuntimeError("uncommitted source")), \
                patch.object(features, "verify") as verify:
            with self.assertRaisesRegex(RuntimeError, "uncommitted source"):
                features.result(ROOT / "target", {}, self.args)
            verify.assert_not_called()

    def test_features_reject_changed_committed_adapter_source(self):
        self.report["provenance"]["source_sha256"] = {
            "benches/performance_runs/current_native_features.py": "0" * 64,
        }
        with patch.object(features, "load", return_value=self.report), \
                patch.object(features, "require_committed_source"), \
                patch.object(features, "verify") as verify:
            with self.assertRaisesRegex(ValueError, "feature source changed"):
                features.result(ROOT / "target", {}, self.args)
            verify.assert_not_called()

    def test_features_reject_empty_collection_instead_of_inventing_measurement(self):
        with patch.object(features, "load", return_value=self.report), \
                patch.object(features, "require_committed_source"), \
                patch.object(features, "verify") as verify:
            with self.assertRaisesRegex(ValueError, "exactly one original cell"):
                features.result(ROOT / "target", {}, self.args)
            verify.assert_not_called()


if __name__ == "__main__":
    unittest.main()
