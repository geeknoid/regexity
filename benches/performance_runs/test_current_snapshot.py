"""Snapshot contract regressions; synthetic counters are never performance evidence."""

import argparse
from collections import Counter, defaultdict
import copy
import gzip
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(ROOT / "tools"))

import current_snapshot as snapshot
import canonical_inventory
from git_fixture import production_checkout


SOURCE = "0" * 40
HASH = "a" * 64


def digest(data):
    return hashlib.sha256(data).hexdigest()


def canonical_cells(path):
    """Stream the large registry's cells without retaining historical profiles."""
    decoder = json.JSONDecoder()
    with gzip.open(path, "rt", encoding="utf-8") as source:
        buffer = ""
        position = 0
        eof = False

        def refill():
            nonlocal buffer, position, eof
            chunk = source.read(65536)
            buffer = buffer[position:] + chunk
            position = 0
            eof = not chunk

        def token():
            nonlocal position
            while True:
                while position < len(buffer) and buffer[position].isspace():
                    position += 1
                if position < len(buffer):
                    return buffer[position]
                if eof:
                    raise ValueError("unexpected end of registry")
                refill()

        def consume(expected):
            nonlocal position
            if token() != expected:
                raise ValueError(f"expected registry token {expected}")
            position += 1

        def value():
            nonlocal position
            token()
            while True:
                try:
                    result, end = decoder.raw_decode(buffer, position)
                except json.JSONDecodeError:
                    if eof:
                        raise
                    refill()
                else:
                    position = end
                    return result

        consume("{")
        while True:
            key = value()
            consume(":")
            if key == "cells":
                consume("[")
                while token() != "]":
                    yield value()
                    if token() == ",":
                        consume(",")
                    elif token() != "]":
                        raise ValueError("invalid canonical cell array")
                return
            value()
            consume(",")


def cell(identifier="corpus_losses/0/tiny/count", family="corpus_losses"):
    recipe = {"kind": "text", "text": "abc"}
    return {
        "id": identifier, "family": family, "pattern": "a",
        "pattern_sha256": digest(b"a"), "operation": "count", "iterations": 1,
        "input_recipe": recipe, "input_recipe_ref": digest(b"abc"),
        "input_sha256": digest(b"abc"), "input_bytes": 3,
        "status": "measured", "parity": "matched",
        "baseline_regexity_ir": 100, "current_regex_ir": 200,
    }


