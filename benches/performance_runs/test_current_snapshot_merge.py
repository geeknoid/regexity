"""Updater regressions; synthetic profiles are fixtures, not performance evidence."""

import argparse
import copy
from itertools import combinations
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


class SnapshotMergeTests(fixtures.SourceFixture):
    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        global SOURCE
        SOURCE = fixtures.SOURCE

    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix=".snapshot-merge-", dir=snapshot.ROOT)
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

    def publish_real(self, report):
        path = self.args.output.with_name("report-real.json")
        snapshot.save(path, report)
        self.args.results = [path]
        return snapshot.build_snapshot(self.args)

    def reject_real(self, report):
        before = copy.deepcopy(report)
        expressions = self.args.expressions.read_bytes()
        with self.assertRaises(ValueError):
            snapshot.validate_report(report, SOURCE)
        with self.assertRaises(ValueError):
            self.publish_real(report)
        self.assertFalse(self.args.output.exists())
        self.assertEqual(self.args.expressions.read_bytes(), expressions)
        self.assertEqual(report, before)

    @staticmethod
    def set_executable_alias(row, field, digest):
        row[field] = digest if field.endswith("_sha256") else {"sha256": digest}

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

    def test_real_final_scalar_aliases_reject_conflicts_and_invalid_values(self):
        for field in ("final_regexity_ir", "final_reference_ir", "final_current_regex_ir"):
            for value in (999, -1, True, 11.0, "11", None):
                with self.subTest(field=field, value=value):
                    report = self.report()
                    report["cells"][0][field] = value
                    self.reject_real(report)

    def test_real_equal_final_aliases_and_reference_fallback_preserve_historical_ir(self):
        for fallback, zero in ((False, False), (True, False), (False, True)):
            with self.subTest(fallback=fallback, zero=zero):
                report = self.report()
                row = report["cells"][0]
                row["final_current_regex_ir"] = row["final_reference_ir"]
                if fallback:
                    row.pop("final_reference_ir")
                if zero:
                    row.update(final_regexity_ir=0, final_reference_ir=0,
                               final_current_regex_ir=0)
                    for profile in row["final_raw_profiles"].values():
                        profile["Ir"] = 0
                before = copy.deepcopy(report)
                normalized = snapshot.validate_report(report, SOURCE)["cells"][0]
                result = self.publish_real(report)
                current = result["cells"][0]
                expected = (0, 0) if zero else (7, 11)
                self.assertEqual((normalized["final_regexity_ir"],
                                  normalized["final_reference_ir"]), expected)
                self.assertEqual((current["final_regexity_ir"],
                                  current["current_regex_ir"]), expected)
                self.assertEqual(current["archived_baseline"]["reference_ir"], 200)
                self.assertEqual(current["current_evidence"]["profiles"],
                                 row["final_raw_profiles"])
                self.assertEqual(report, before)

    def test_real_null_final_aliases_require_a_genuinely_unmeasured_row(self):
        for value in (999, -1, True, "11"):
            with self.subTest(value=value):
                report = self.pending()
                report["cells"][0].update(
                    final_regexity_ir=None, final_reference_ir=None,
                    final_current_regex_ir=value,
                )
                self.reject_real(report)
        report = self.pending()
        report["cells"][0].update(
            final_regexity_ir=None, final_reference_ir=None, final_current_regex_ir=None,
        )
        snapshot.validate_report(report, SOURCE)
        current = self.publish_real(report)["cells"][0]
        self.assertIsNone(current["final_regexity_ir"])
        self.assertIsNone(current["current_regex_ir"])
        self.assertIsNone(current["comparison"])
        self.assertEqual((current["status"], current["parity"]), ("pending", "not_run"))
        self.assertNotIn("profiles", current.get("current_evidence", {}))

    def test_real_all_six_executable_alias_conflict_pairs_reject(self):
        fields = ("final_executable_sha256", "executable_sha256",
                  "final_executable", "executable_record")
        for first, second in combinations(fields, 2):
            with self.subTest(first=first, second=second):
                report = self.report()
                row = report["cells"][0]
                row.pop("final_executable_sha256")
                self.set_executable_alias(row, first, HASH)
                self.set_executable_alias(row, second, "b" * 64)
                self.reject_real(report)

    def test_real_every_executable_alias_rejects_invalid_hidden_digests(self):
        for field in ("final_executable_sha256", "executable_sha256",
                      "final_executable", "executable_record"):
            for value in (None, "", "invalid", "A" * 64, "a" * 63, 7, True):
                with self.subTest(field=field, value=value):
                    report = self.report()
                    self.set_executable_alias(report["cells"][0], field, value)
                    self.reject_real(report)
        for field in ("final_executable", "executable_record"):
            for value in (None, [], {}, "invalid"):
                with self.subTest(field=field, record=value):
                    report = self.report()
                    report["cells"][0][field] = value
                    self.reject_real(report)

    def test_real_standalone_and_equal_executable_aliases_accept_equivalent_labels(self):
        fields = ("final_executable_sha256", "executable_sha256",
                  "final_executable", "executable_record")
        for aliases in tuple((field,) for field in fields) + (fields,):
            with self.subTest(aliases=aliases):
                report = self.report()
                row = report["cells"][0]
                row.pop("final_executable_sha256")
                for field in aliases:
                    self.set_executable_alias(row, field, HASH)
                row["provenance"] = {"executables": {"paired": HASH}}
                row["final_provenance"] = {"executables": {"native": HASH}}
                normalized = snapshot.validate_report(report, SOURCE)["cells"][0]
                result = self.publish_real(report)
                self.assertEqual(normalized["provenance"]["executables"], {"native": HASH})
                self.assertEqual(result["summary"]["comparisons"], {"win": 1})
                self.assertEqual(result["cells"][0]["current_evidence"]["provenance"]
                                 ["executables"], {"native": HASH})

    def test_real_executable_aliases_must_match_both_original_provenances(self):
        for field in ("provenance", "final_provenance"):
            for executables in ({"paired": "b" * 64}, {"paired": "invalid"},
                                {"paired": HASH, "reference": "b" * 64}, {}, None):
                with self.subTest(field=field, executables=executables):
                    report = self.report()
                    report["cells"][0][field] = {"executables": executables}
                    self.reject_real(report)
        report = self.report()
        row = report["cells"][0]
        row.pop("final_executable_sha256")
        row["provenance"] = {"executables": {"regexity": HASH, "reference": "c" * 64}}
        row["final_provenance"] = {"executables": {"regexity": HASH, "reference": "b" * 64}}
        self.reject_real(report)

    def test_real_distinct_engine_executables_preserve_multiple_identities(self):
        report = self.report()
        row = report["cells"][0]
        row.pop("final_executable_sha256")
        executables = {"regexity": HASH, "reference": "b" * 64}
        row["provenance"] = {"executables": executables}
        row["final_provenance"] = {"executables": {
            "ours": HASH, "other": "b" * 64,
        }}
        before = copy.deepcopy(report)
        normalized = snapshot.validate_report(report, SOURCE)["cells"][0]
        result = self.publish_real(report)
        self.assertEqual(set(normalized["provenance"]["executables"].values()),
                         set(executables.values()))
        self.assertEqual(result["summary"]["comparisons"], {"win": 1})
        self.assertEqual(set(result["cells"][0]["current_evidence"]["provenance"]
                             ["executables"].values()), set(executables.values()))
        self.assertEqual(report, before)

    def test_real_all_profile_hash_maps_reject_merge_overrides(self):
        invalid = (
            None, {}, [], "not-a-map", True,
            {"regexity": "invalid"},
            {"regexity": "b" * 64, "reference": HASH},
            {"regexity": HASH, "reference": "b" * 64},
            {"regexity": "b" * 64, "reference": "c" * 64},
            {"regexity": HASH, "reference": HASH, "extra": "invalid"},
        )
        for field in ("profile_sha256", "provenance", "final_provenance"):
            for hashes in invalid:
                with self.subTest(field=field, hashes=hashes):
                    report = self.report()
                    row = report["cells"][0]
                    row[field] = hashes if field == "profile_sha256" else {
                        "profile_sha256": hashes,
                    }
                    self.reject_real(report)

    def test_real_equal_profile_hash_maps_preserve_raw_ir_and_derived_labels(self):
        report = self.report()
        row = report["cells"][0]
        hashes = {"regexity": HASH, "reference": HASH}
        row["profile_sha256"] = dict(hashes)
        row["provenance"] = {"profile_sha256": dict(hashes)}
        row["final_provenance"] = {"profile_sha256": dict(hashes)}
        row["native_reduction"] = {"iterations": 4, "operation": "integer division"}
        row["derived_metrics"] = {"regexity_ir_per_iteration": 1, "reference_ir_per_iteration": 2}
        before = copy.deepcopy(report)
        normalized = snapshot.validate_report(report, SOURCE)["cells"][0]
        result = self.publish_real(report)
        current = result["cells"][0]
        evidence = current["current_evidence"]
        self.assertEqual(normalized["provenance"]["profile_sha256"], hashes)
        self.assertEqual(evidence["provenance"]["profile_sha256"], hashes)
        self.assertEqual(evidence["profiles"], row["final_raw_profiles"])
        self.assertEqual((current["final_regexity_ir"], current["current_regex_ir"]), (7, 11))
        self.assertEqual(evidence["derived_metrics"], row["derived_metrics"])
        self.assertEqual(evidence["native_reduction"], row["native_reduction"])
        self.assertEqual(report, before)

    def test_real_all_current_source_context_aliases_reject_shadowed_identities(self):
        fields = ("native_source_identity", "source_identity", "identity")
        changes = (
            ("production_ref", snapshot.PIN), ("frozen_production_ref", snapshot.PIN),
            ("production_fingerprint", "b" * 64),
            ("source_fingerprint_sha256", "b" * 64),
            ("expected_source_fingerprint_sha256", "b" * 64),
            ("approved_combined_source_ref", snapshot.PIN),
            ("comparison_stage", "baseline"), ("source_unchanged", False),
            ("source_sha256", {}),
        )
        for first, second in combinations(fields, 2):
            for key, value in changes:
                with self.subTest(first=first, second=second, key=key):
                    report = self.report()
                    context = report.pop("source_identity")
                    report[first] = copy.deepcopy(context)
                    report[second] = dict(context, **{key: value})
                    self.reject_real(report)
        for field in ("production_ref", "source_ref"):
            report = self.report()
            report[field] = snapshot.PIN
            self.reject_real(report)

    def test_real_current_source_context_aliases_preserve_collector_metadata(self):
        for field in ("native_source_identity", "source_identity", "identity", "provenance"):
            with self.subTest(standalone=field):
                standalone = self.report()
                alias = standalone.pop("source_identity")
                alias["frozen_production_ref"] = alias.pop("production_ref")
                alias["source_fingerprint_sha256"] = alias.pop("production_fingerprint")
                alias["expected_source_fingerprint_sha256"] = alias.pop(
                    "expected_source_fingerprint")
                standalone[field] = alias
                snapshot.validate_report(standalone, SOURCE)
                result = self.publish_real(standalone)
                self.assertEqual(result["summary"]["comparisons"], {"win": 1})
        report = self.report()
        context = report["source_identity"]
        context["frozen_production_ref"] = SOURCE
        context["source_fingerprint_sha256"] = self.identity["production_fingerprint"]
        context["expected_source_fingerprint_sha256"] = self.identity["production_fingerprint"]
        report["native_source_identity"] = dict(context, tools={"collector": "native"})
        report["identity"] = dict(context, environment={"collector": "other"})
        report.update(production_ref=SOURCE, source_ref=SOURCE)
        source = next(iter(self.identity["source_sha256"]))
        report["provenance"] = {
            "frozen_production_ref": SOURCE,
            "source_fingerprint_sha256": self.identity["production_fingerprint"],
            "source_sha256": {source: self.identity["source_sha256"][source]},
        }
        before = copy.deepcopy(report)
        snapshot.validate_report(report, SOURCE)
        result = self.publish_real(report)
        self.assertEqual(result["summary"]["comparisons"], {"win": 1})
        self.assertEqual(result["cells"][0]["archived_baseline"]["reference_ir"], 200)
        self.assertEqual(report, before)

    def test_real_row_current_source_contexts_reject_inline_and_compacted_conflicts(self):
        for location in ("source_identity", "source_identity_ref", "context_ref"):
            for key, value in (
                    ("production_ref", snapshot.PIN),
                    ("source_fingerprint_sha256", "b" * 64),
                    ("source_sha256", {next(iter(self.identity["source_sha256"])): "b" * 64})):
                with self.subTest(location=location, key=key):
                    report = self.report()
                    row = report["cells"][0]
                    context = dict(report["source_identity"], **{key: value})
                    digest = fixtures.digest(json.dumps(context, sort_keys=True).encode())
                    if location == "source_identity":
                        row[location] = context
                    else:
                        report["evidence_contexts"] = {digest: context}
                        if location == "context_ref":
                            row["provenance"] = {location: digest}
                        else:
                            row[location] = digest
                    self.reject_real(report)

    def test_real_row_current_source_claims_reject_contradictions(self):
        changes = (
            ("production_ref", snapshot.PIN), ("frozen_production_ref", snapshot.PIN),
            ("source_ref", snapshot.PIN), ("approved_combined_source_ref", snapshot.PIN),
            ("production_fingerprint", "b" * 64),
            ("source_fingerprint_sha256", "b" * 64),
            ("expected_source_fingerprint", "b" * 64),
            ("expected_source_fingerprint_sha256", "b" * 64),
            ("stage", "baseline"), ("comparison_stage", "baseline"),
            ("source_unchanged", False),
            ("source_sha256", {next(iter(self.identity["source_sha256"])): "b" * 64}),
            ("source_identity_sha256", HASH),
        )
        for pending in (False, True):
            for key, value in changes:
                with self.subTest(pending=pending, key=key):
                    report = self.pending() if pending else self.report()
                    report["cells"][0][key] = value
                    self.reject_real(report)

    def test_real_matching_row_source_claims_preserve_historical_fields(self):
        report = self.report()
        row = report["cells"][0]
        row.update(
            production_ref=SOURCE, frozen_production_ref=SOURCE, source_ref=SOURCE,
            approved_combined_source_ref=SOURCE,
            production_fingerprint=self.identity["production_fingerprint"],
            source_fingerprint_sha256=self.identity["production_fingerprint"],
            expected_source_fingerprint=self.identity["production_fingerprint"],
            expected_source_fingerprint_sha256=self.identity["production_fingerprint"],
            stage="final", comparison_stage="final", source_unchanged=True,
            source_sha256="c" * 64, baseline_source_ref=snapshot.PIN,
            historical_source_identity={"production_ref": snapshot.PIN},
        )
        before = copy.deepcopy(report)
        normalized = snapshot.validate_report(report, SOURCE)
        digest = fixtures.digest(json.dumps(report["source_identity"], sort_keys=True).encode())
        self.assertEqual(normalized["cells"][0]["provenance"]["source_identity_sha256"], digest)
        result = self.publish_real(report)
        evidence = result["cells"][0]["current_evidence"]
        self.assertEqual(evidence["provenance"]["source_identity_sha256"], digest)
        self.assertEqual(result["evidence_contexts"][digest], report["source_identity"])
        self.assertEqual(result["summary"]["comparisons"], {"win": 1})
        self.assertEqual(result["cells"][0]["archived_baseline"]["source_ref"], snapshot.PIN)
        self.assertEqual(report, before)

    def test_real_row_collector_identity_hashes_accept_inline_and_compacted_contexts(self):
        for compacted in (False, True):
            with self.subTest(compacted=compacted):
                report = self.report()
                row = report["cells"][0]
                context = copy.deepcopy(report["source_identity"])
                context["tools"] = {"collector": "independent"}
                context["environment"] = {"mode": "fixture"}
                context["source_sha256"]["tools/fixture-collector.py"] = "b" * 64
                digest = fixtures.digest(json.dumps(context, sort_keys=True).encode())
                shared = {"source_sha256": {
                    next(iter(self.identity["source_sha256"])):
                        next(iter(self.identity["source_sha256"].values())),
                }, "tools": {"collector": "independent"}}
                shared_digest = fixtures.digest(json.dumps(shared, sort_keys=True).encode())
                report["evidence_contexts"] = {shared_digest: shared}
                if compacted:
                    report["evidence_contexts"][digest] = context
                    row["source_identity_ref"] = digest
                else:
                    row["source_identity"] = context
                row["provenance"] = {
                    "source_identity_sha256": digest, "context_ref": shared_digest,
                    "source_sha256": "c" * 64,
                }
                row["baseline_source_ref"] = snapshot.PIN
                row["historical_source_identity"] = {"production_ref": snapshot.PIN}
                before = copy.deepcopy(report)
                normalized = snapshot.validate_report(report, SOURCE)
                self.assertEqual(normalized["cells"][0]["provenance"]
                                 ["source_identity_sha256"], digest)
                self.assertEqual(normalized["evidence_contexts"][digest], context)
                self.args.update_expressions = True
                result = self.publish_real(report)
                self.assertEqual(result["summary"]["comparisons"], {"win": 1})
                self.assertEqual(result["cells"][0]["archived_baseline"]["reference_ir"], 200)
                for published in (result, snapshot.load(self.args.output)):
                    evidence = published["cells"][0]["current_evidence"]
                    self.assertEqual(evidence["provenance"]["source_identity_sha256"], digest)
                    self.assertEqual(published["evidence_contexts"][digest], context)
                    self.assertEqual(evidence["provenance"]["context_ref"], shared_digest)
                    self.assertEqual(published["evidence_contexts"][shared_digest], shared)
                    self.assertEqual(published["expressions"][0]["operations"][0]
                                     ["current_evidence"], evidence)
                self.assertEqual(report, before)

    def test_real_opaque_collector_context_preserves_metadata_and_source_binding(self):
        for field in ("provenance", "final_provenance"):
            with self.subTest(field=field):
                report = self.report()
                collector = {
                    "tools": {"runner": "old-runner"},
                    "versions": {"collector": "legacy"},
                    "source_sha256": {"tools/fixture-collector.py": "c" * 64},
                }
                report["evidence_contexts"] = {"old-context": collector}
                report["cells"][0][field] = {"context_ref": "old-context"}
                before = copy.deepcopy(report)
                digest = fixtures.digest(json.dumps(
                    report["source_identity"], sort_keys=True).encode())
                normalized = snapshot.validate_report(report, SOURCE)
                self.assertEqual(normalized["evidence_contexts"]["old-context"], collector)
                self.assertEqual(normalized["evidence_contexts"][digest],
                                 report["source_identity"])
                self.args.update_expressions = True
                result = self.publish_real(report)
                for published in (result, snapshot.load(self.args.output)):
                    evidence = published["cells"][0]["current_evidence"]
                    self.assertEqual(evidence["provenance"]["context_ref"], "old-context")
                    self.assertEqual(evidence["provenance"]["source_identity_sha256"], digest)
                    self.assertEqual(published["evidence_contexts"]["old-context"], collector)
                    self.assertEqual(published["evidence_contexts"][digest],
                                     report["source_identity"])
                    self.assertEqual(published["cells"][0]["archived_baseline"]
                                     ["reference_ir"], 200)
                    self.assertEqual(published["expressions"][0]["operations"][0]
                                     ["current_evidence"], evidence)
                self.assertEqual(report, before)

    def test_real_opaque_collector_context_cannot_replace_explicit_source_identity(self):
        for location in ("source_identity_ref", "source_identity_sha256", "production_ref"):
            with self.subTest(location=location):
                report = self.report()
                report["evidence_contexts"] = {
                    "old-context": {"tools": {"runner": "old-runner"}},
                }
                row = report["cells"][0]
                row["provenance"] = {"context_ref": "old-context"}
                if location == "source_identity_sha256":
                    row["provenance"][location] = "old-context"
                else:
                    row[location] = "old-context"
                self.reject_real(report)

    def test_real_conflicting_opaque_collector_contexts_reject_in_both_orders(self):
        reports = []
        for runner in ("collector-A", "collector-B"):
            report = self.report()
            report["evidence_contexts"] = {
                "old-context": {"tools": {"runner": runner}},
            }
            report["cells"][0]["provenance"] = {"context_ref": "old-context"}
            normalized = snapshot.validate_report(report, SOURCE)
            self.assertEqual(normalized["cells"][0]["status"], "measured")
            self.assertEqual(normalized["evidence_contexts"]["old-context"],
                             report["evidence_contexts"]["old-context"])
            reports.append(report)
        before = copy.deepcopy(reports)
        expressions = self.args.expressions.read_bytes()
        self.args.update_expressions = True
        for reverse in (False, True):
            with self.subTest(reverse=reverse):
                ordered = list(reversed(reports)) if reverse else reports
                self.args.results = []
                for index, report in enumerate(ordered):
                    path = self.args.output.with_name(f"conflicting-collector-{index}.json")
                    snapshot.save(path, report)
                    self.args.results.append(path)
                with self.assertRaisesRegex(ValueError, "conflicting evidence context"):
                    snapshot.build_snapshot(self.args)
                self.assertFalse(self.args.output.exists())
                self.assertEqual(self.args.expressions.read_bytes(), expressions)
                self.assertEqual([snapshot.load(path) for path in self.args.results], ordered)
        self.assertEqual(reports, before)

    def test_real_equal_opaque_collector_contexts_publish_all_cells_in_both_orders(self):
        second = copy.deepcopy(self.original)
        second["id"] = "corpus_losses/0/other/count"
        snapshot.save(self.args.registry, {"cells": [self.original, second], "inputs": {}})
        collector = {"tools": {"runner": "collector-A"}, "versions": {"collector": "legacy"}}
        reports = []
        for index in range(2):
            report = self.report()
            report["evidence_contexts"] = {"old-context": copy.deepcopy(collector)}
            report["reproduction"] = {"argv": ["collector.py", f"--run={index}"]}
            row = report["cells"][0]
            row["provenance"] = {"context_ref": "old-context"}
            report["cells"].append(dict(copy.deepcopy(row), id=second["id"]))
            normalized = snapshot.validate_report(report, SOURCE)
            self.assertEqual([cell["status"] for cell in normalized["cells"]],
                             ["measured", "measured"])
            reports.append(report)
        before = copy.deepcopy(reports)
        identity_digest = fixtures.digest(json.dumps(
            reports[0]["source_identity"], sort_keys=True).encode())
        self.args.update_expressions = True
        for reverse in (False, True):
            with self.subTest(reverse=reverse):
                ordered = list(reversed(reports)) if reverse else reports
                self.args.results = []
                for index, report in enumerate(ordered):
                    path = self.args.output.with_name(f"equal-collector-{index}.json")
                    snapshot.save(path, report)
                    self.args.results.append(path)
                digests = {fixtures.digest(path.read_bytes()) for path in self.args.results}
                self.assertEqual(len(digests), 2)
                result = snapshot.build_snapshot(self.args)
                for published in (result, snapshot.load(self.args.output)):
                    self.assertEqual(published["summary"]["canonical_cells"], 2)
                    self.assertEqual(published["summary"]["statuses"], {"measured": 2})
                    self.assertEqual(published["summary"]["comparisons"], {"win": 2})
                    self.assertEqual(set(published["result_sources"]), digests)
                    self.assertEqual(published["evidence_contexts"]["old-context"], collector)
                    self.assertEqual(published["evidence_contexts"][identity_digest],
                                     reports[0]["source_identity"])
                    self.assertEqual({cell["id"] for cell in published["cells"]},
                                     {self.original["id"], second["id"]})
                    for cell in published["cells"]:
                        self.assertEqual((cell["final_regexity_ir"], cell["current_regex_ir"]),
                                         (7, 11))
                        evidence = cell["current_evidence"]
                        bindings = [evidence, *evidence["equivalent_measurement_evidence"]]
                        self.assertEqual(len(bindings), 2)
                        self.assertEqual({binding["source_sha256"] for binding in bindings},
                                         digests)
                        for binding in bindings:
                            self.assertEqual(binding["row_id"], cell["id"])
                            self.assertEqual(binding["provenance"]["context_ref"], "old-context")
                            self.assertEqual(binding["provenance"]["source_identity_sha256"],
                                             identity_digest)
                            self.assertEqual(binding["profiles"],
                                             reports[0]["cells"][0]["final_raw_profiles"])
                    operations = published["expressions"][0]["operations"]
                    self.assertEqual({operation["id"] for operation in operations},
                                     {self.original["id"], second["id"]})
                    for operation in operations:
                        cell = next(cell for cell in published["cells"]
                                    if cell["id"] == operation["id"])
                        self.assertEqual(operation["current_evidence"], cell["current_evidence"])
                self.assertEqual([snapshot.load(path) for path in self.args.results], ordered)
                persisted = snapshot.load(self.args.expressions)[0]["benchmark"]["current_snapshot"]
                self.assertEqual(persisted["operations"], result["expressions"][0]["operations"])
        self.assertEqual(reports, before)

    def test_real_opaque_collector_context_rejects_contradictory_current_source_claims(self):
        source = next(iter(self.identity["source_sha256"]))
        for field in ("provenance", "final_provenance"):
            for key, value in (
                    ("production_ref", snapshot.PIN),
                    ("source_fingerprint_sha256", "b" * 64),
                    ("source_sha256", {source: "b" * 64}),
                    ("source_unchanged", False),
                    ("stage", "baseline")):
                with self.subTest(field=field, key=key):
                    report = self.report()
                    report["evidence_contexts"] = {
                        "old-context": {"tools": {"runner": "old-runner"}, key: value},
                    }
                    report["cells"][0][field] = {"context_ref": "old-context"}
                    self.reject_real(report)

    def test_real_profile_source_attestations_bind_actual_row_not_report_identity(self):
        for compacted in (False, True):
            for field in snapshot.PROFILE_FIELDS:
                with self.subTest(compacted=compacted, field=field):
                    report = self.report()
                    context = dict(report["source_identity"], tools={"runner": "row-collector"})
                    digest = fixtures.digest(json.dumps(context, sort_keys=True).encode())
                    report_digest = fixtures.digest(json.dumps(
                        report["source_identity"], sort_keys=True).encode())
                    self.assertNotEqual(digest, report_digest)
                    row = report["cells"][0]
                    if compacted:
                        report["evidence_contexts"] = {digest: context}
                        row["source_identity_ref"] = digest
                    else:
                        row["source_identity"] = context
                    row[field] = copy.deepcopy(row["final_raw_profiles"])
                    for profile in row[field].values():
                        profile["source_identity_sha256"] = digest
                    before = copy.deepcopy(report)
                    normalized = snapshot.validate_report(report, SOURCE)
                    self.assertEqual(normalized["cells"][0]["provenance"]
                                     ["source_identity_sha256"], digest)
                    result = self.publish_real(report)
                    for published in (result, snapshot.load(self.args.output)):
                        evidence = published["cells"][0]["current_evidence"]
                        self.assertEqual(evidence["provenance"]
                                         ["source_identity_sha256"], digest)
                        self.assertEqual(published["evidence_contexts"][digest], context)
                        self.assertEqual(published["cells"][0]["final_regexity_ir"], 7)
                        self.assertEqual(published["cells"][0]["current_regex_ir"], 11)
                    self.assertEqual(report, before)

    def test_real_profile_source_attestations_reject_invalid_or_foreign_row_bindings(self):
        for field in snapshot.PROFILE_FIELDS:
            for engine in ("regexity", "reference"):
                for value_kind in ("null", "malformed", "foreign", "report"):
                    with self.subTest(field=field, engine=engine, value=value_kind):
                        report = self.report()
                        context = dict(report["source_identity"], tools={"runner": "row-collector"})
                        digest = fixtures.digest(json.dumps(context, sort_keys=True).encode())
                        report_digest = fixtures.digest(json.dumps(
                            report["source_identity"], sort_keys=True).encode())
                        self.assertNotEqual(digest, report_digest)
                        report["evidence_contexts"] = {digest: context}
                        row = report["cells"][0]
                        row["source_identity_ref"] = digest
                        row[field] = copy.deepcopy(row["final_raw_profiles"])
                        row[field][engine]["source_identity_sha256"] = {
                            "null": None, "malformed": "invalid",
                            "foreign": "b" * 64, "report": report_digest,
                        }[value_kind]
                        self.reject_real(report)

    def test_real_equivalent_collectors_publish_each_verified_source_binding(self):
        reports = []
        expected = {}
        for compacted in (False, True):
            report = self.report()
            context = dict(report["source_identity"], tools={"collector": str(compacted)})
            digest = fixtures.digest(json.dumps(context, sort_keys=True).encode())
            row = report["cells"][0]
            row["provenance"] = {"source_identity_sha256": digest}
            if compacted:
                row["source_identity_ref"] = digest
                report["evidence_contexts"] = {digest: context}
            else:
                row["source_identity"] = context
            reports.append(report)
            expected[digest] = context
        before = copy.deepcopy(reports)
        for ordered in (reports, list(reversed(reports))):
            self.args.results = []
            artifact_contexts = {}
            for index, report in enumerate(ordered):
                path = self.args.output.with_name(f"collector-{index}.json")
                snapshot.save(path, report)
                self.args.results.append(path)
                digest = fixtures.digest(json.dumps(
                    report["source_identity"], sort_keys=True).encode())
                row = report["cells"][0]
                row_digest = row["provenance"]["source_identity_sha256"]
                artifact_contexts[fixtures.digest(path.read_bytes())] = row_digest
                self.assertNotEqual(digest, row_digest)
            result = snapshot.build_snapshot(self.args)
            evidence = result["cells"][0]["current_evidence"]
            bindings = [evidence, *evidence["equivalent_measurement_evidence"]]
            self.assertEqual(len(bindings), 2)
            for binding in bindings:
                digest = binding["provenance"]["source_identity_sha256"]
                self.assertEqual(digest, artifact_contexts[binding["source_sha256"]])
                self.assertEqual(result["evidence_contexts"][digest], expected[digest])
                self.assertEqual(binding["profiles"], reports[0]["cells"][0]["final_raw_profiles"])
            self.assertEqual(result["summary"]["comparisons"], {"win": 1})
            self.assertEqual(result["cells"][0]["final_regexity_ir"], 7)
            self.assertEqual(result["cells"][0]["current_regex_ir"], 11)
        self.assertEqual(reports, before)

    def test_real_current_source_references_reject_missing_modified_and_mixed_contexts(self):
        for location in ("source_identity_ref", "context_ref"):
            for fault in ("missing", "modified", "invalid"):
                with self.subTest(location=location, fault=fault):
                    report = self.report()
                    context = dict(report["source_identity"], tools={"collector": "fixture"})
                    digest = fixtures.digest(json.dumps(context, sort_keys=True).encode())
                    if fault == "modified":
                        report["evidence_contexts"] = {digest: dict(context, tools={})}
                    if fault == "invalid":
                        digest = "invalid"
                    row = report["cells"][0]
                    if location == "context_ref":
                        row["provenance"] = {location: digest}
                    else:
                        row[location] = digest
                    self.reject_real(report)
        for mismatched_hash in (False, True):
            report = self.report()
            context = dict(report["source_identity"], tools={"collector": "fixture"})
            digest = fixtures.digest(json.dumps(context, sort_keys=True).encode())
            report["evidence_contexts"] = {digest: context}
            row = report["cells"][0]
            row["source_identity_ref"] = digest
            if mismatched_hash:
                row["provenance"] = {"source_identity_sha256": HASH}
            else:
                row["source_identity"] = report["source_identity"]
            self.reject_real(report)

    def test_real_profile_executable_attestations_reject_hidden_invalid_and_conflicting_values(self):
        for field in snapshot.PROFILE_FIELDS:
            for engine in ("regexity", "reference"):
                for key in ("executable_sha256", "identity_sha256"):
                    for value in (None, "invalid", "b" * 64):
                        with self.subTest(field=field, engine=engine, key=key, value=value):
                            report = self.report()
                            row = report["cells"][0]
                            row["final_executable"] = {"sha256": HASH, "name": "fixture"}
                            row[field] = copy.deepcopy(row["final_raw_profiles"])
                            row[field][engine][key] = value
                            self.reject_real(report)

    def test_real_equivalent_profile_executable_attestations_accept_current_records(self):
        report = self.report()
        row = report["cells"][0]
        record = {"sha256": HASH, "name": "paired"}
        row["final_executable"] = record
        row["executable_record"] = {"sha256": HASH, "name": "native"}
        identity = fixtures.digest(json.dumps(record, sort_keys=True).encode())
        for profile in row["final_raw_profiles"].values():
            profile.update(executable_sha256=HASH, identity_sha256=identity)
        for field in snapshot.PROFILE_FIELDS[1:]:
            row[field] = copy.deepcopy(row["final_raw_profiles"])
        before = copy.deepcopy(report)
        snapshot.validate_report(report, SOURCE)
        current = self.publish_real(report)["cells"][0]
        self.assertEqual((current["final_regexity_ir"], current["current_regex_ir"]), (7, 11))
        self.assertEqual(current["current_evidence"]["profiles"], row["final_raw_profiles"])
        self.assertEqual(report, before)

    def test_real_profile_executables_preserve_engine_specific_and_equivalent_labels(self):
        for labels in (("regexity", "reference"), ("ours", "other")):
            with self.subTest(labels=labels):
                report = self.report()
                row = report["cells"][0]
                row.pop("final_executable_sha256")
                row["provenance"] = {"executables": dict(zip(labels, (HASH, "b" * 64)))}
                for engine, digest in (("regexity", HASH), ("reference", "b" * 64)):
                    row["final_raw_profiles"][engine]["executable_sha256"] = digest
                snapshot.validate_report(report, SOURCE)
                current = self.publish_real(report)["cells"][0]
                self.assertEqual(current["current_evidence"]["profiles"], row["final_raw_profiles"])
        report = self.report()
        row = report["cells"][0]
        row.pop("final_executable_sha256")
        row["provenance"] = {"executables": {"regexity": HASH, "reference": "b" * 64}}
        row["final_raw_profiles"]["regexity"]["executable_sha256"] = "b" * 64
        self.args.output.unlink()
        self.reject_real(report)
        row["provenance"]["executables"] = {"ours": HASH, "other": "b" * 64}
        row["final_raw_profiles"]["regexity"]["executable_sha256"] = HASH
        row["final_profiles"] = copy.deepcopy(row["final_raw_profiles"])
        row["final_profiles"]["regexity"]["executable_sha256"] = "b" * 64
        self.reject_real(report)

    def test_real_multiple_executables_cannot_swap_or_lose_engine_bindings(self):
        for fault in ("swapped_provenance", "swapped_aliases", "conflicting_labels", "ambiguous"):
            with self.subTest(fault=fault):
                report = self.report()
                row = report["cells"][0]
                row.pop("final_executable_sha256")
                row["provenance"] = {"executables": {"regexity": HASH, "reference": "b" * 64}}
                if fault == "swapped_provenance":
                    row["final_provenance"] = {
                        "executables": {"regexity": "b" * 64, "reference": HASH},
                    }
                elif fault == "conflicting_labels":
                    row["provenance"]["executables"]["ours"] = "b" * 64
                else:
                    labels = ("ours", "other") if fault == "swapped_aliases" else ("one", "two")
                    row["provenance"]["executables"] = dict(zip(labels, (HASH, "b" * 64)))
                    row["final_raw_profiles"]["regexity"]["executable_sha256"] = (
                        "b" * 64 if fault == "swapped_aliases" else HASH)
                self.reject_real(report)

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
