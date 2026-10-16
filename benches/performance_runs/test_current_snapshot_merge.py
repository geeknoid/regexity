"""Updater regressions; synthetic profiles are fixtures, not performance evidence."""

import argparse
import copy
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import test_current_snapshot as fixtures

snapshot = fixtures.snapshot
SOURCE = fixtures.SOURCE
HASH = fixtures.HASH


class SnapshotMergeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.identity = snapshot.production_identity(SOURCE)

    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix=".snapshot-merge-", dir=fixtures.ROOT)
        self.addCleanup(temporary.cleanup)
        directory = Path(temporary.name)
        self.args = argparse.Namespace(
            source_ref=SOURCE, registry=directory / "registry.json",
            expression_registry=directory / "expression-registry.json",
            expressions=directory / "expressions.json", output=directory / "snapshot.json",
            results=[], update_expressions=False, partition_kind=None, partition_index=0,
        )
        self.original = fixtures.cell()
        self.original.update(force_backend="auto", force_operation="count")
        self.original["measurement_evidence"] = {"baseline": {
            "source_sha256": "b" * 64, "row_id": self.original["id"],
            "provenance": {"measurement": "historical only"},
        }}
        self.expressions = [{
            "expression": "a", "metadata": {"tags": ["retained"], "enabled": False},
            "benchmark": {
                "baseline": {"Ir": 100, "memberships": [self.original["id"]]},
                "current_snapshot": {"source_ref": snapshot.PIN, "status": "archived"},
                "current_snapshot_history": [{"source_ref": "older", "status": "retained"}],
            },
        }]
        self.write_registry()
        snapshot.save(self.args.expression_registry, {
            "expressions": [{"index": 0, "pattern_sha256": fixtures.digest(b"a")}],
        })
        snapshot.save(self.args.expressions, self.expressions)

    def write_registry(self):
        snapshot.save(self.args.registry, {"cells": [self.original], "inputs": {}})

    def report(self):
        row = copy.deepcopy(self.original)
        row.pop("measurement_evidence")
        row.update(
            final_regexity_ir=7, final_reference_ir=11,
            final_parity_evidence={"oracle": "same answer and ordered spans"},
            final_executable_sha256=HASH,
            final_raw_profiles={
                engine: {"Ir": metric, "sha256": HASH, "header_sha256": HASH}
                for engine, metric in (("regexity", 7), ("reference", 11))
            },
        )
        return {
            "schema": "regexity-cell-results-v1", "stage": "final",
            "source_identity": dict(
                self.identity, stage="final", approved_combined_source_ref=SOURCE,
                expected_source_fingerprint=self.identity["production_fingerprint"],
            ),
            "source_unchanged": True,
            "measurement": "actual Gungraun warmed named-region Ir; no subtraction",
            "cells": [row],
        }

    def pending(self):
        report = self.report()
        row = report["cells"][0]
        for key in tuple(row):
            if key.startswith("final_"):
                row.pop(key)
        row.update(status="pending", parity="not_run", current_regex_ir=None)
        return report

    def publish(self, *reports):
        self.args.results = []
        for index, report in enumerate(reports):
            path = self.args.output.with_name(f"report-{index}.json")
            snapshot.save(path, report)
            self.args.results.append(path)
        with patch.object(snapshot, "production_identity", return_value=self.identity):
            return snapshot.build_snapshot(self.args)

    def test_archive_has_exact_original_contract_hash_and_historical_pin(self):
        before = copy.deepcopy(self.original)
        result = self.publish()
        row = result["cells"][0]
        archive = row["archived_baseline"]
        contract = {
            key: self.original[key] for key in snapshot.CONTRACT_FIELDS if key in self.original
        }
        expected = fixtures.digest(json.dumps(
            contract, sort_keys=True, separators=(",", ":")).encode())
        self.assertEqual(archive["contract_sha256"], expected)
        self.assertEqual(archive["source_ref"], snapshot.PIN)
        self.assertTrue(snapshot.PIN.startswith("1f461"))
        self.assertEqual((archive["regexity_ir"], archive["reference_ir"]), (100, 200))
        self.assertEqual(archive["source_sha256"], "b" * 64)
        self.assertEqual(archive["row_id"], self.original["id"])
        self.assertIn("not current evidence", archive["qualification"])
        self.assertEqual(archive["modern_profile_attestation"], "not revalidated")
        self.assertEqual(self.original, before)

    def test_archived_proof_and_counters_never_become_current(self):
        self.original["measurement_evidence"]["baseline"]["native_proof"] = {"old": True}
        self.write_registry()
        result = self.publish()
        row = result["cells"][0]
        self.assertIsNone(row["final_regexity_ir"])
        self.assertIsNone(row["current_regex_ir"])
        self.assertIsNone(row["comparison"])
        self.assertNotIn("current_evidence", row)
        self.assertNotIn("native_proof", row["archived_baseline"])
        self.assertEqual(result["result_sources"], {})
        self.assertEqual(result["expressions"][0]["operations"][0]["archived_baseline"],
                         row["archived_baseline"])

    def test_current_measurement_does_not_rewrite_archived_membership(self):
        archived = self.publish()["cells"][0]["archived_baseline"]
        current = self.publish(self.report())
        self.assertEqual(current["cells"][0]["archived_baseline"], archived)
        operation = current["expressions"][0]["operations"][0]
        self.assertEqual(operation["id"], self.original["id"])
        self.assertEqual(operation["archived_baseline"], archived)
        self.assertEqual(current["summary"]["canonical_cells"], 1)

    def test_changed_canonical_contract_fields_are_rejected(self):
        changes = (
            ("id", "foreign/0/tiny/count"), ("pattern", "b"),
            ("input_sha256", "c" * 64), ("input_bytes", 4),
            ("operation", "find"), ("iterations", 2),
            ("force_backend", "pike"), ("force_operation", "find"),
        )
        for field, value in changes:
            with self.subTest(field=field):
                report = self.report()
                report["cells"][0][field] = value
                with self.assertRaises(ValueError):
                    self.publish(report)
                self.assertFalse(self.args.output.exists())

    def test_native_proof_and_reduction_metadata_survive_repeated_updates(self):
        report = self.report()
        proof = {"schema": "fixture-native-proof", "profile_sha256": HASH}
        certificate = {
            "native_proof": proof,
            "native_proof_sha256": fixtures.digest(json.dumps(proof, sort_keys=True).encode()),
            "collector_identity": {"driver_sha256": "c" * 64},
            "native_reduction": {"iterations": 4, "operation": "integer division"},
            "derived_metrics": {"regexity_ir_per_iteration": 1, "reference_ir_per_iteration": 2},
        }
        report["cells"][0].update(certificate)
        self.args.update_expressions = True
        first = self.publish(report)
        second = self.publish(report)
        for result in (first, second, snapshot.load(self.args.output)):
            evidence = result["cells"][0]["current_evidence"]
            for key, value in certificate.items():
                self.assertEqual(evidence[key], value)
            self.assertEqual(evidence["profiles"], report["cells"][0]["final_raw_profiles"])
        self.assertEqual(first, second)

    def test_replay_contexts_are_retained_under_original_artifact_digest(self):
        report = self.report()
        metadata = {
            "evidence_contexts": {"native": {"source_ref": SOURCE, "profile_sha256": HASH}},
            "reproduction": {"argv": ["python", "collector.py", "--replay"]},
            "tool_install_recipe": {"gungraun": "0.19.4"},
            "collection_options": {"warmup": True, "iterations": 4},
        }
        report.update(metadata)
        before = copy.deepcopy(report)
        result = self.publish(report)
        path = self.args.results[0]
        digest = fixtures.digest(path.read_bytes())
        self.assertEqual(set(result["result_sources"]), {digest})
        for key, value in metadata.items():
            self.assertEqual(result["result_sources"][digest][key], value)
        self.assertEqual(result["cells"][0]["current_evidence"]["source_sha256"], digest)
        self.assertEqual(snapshot.load(path), before)
        self.assertEqual(report, before)

    def test_equal_measured_reports_count_once_without_rewriting_artifacts(self):
        first = self.report()
        second = copy.deepcopy(first)
        second["reproduction"] = {"argv": ["collector.py", "--same-contract"]}
        result = self.publish(first, second)
        digests = {fixtures.digest(path.read_bytes()) for path in self.args.results}
        self.assertEqual(len(digests), 2)
        self.assertEqual(set(result["result_sources"]), digests)
        self.assertEqual(result["summary"]["comparisons"], {"win": 1})
        self.assertEqual(result["summary"]["statuses"], {"measured": 1})
        self.assertEqual(len(result["expressions"][0]["operations"]), 1)
        self.assertIn(result["cells"][0]["current_evidence"]["source_sha256"], digests)
        self.assertEqual([snapshot.load(path) for path in self.args.results], [first, second])

    def test_measured_supersedes_pending_in_both_report_orders(self):
        for measured_first in (False, True):
            with self.subTest(measured_first=measured_first):
                measured, pending = self.report(), self.pending()
                reports = (measured, pending) if measured_first else (pending, measured)
                result = self.publish(*reports)
                measured_path = self.args.results[0 if measured_first else 1]
                digest = fixtures.digest(measured_path.read_bytes())
                row = result["cells"][0]
                self.assertEqual(result["summary"]["comparisons"], {"win": 1})
                self.assertEqual((row["final_regexity_ir"], row["current_regex_ir"]), (7, 11))
                self.assertEqual(row["current_evidence"]["source_sha256"], digest)
                self.assertEqual(row["current_evidence"]["profiles"],
                                 measured["cells"][0]["final_raw_profiles"])
                self.assertEqual(snapshot.load(measured_path), measured)

    def test_conflicting_measured_counters_reject_in_both_orders(self):
        for engine, field in (("regexity", "final_regexity_ir"),
                              ("reference", "final_reference_ir")):
            for reverse in (False, True):
                with self.subTest(engine=engine, reverse=reverse):
                    first, second = self.report(), self.report()
                    second["cells"][0][field] += 1
                    second["cells"][0]["final_raw_profiles"][engine]["Ir"] += 1
                    reports = (second, first) if reverse else (first, second)
                    with self.assertRaises(ValueError):
                        self.publish(*reports)
                    self.assertFalse(self.args.output.exists())

    def test_duplicate_measured_contract_mismatch_is_not_hidden_by_selection(self):
        for field, value in (("pattern", "b"), ("operation", "find"),
                             ("input_sha256", "c" * 64), ("force_backend", "pike"),
                             ("force_operation", "find")):
            with self.subTest(field=field):
                first, second = self.report(), self.report()
                second["cells"][0][field] = value
                with self.assertRaises(ValueError):
                    self.publish(first, second)
                self.assertFalse(self.args.output.exists())

    def test_invalid_source_identity_is_rejected_even_if_later_report_is_valid(self):
        for field, value in (("production_ref", snapshot.PIN),
                             ("production_fingerprint", "c" * 64)):
            with self.subTest(field=field):
                invalid = self.report()
                invalid["source_identity"][field] = value
                with self.assertRaises(ValueError):
                    self.publish(invalid, self.report())
                self.assertFalse(self.args.output.exists())

    def test_invalid_profiles_are_rejected_even_if_later_report_is_valid(self):
        invalid = self.report()
        invalid["cells"][0]["final_raw_profiles"]["regexity"]["header_sha256"] = "invalid"
        with self.assertRaises(ValueError):
            self.publish(invalid, self.report())
        self.assertFalse(self.args.output.exists())

    def test_same_native_target_reached_by_id_and_keys_is_not_double_counted(self):
        self.original.update(family="native", native_key="fixture-native")
        self.write_registry()
        report = self.report()
        report["cells"][0]["baseline_keys"] = ["fixture-native", "fixture-native"]
        result = self.publish(report, copy.deepcopy(report))
        self.assertEqual(result["summary"]["canonical_cells"], 1)
        self.assertEqual(result["summary"]["comparisons"], {"win": 1})
        self.assertEqual(result["cells"][0]["native_key"], "fixture-native")
        self.assertEqual(len(result["expressions"][0]["operations"]), 1)

    def test_actual_raw_ir_is_kept_separate_from_integer_division(self):
        report = self.report()
        row = report["cells"][0]
        row["native_reduction"] = {"iterations": 4, "operation": "integer division"}
        row["derived_metrics"] = {"regexity_ir_per_iteration": 1, "reference_ir_per_iteration": 2}
        result = self.publish(report)
        output = result["cells"][0]
        self.assertEqual((output["final_regexity_ir"], output["current_regex_ir"]), (7, 11))
        self.assertEqual(output["current_evidence"]["profiles"]["regexity"]["Ir"], 7)
        self.assertEqual(output["current_evidence"]["native_reduction"], row["native_reduction"])
        self.assertEqual(output["current_evidence"]["derived_metrics"], row["derived_metrics"])

    def test_reduced_counters_cannot_replace_actual_raw_ir(self):
        report = self.report()
        row = report["cells"][0]
        row.update(final_regexity_ir=1, final_reference_ir=2)
        row["native_reduction"] = {"iterations": 4, "operation": "integer division"}
        with self.assertRaises(ValueError):
            self.publish(report)
        self.assertFalse(self.args.output.exists())

    def test_normalized_profiles_cannot_hide_a_contradictory_raw_profile(self):
        report = self.report()
        row = report["cells"][0]
        row["native_profiles"] = copy.deepcopy(row["final_raw_profiles"])
        row.update(final_regexity_ir=1, final_reference_ir=2)
        row["final_raw_profiles"]["regexity"]["Ir"] = 1
        row["final_raw_profiles"]["reference"]["Ir"] = 2
        row["native_reduction"] = {"iterations": 4, "operation": "integer division"}
        with self.assertRaises(ValueError):
            self.publish(report)
        self.assertFalse(self.args.output.exists())

    def test_every_profile_alias_rejects_conflicting_counters_and_identities(self):
        for field in snapshot.PROFILE_FIELDS[1:]:
            for engine in ("regexity", "reference"):
                for key, value in (("Ir", 999), ("sha256", "b" * 64),
                                   ("header_sha256", "c" * 64)):
                    with self.subTest(field=field, engine=engine, key=key):
                        report = self.report()
                        row = report["cells"][0]
                        row[field] = copy.deepcopy(row["final_raw_profiles"])
                        row[field][engine][key] = value
                        with self.assertRaises(ValueError):
                            self.publish(report)
                        self.assertFalse(self.args.output.exists())

    def test_compatible_profile_aliases_preserve_raw_and_derived_metrics(self):
        report = self.report()
        row = report["cells"][0]
        for field in snapshot.PROFILE_FIELDS[1:]:
            row[field] = copy.deepcopy(row["final_raw_profiles"])
            for profile in row[field].values():
                profile["profile_sha256"] = profile.pop("sha256")
        row["native_reduction"] = {"iterations": 4, "operation": "integer division"}
        row["derived_metrics"] = {"regexity_ir_per_iteration": 1, "reference_ir_per_iteration": 2}
        before = copy.deepcopy(report)
        result = self.publish(report)
        output = result["cells"][0]
        self.assertEqual((output["final_regexity_ir"], output["current_regex_ir"]), (7, 11))
        self.assertEqual(output["current_evidence"]["profiles"], row["final_raw_profiles"])
        self.assertEqual(output["current_evidence"]["derived_metrics"], row["derived_metrics"])
        self.assertEqual(report, before)

    def test_present_profile_aliases_must_be_complete(self):
        for field in snapshot.PROFILE_FIELDS[1:]:
            for profiles in (None, {}, {"regexity": {"Ir": 7, "sha256": HASH}}):
                with self.subTest(field=field, profiles=profiles):
                    report = self.report()
                    report["cells"][0][field] = profiles
                    with self.assertRaises(ValueError):
                        self.publish(report)
                    self.assertFalse(self.args.output.exists())

    def test_profile_digest_spellings_cannot_contradict_each_other(self):
        report = self.report()
        report["cells"][0]["final_raw_profiles"]["regexity"]["profile_sha256"] = "b" * 64
        with self.assertRaises(ValueError):
            self.publish(report)
        self.assertFalse(self.args.output.exists())

    def test_normalization_cannot_replace_contradictory_provenance(self):
        for field in ("provenance", "final_provenance"):
            for key, value in (
                    ("production_ref", snapshot.PIN),
                    ("production_fingerprint", "b" * 64),
                    ("source_identity_sha256", "b" * 64),
                    ("profile_sha256", {"regexity": "b" * 64, "reference": HASH}),
                    ("executables", {"native": "b" * 64})):
                with self.subTest(field=field, key=key):
                    report = self.report()
                    report["cells"][0][field] = {key: value}
                    with self.assertRaises(ValueError):
                        self.publish(report)
                    self.assertFalse(self.args.output.exists())

    def test_compatible_provenance_preserves_equivalent_executable_names(self):
        report = self.report()
        row = report["cells"][0]
        row["provenance"] = {
            "production_ref": SOURCE,
            "production_fingerprint": self.identity["production_fingerprint"],
            "profile_sha256": {"regexity": HASH, "reference": HASH},
            "executables": {"paired": HASH},
        }
        result = self.publish(report)
        self.assertEqual(result["summary"]["comparisons"], {"win": 1})

    def test_update_retains_metadata_baseline_and_history_without_duplicate_entries(self):
        self.args.update_expressions = True
        self.publish(self.report())
        first = snapshot.load(self.args.expressions)
        self.publish(self.report())
        second = snapshot.load(self.args.expressions)
        self.assertEqual(first, second)
        self.assertEqual(first[0]["metadata"], self.expressions[0]["metadata"])
        self.assertEqual(first[0]["benchmark"]["baseline"],
                         self.expressions[0]["benchmark"]["baseline"])
        self.assertEqual(first[0]["benchmark"]["current_snapshot_history"],
                         self.expressions[0]["benchmark"]["current_snapshot_history"]
                         + [self.expressions[0]["benchmark"]["current_snapshot"]])


if __name__ == "__main__":
    unittest.main()