class SourceFixture(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        global SOURCE
        directory, _, SOURCE = cls.enterClassContext(production_checkout(ROOT))
        cls.enterClassContext(patch.object(snapshot, "ROOT", directory))
        cls.enterClassContext(patch.object(canonical_inventory, "ROOT", directory))
        cls.identity = snapshot.production_identity(SOURCE)


class ReportGuardTests(SourceFixture):
    def report(self):
        context = dict(
            self.identity, stage="final",
            expected_source_fingerprint=self.identity["production_fingerprint"],
            approved_combined_source_ref=SOURCE,
        )
        row = cell()
        row.update(
            final_regexity_ir=7, final_reference_ir=11,
            final_parity_evidence={"oracle": "same answer and spans"},
            final_executable_sha256=HASH,
            final_raw_profiles={
                engine: {"Ir": metric, "sha256": HASH, "header_sha256": HASH}
                for engine, metric in (("regexity", 7), ("reference", 11))
            },
        )
        return {
            "schema": "regexity-cell-results-v1", "stage": "final",
            "source_identity": context, "source_unchanged": True,
            "measurement": "actual Gungraun warmed named-region Ir; no subtraction",
            "cells": [row],
        }

    def reject(self, report):
        with self.assertRaises(ValueError):
            snapshot.validate_report(report, SOURCE)

    def test_guarded_paired_final_report_is_accepted_without_mutating_input(self):
        report = self.report()
        previous = copy.deepcopy(report)
        normalized = snapshot.validate_report(report, SOURCE)
        self.assertEqual(normalized["cells"][0]["final_regexity_ir"], 7)
        self.assertEqual(normalized["validated_source_identity"]["production_ref"], SOURCE)
        self.assertEqual(report, previous)

    def test_historical_candidate_or_unapproved_report_is_not_current(self):
        for stage in ("baseline", "candidate"):
            with self.subTest(stage=stage):
                report = self.report()
                report["stage"] = report["source_identity"]["stage"] = stage
                self.reject(report)
        report = self.report()
        report["source_identity"]["approved_combined_source_ref"] = snapshot.PIN
        self.reject(report)

    def test_foreign_source_and_stale_fingerprints_are_rejected(self):
        for field, value in (
            ("production_ref", "f" * 40),
            ("expected_source_fingerprint", "0" * 64),
            ("production_fingerprint", "0" * 64),
        ):
            with self.subTest(field=field):
                report = self.report()
                report["source_identity"][field] = value
                self.reject(report)

    def test_forged_source_map_with_consistent_fingerprint_is_rejected(self):
        report = self.report()
        context = report["source_identity"]
        context["source_sha256"] = dict(context["source_sha256"])
        context["source_sha256"][next(iter(context["source_sha256"]))] = "0" * 64
        fingerprint = digest(json.dumps(
            context["source_sha256"], sort_keys=True, separators=(",", ":")).encode())
        context["production_fingerprint"] = fingerprint
        context["expected_source_fingerprint"] = fingerprint
        self.reject(report)

    def test_missing_production_path_is_rejected(self):
        report = self.report()
        report["source_identity"]["source_sha256"] = {}
        self.reject(report)

    def test_changed_source_or_wrong_measurement_definition_is_rejected(self):
        report = self.report()
        report["source_unchanged"] = False
        self.reject(report)
        for description in ("elapsed time", "Gungraun no subtraction", "warm no subtraction"):
            with self.subTest(description=description):
                report = self.report()
                report["measurement"] = description
                self.reject(report)

    def test_each_engine_requires_profile_and_header_hashes(self):
        for engine in ("regexity", "reference"):
            for field in ("sha256", "header_sha256"):
                for invalid in (None, "", "short", "G" * 64):
                    with self.subTest(engine=engine, field=field, invalid=invalid):
                        report = self.report()
                        report["cells"][0]["final_raw_profiles"][engine][field] = invalid
                        self.reject(report)
            report = self.report()
            del report["cells"][0]["final_raw_profiles"][engine]
            self.reject(report)

    def test_profile_ir_must_match_the_corresponding_counter(self):
        for engine in ("regexity", "reference"):
            report = self.report()
            report["cells"][0]["final_raw_profiles"][engine]["Ir"] = 999
            self.reject(report)

    def test_executable_identity_is_required_and_must_be_a_hash(self):
        for invalid in (None, "", "bad"):
            with self.subTest(invalid=invalid):
                report = self.report()
                report["cells"][0]["final_executable_sha256"] = invalid
                self.reject(report)

    def test_current_counters_require_measured_status_and_oracle_parity(self):
        for field, invalid in (
            ("status", "pending"), ("parity", "not_run"),
            ("parity", "mismatch"), ("final_parity_evidence", None),
        ):
            with self.subTest(field=field, invalid=invalid):
                report = self.report()
                report["cells"][0][field] = invalid
                self.reject(report)

    def test_one_sided_or_missing_measured_counters_are_rejected(self):
        for fields in (
            ("final_regexity_ir",), ("final_reference_ir",),
            ("final_regexity_ir", "final_reference_ir"),
        ):
            with self.subTest(fields=fields):
                report = self.report()
                for field in fields:
                    report["cells"][0][field] = None
                self.reject(report)

    def test_pending_without_counters_remains_pending(self):
        report = self.report()
        report["cells"][0].update(
            status="pending", parity="not_run",
            final_regexity_ir=None, final_reference_ir=None,
        )
        self.assertEqual(snapshot.validate_report(report, SOURCE)["cells"][0]["status"], "pending")

    def test_source_pin_requires_full_commit_not_head_or_abbreviation(self):
        for reference in ("HEAD", SOURCE[:7], "", None, "z" * 40):
            with self.subTest(reference=reference), self.assertRaises((ValueError, TypeError)):
                snapshot.production_identity(reference)

    def test_worktree_or_path_changes_are_not_accepted_as_pinned_production(self):
        with patch.object(snapshot.subprocess, "check_output",
                          side_effect=["one\n", "two\n"]):
            with self.assertRaisesRegex(ValueError, "path set"):
                snapshot.production_identity(SOURCE)
        error = subprocess.CalledProcessError(1, ["git", "diff"])
        with patch.object(snapshot.subprocess, "run", side_effect=[None, error]):
            with self.assertRaises(subprocess.CalledProcessError):
                snapshot.production_identity(SOURCE)


class PartitionTests(unittest.TestCase):
    def setUp(self):
        self.originals = [
            cell(f"corpus_losses/{index}/tiny/count") for index in range(2)
        ]
        self.identity = {"production_ref": SOURCE, "production_fingerprint": HASH}
        self.index = int(digest(b"a"), 16) % 24
        self.report = {
            "source_ref": SOURCE, "production_fingerprint": HASH,
            "partition_kind": "count", "partition_index": self.index,
            "cells": [dict(row, status="pending", current_regex_ir=None)
                      for row in self.originals],
        }

    def reject(self, report):
        with self.assertRaises(ValueError):
            snapshot.partition_statuses(report, self.originals, self.identity)

    def test_exact_status_partition_imports_attempts_without_counters(self):
        self.report["cells"][0].update(reason="runner unavailable", attempts=1)
        imported = snapshot.partition_statuses(self.report, self.originals, self.identity)
        self.assertEqual(set(imported), {row["id"] for row in self.originals})
        self.assertEqual(imported[self.originals[0]["id"]], {
            "status": "pending", "parity": "not_run",
            "reason": "runner unavailable", "attempts": 1,
        })

    def test_status_only_partitions_reject_counters_and_comparisons_even_zero(self):
        for field, value in (
            ("current_regex_ir", 0), ("final_reference_ir", 0),
            ("final_regexity_ir", 0), ("comparison", "win"),
        ):
            with self.subTest(field=field):
                report = copy.deepcopy(self.report)
                report["cells"][0][field] = value
                self.reject(report)

    def test_missing_foreign_duplicate_or_wrong_partition_ids_are_rejected(self):
        for mutation in ("missing", "foreign", "duplicate", "wrong_partition"):
            with self.subTest(mutation=mutation):
                report = copy.deepcopy(self.report)
                if mutation == "missing":
                    report["cells"].pop()
                elif mutation == "foreign":
                    report["cells"][0]["id"] = "foreign/id"
                elif mutation == "duplicate":
                    report["cells"][1] = report["cells"][0]
                else:
                    report["partition_index"] = (self.index + 1) % 24
                self.reject(report)

    def test_wrong_pin_fingerprint_kind_or_index_is_rejected(self):
        for field, value in (
            ("source_ref", snapshot.PIN), ("production_fingerprint", "0" * 64),
            ("partition_kind", "other"), ("partition_index", -1),
            ("partition_index", 24),
        ):
            with self.subTest(field=field):
                self.reject(dict(self.report, **{field: value}))
        for index in (-1, 8):
            with self.subTest(native_index=index), self.assertRaises(ValueError):
                snapshot.partition_cells(self.originals, "native", index)

    def test_contract_changes_or_measured_status_are_rejected(self):
        for field, value in (
            ("pattern", "b"), ("operation", "find"), ("input_bytes", 0),
            ("status", "measured"), ("status", "win"),
        ):
            with self.subTest(field=field):
                report = copy.deepcopy(self.report)
                report["cells"][0][field] = value
                self.reject(report)

    def test_verified_content_addressed_recipe_alias_is_accepted(self):
        report = copy.deepcopy(self.report)
        recipe = self.originals[0]["input_recipe"]
        alias = digest(json.dumps(recipe, sort_keys=True).encode())
        report["cells"][0]["input_recipe_ref"] = alias
        report["inputs"] = {alias: recipe}
        snapshot.partition_statuses(report, self.originals, self.identity)
        report["inputs"][alias] = {"kind": "text", "text": "different"}
        self.reject(report)

    def test_empty_partition_is_explicitly_empty(self):
        report = dict(self.report, partition_index=(self.index + 1) % 24, cells=[])
        self.assertEqual(snapshot.partition_statuses(report, self.originals, self.identity), {})


class CompactCellTests(unittest.TestCase):
    def test_historical_measurements_never_become_current_or_wins(self):
        for status in (
            "measured", "missing", "pending", "semantic_failure",
            "not_applicable_matching_ir", "unsupported_operation",
            "blocked_source_exclusion_not_approved",
        ):
            with self.subTest(status=status):
                original = dict(cell(), status=status)
                previous = copy.deepcopy(original)
                row = snapshot.compact_cell(original, {}, {}, {})
                self.assertEqual(row["baseline_regexity_ir"], 100)
                self.assertEqual(row["baseline_reference_ir"], 200)
                self.assertIsNone(row["current_regex_ir"])
                self.assertIsNone(row["final_regexity_ir"])
                self.assertIsNone(row["comparison"])
                self.assertEqual(row["parity"], "not_run")
                expected = status if status.startswith(
                    ("not_applicable", "unsupported", "blocked_source")) else "unmeasured"
                self.assertEqual(row["status"], expected)
                self.assertEqual(original, previous)

    def test_measured_comparisons_include_zero_and_require_matched_parity(self):
        for ours, other, expected in ((0, 1, "win"), (1, 0, "loss"), (0, 0, "tie")):
            with self.subTest(ours=ours, other=other):
                merged = {
                    "final_status": "measured", "final_parity": "matched",
                    "final_regexity_ir": ours, "final_reference_ir": other,
                }
                row = snapshot.compact_cell(cell(), merged, {}, {})
                self.assertEqual(row["comparison"], expected)
                merged["final_parity"] = "mismatch"
                self.assertIsNone(snapshot.compact_cell(cell(), merged, {}, {})["comparison"])

    def test_measured_input_recipe_hash_and_size_must_match(self):
        merged = {
            "final_status": "measured", "final_parity": "matched",
            "final_regexity_ir": 1, "final_reference_ir": 2,
        }
        for field, value in (("input_sha256", HASH), ("input_bytes", 4)):
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, "input differs"):
                snapshot.compact_cell(dict(cell(), **{field: value}), merged, {}, {})
        original = cell()
        del original["input_recipe"]
        with self.assertRaisesRegex(ValueError, "self-contained input recipe"):
            snapshot.compact_cell(original, merged, {}, {})

    def test_recipe_collisions_keep_both_inputs_and_profiles_keep_headers(self):
        original = cell()
        key = original["input_recipe_ref"]
        previous = {"kind": "text", "text": "other"}
        recipes = {key: previous}
        profiles = {(HASH, original["id"]): {"regexity": {"header_sha256": HASH}}}
        merged = {"measurement_evidence": {"final": {
            "source_sha256": HASH, "row_id": original["id"],
        }}}
        row = snapshot.compact_cell(original, merged, recipes, profiles)
        self.assertEqual(recipes[key], previous)
        self.assertNotEqual(row["input_recipe_ref"], key)
        self.assertEqual(recipes[row["input_recipe_ref"]], original["input_recipe"])
        self.assertEqual(row["current_evidence"]["profiles"], profiles[(HASH, original["id"])])


class SnapshotUpdateTests(SourceFixture):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix=".snapshot-tests-", dir=snapshot.ROOT)
        self.addCleanup(self.temporary.cleanup)
        directory = Path(self.temporary.name)
        self.args = argparse.Namespace(
            source_ref=SOURCE, registry=directory / "registry.json.gz",
            expression_registry=directory / "expressions-registry.json.gz",
            expressions=directory / "expressions.json", output=directory / "snapshot.json.gz",
            results=[], update_expressions=False, partition_kind=None, partition_index=0,
        )
        self.expressions = [{
            "expression": "a", "engine": "original", "custom": {"unchanged": [None, 0]},
            "benchmark": {
                "correctness": {"status": "matched"},
                "current_snapshot": {"source_ref": snapshot.PIN, "status": "historical"},
                "current_snapshot_history": [{"source_ref": "old", "status": "retained"}],
            },
        }]
        self.original = cell()
        self.original.update(
            final_regexity_ir=1, final_reference_ir=999,
            final_status="measured", final_parity="matched",
            measurement_evidence={"final": {"source_sha256": HASH, "row_id": "old"}},
        )
        snapshot.save(self.args.registry, {"cells": [self.original], "inputs": {}})
        snapshot.save(self.args.expression_registry, {
            "expressions": [{"index": 0, "pattern_sha256": digest(b"a")}],
        })
        snapshot.save(self.args.expressions, self.expressions)

    def build(self):
        identity = {"production_ref": SOURCE, "production_fingerprint": HASH, "source_sha256": {}}
        with patch.object(snapshot, "production_identity", return_value=identity):
            return snapshot.build_snapshot(self.args)

    def test_snapshot_round_trip_is_opt_in_and_strips_stale_final_measurements(self):
        before = self.args.expressions.read_bytes()
        result = self.build()
        self.assertEqual(snapshot.load(self.args.output), result)
        self.assertEqual(self.args.expressions.read_bytes(), before)
        self.assertEqual(result["summary"]["comparisons"], {})
        self.assertEqual(result["result_sources"], {})
        self.assertIsNone(result["cells"][0]["final_regexity_ir"])
        self.assertIsNone(result["cells"][0]["current_regex_ir"])
        self.assertNotIn("current_evidence", result["cells"][0])

    def test_update_preserves_semantics_and_history_and_is_idempotent(self):
        self.args.update_expressions = True
        result = self.build()
        updated = snapshot.load(self.args.expressions)
        old = self.expressions[0]
        for key in ("expression", "engine", "custom"):
            self.assertEqual(updated[0][key], old[key])
        self.assertEqual(updated[0]["benchmark"]["correctness"], old["benchmark"]["correctness"])
        self.assertEqual(updated[0]["benchmark"]["current_snapshot_history"],
                         old["benchmark"]["current_snapshot_history"]
                         + [old["benchmark"]["current_snapshot"]])
        self.assertEqual(updated[0]["benchmark"]["current_snapshot"]["source_ref"], SOURCE)
        self.assertEqual(updated[0]["benchmark"]["current_snapshot"]["operations"],
                         result["expressions"][0]["operations"])
        before = self.args.expressions.read_bytes()
        self.build()
        self.assertEqual(self.args.expressions.read_bytes(), before)

    def test_duplicate_canonical_ids_and_wrong_expression_identity_are_rejected(self):
        snapshot.save(self.args.registry, {"cells": [self.original, self.original], "inputs": {}})
        with self.assertRaisesRegex(ValueError, "duplicate canonical"):
            self.build()
        for entries in ([], [{"index": 1, "pattern_sha256": digest(b"a")}],
                        [{"index": 0, "pattern_sha256": HASH}]):
            with self.subTest(entries=entries), self.assertRaises(ValueError):
                snapshot.expression_snapshots(self.expressions, {"expressions": entries}, [], SOURCE)

    def test_partition_export_round_trips_as_status_only_without_inventing_metrics(self):
        self.args.partition_kind = "count"
        self.args.partition_index = int(digest(b"a"), 16) % 24
        exported = self.build()
        self.assertEqual(exported["summary"]["canonical_cells"], 1)
        self.assertEqual(snapshot.load(self.args.output), exported)
        self.args.results = [self.args.output]
        self.args.output = self.args.output.with_name("imported.json.gz")
        self.args.partition_kind = None
        result = self.build()
        self.assertEqual(result["summary"]["comparisons"], {})
        self.assertEqual(result["cells"][0]["collection_attempt"]["parity"], "not_run")

    def test_partition_export_cannot_update_expression_data_or_import_results(self):
        self.args.partition_kind = "count"
        self.args.update_expressions = True
        before = self.args.expressions.read_bytes()
        with self.assertRaisesRegex(ValueError, "inventory-only"):
            self.build()
        self.assertEqual(self.args.expressions.read_bytes(), before)

    def measured_report(self):
        identity = snapshot.production_identity(SOURCE)
        context = dict(
            identity, stage="final", approved_combined_source_ref=SOURCE,
            expected_source_fingerprint=identity["production_fingerprint"],
        )
        row = cell()
        row.update(
            final_regexity_ir=7, final_reference_ir=11,
            final_parity_evidence=["same answer and spans"],
            final_executable_sha256=HASH,
            final_raw_profiles={
                engine: {"Ir": metric, "sha256": HASH, "header_sha256": HASH}
                for engine, metric in (("regexity", 7), ("reference", 11))
            },
        )
        return {
            "schema": "regexity-cell-results-v1", "stage": "final",
            "source_identity": context, "source_unchanged": True,
            "measurement": "actual Gungraun warmed named-region Ir; no subtraction",
            "cells": [row],
        }

    def test_guarded_report_import_preserves_baseline_and_round_trips_current_evidence(self):
        path = self.args.output.with_name("final.json.gz")
        report = self.measured_report()
        snapshot.save(path, report)
        self.args.results = [path]
        result = snapshot.build_snapshot(self.args)
        row = result["cells"][0]
        self.assertEqual(result["summary"]["comparisons"], {"win": 1})
        self.assertEqual((row["baseline_regexity_ir"], row["baseline_reference_ir"]), (100, 200))
        self.assertEqual((row["final_regexity_ir"], row["current_regex_ir"]), (7, 11))
        self.assertEqual(row["current_evidence"]["profiles"],
                         report["cells"][0]["final_raw_profiles"])
        self.assertEqual(result["result_sources"][digest(path.read_bytes())]["production_ref"],
                         SOURCE)
        self.assertEqual(snapshot.load(self.args.output), result)

    def test_invalid_counter_types_or_values_are_rejected_before_publication(self):
        for invalid in (-1, True, 1.5, "7"):
            with self.subTest(invalid=invalid):
                report = self.measured_report()
                report["cells"][0]["final_regexity_ir"] = invalid
                report["cells"][0]["final_raw_profiles"]["regexity"]["Ir"] = invalid
                path = self.args.output.with_name("invalid-final.json")
                snapshot.save(path, report)
                self.args.results = [path]
                with self.assertRaisesRegex(ValueError, "invalid named-region counter"):
                    snapshot.build_snapshot(self.args)
                self.assertFalse(self.args.output.exists())

    def test_conflicting_status_partitions_are_rejected_before_publication(self):
        self.args.partition_kind = "count"
        self.args.partition_index = int(digest(b"a"), 16) % 24
        first = self.build()
        second = copy.deepcopy(first)
        second["cells"][0]["status"] = "tool_failure"
        paths = [self.args.output.with_name(name) for name in ("first.json", "second.json")]
        snapshot.save(paths[0], first)
        snapshot.save(paths[1], second)
        self.args.partition_kind = None
        self.args.results = paths
        self.args.output = self.args.output.with_name("conflict.json.gz")
        with self.assertRaisesRegex(ValueError, "conflicting partition status"):
            self.build()
        self.assertFalse(self.args.output.exists())

    def test_source_change_during_snapshot_prevents_publication(self):
        identity = {"production_ref": SOURCE, "production_fingerprint": HASH}
        self.args.update_expressions = True
        before = self.args.expressions.read_bytes()
        with patch.object(snapshot, "production_identity",
                          side_effect=[identity, ValueError("production changed")]):
            with self.assertRaisesRegex(ValueError, "production changed"):
                snapshot.build_snapshot(self.args)
        self.assertFalse(self.args.output.exists())
        self.assertEqual(self.args.expressions.read_bytes(), before)

    def test_output_permission_error_propagates_without_modifying_expressions(self):
        self.args.update_expressions = True
        before = self.args.expressions.read_bytes()
        with patch.object(snapshot, "save", side_effect=PermissionError("read-only output")):
            with self.assertRaisesRegex(PermissionError, "read-only output"):
                self.build()
        self.assertFalse(self.args.output.exists())
        self.assertEqual(self.args.expressions.read_bytes(), before)


class FullInventoryTests(unittest.TestCase):
    def test_all_real_cells_and_expression_ids_are_accounted_for_without_measurements(self):
        memberships = []
        statuses = Counter()
        expected_partitions = {
            "count": defaultdict(list), "native": defaultdict(list),
        }
        ids = set()
        for original in canonical_cells(HERE / "canonical_registry.json.gz"):
            identifier = original["id"]
            self.assertNotIn(identifier, ids)
            ids.add(identifier)
            row = snapshot.compact_cell(original, {}, {}, {})
            self.assertEqual(row["baseline_regexity_ir"], original.get("baseline_regexity_ir"))
            self.assertEqual(row["baseline_reference_ir"], original.get("current_regex_ir"))
            self.assertEqual(row["baseline_status"], original.get("status"))
            self.assertEqual(row["baseline_parity"], original.get("parity"))
            self.assertIsNone(row["current_regex_ir"])
            self.assertIsNone(row["final_regexity_ir"])
            self.assertIsNone(row["comparison"])
            if original["status"] == "blocked_source_exclusion_not_approved":
                self.assertEqual(identifier, "source/sherlock/source-exclusion/holmes-coword-watson")
                self.assertEqual(original["source"], "crates/regexity/benches/suite.rs:110")
                self.assertEqual(original["resolution_status"],
                                 "blocked_exact_source_pattern_unavailable")
                self.assertIsNone(original["pattern"])
                self.assertIsNone(original["input_recipe"])
                self.assertEqual(row["status"], original["status"])
            statuses[row["status"]] += 1
            membership = {key: row[key] for key in
                          ("id", "family", "pattern_sha256", "operation", "status") if key in row}
            memberships.append(membership)
            kind = "count" if row["family"] == "corpus_losses" else "native"
            key = row["pattern_sha256"] if kind == "count" else digest(identifier.encode())
            expected_partitions[kind][int(key, 16) % (24 if kind == "count" else 8)].append(identifier)
        self.assertEqual(len(ids), 41154)
        self.assertEqual(statuses, Counter({
            "unmeasured": 40924, "not_applicable_matching_ir": 226,
            "unsupported_operation": 3,
            "blocked_source_exclusion_not_approved": 1,
        }))
        inventory = snapshot.partition_inventory(memberships)
        all_partition_ids = set()
        for kind, count in (("count", 24), ("native", 8)):
            for index in range(count):
                expected = expected_partitions[kind][index]
                selected = snapshot.partition_cells(memberships, kind, index)
                actual = {row["id"] for row in selected}
                self.assertEqual(actual, set(expected))
                self.assertTrue(all_partition_ids.isdisjoint(actual))
                all_partition_ids.update(actual)
                self.assertEqual(inventory[kind][index], {
                    "index": index, "count": len(expected),
                    "ids_sha256": digest("\n".join(sorted(expected)).encode()),
                })
        self.assertEqual(all_partition_ids, ids)
        expressions = snapshot.load(ROOT / "expressions.json")
        semantic_fingerprint = digest(json.dumps(expressions, sort_keys=True).encode())
        registry = snapshot.load(HERE / "expression_registry.json.gz")
        rows = snapshot.expression_snapshots(expressions, registry, memberships, SOURCE)
        self.assertEqual(len(rows), 16728)
        self.assertEqual([row["index"] for row in rows], list(range(16728)))
        by_pattern = defaultdict(set)
        for membership in memberships:
            by_pattern[membership.get("pattern_sha256")].add(membership["id"])
        for expression, row in zip(expressions, rows):
            pattern = digest(expression["expression"].encode())
            self.assertEqual(row["pattern_sha256"], pattern)
            self.assertEqual(row["source_ref"], SOURCE)
            self.assertEqual({operation["id"] for operation in row["operations"]}, by_pattern[pattern])
            self.assertTrue(all(operation["comparison"] is None for operation in row["operations"]))
            if not row["operations"]:
                self.assertEqual(row["status"], "unmeasured_no_declared_runtime_cells")
        self.assertEqual(digest(json.dumps(expressions, sort_keys=True).encode()),
                         semantic_fingerprint)


if __name__ == "__main__":
    unittest.main()
