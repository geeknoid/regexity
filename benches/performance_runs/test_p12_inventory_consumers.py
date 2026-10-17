"""P12 protocol/consumer regressions; mocked dispatch is not measurement evidence."""

import copy
from collections import defaultdict
from contextlib import redirect_stdout
import io
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import canonical_inventory as canonical
import current_snapshot as snapshot
import dfa_owner_replay as dfa
import p12_replay as replay
import pike_extensions as extensions


class CurrentP12ConsumerTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.reference = subprocess.check_output(
            ["git", "rev-parse", "HEAD"], cwd=replay.ROOT, text=True
        ).strip()
        cls.identity = snapshot.production_identity(cls.reference)
        cls.identity.update(
            stage="candidate",
            expected_source_fingerprint=cls.identity["production_fingerprint"],
        )

    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix=".p12-consumer-test-", dir=replay.ROOT)
        self.addCleanup(temporary.cleanup)
        self.directory = Path(temporary.name)
        self.cells = [cell for shard in range(3) for cell in replay.inventory(shard)]
        self.current = next(
            cell for cell in self.cells
            if cell["id"] == "p12-current/count-exact-literal/256/sparse/selected"
        )

    def report(self, stage="candidate"):
        identity = dict(self.identity, stage=stage)
        if stage == "final":
            identity["approved_combined_source_ref"] = self.reference
        return {
            "schema": "regexity-p12-native-v2", "stage": stage,
            "native_source_identity": identity,
            "measurement": "actual warmed Gungraun named-region Ir; no subtraction",
            "source_sha256": replay.sha(replay.SOURCE.read_bytes()),
            "recipe_sha256": replay.sha(replay.MISS_RECIPE.read_bytes()),
            "core_recipe_sha256": replay.sha(replay.CORE_RECIPE.read_bytes()),
            "cells": [copy.deepcopy(self.current)],
        }

    def historical(self):
        cell = copy.deepcopy(self.current)
        key = "p12_family_attribution/count-exact-literal/256/sparse/selected"
        cell.update(
            id="baseline/" + key, native_key=key, baseline_keys=[key],
            baseline_regexity_ir=None, current_regex_ir=None,
            diagnostic_kind="test_contract_only", source_report="test_fixture",
        )
        return cell

    def test_current_registration_is_complete_idempotent_and_preserves_historical_memberships(self):
        historical = self.historical()
        cells = [copy.deepcopy(historical)]
        canonical.register_current_p12(cells)
        canonical.register_current_p12(cells)
        self.assertEqual(len(cells), 1345)
        self.assertEqual(cells[0], historical)
        current = [cell for cell in cells if cell["id"].startswith("p12-current/")]
        self.assertEqual({cell["id"] for cell in current}, {cell["id"] for cell in self.cells})
        for cell in current:
            self.assertEqual(cell["iterations"], 1)
            self.assertEqual(cell["family"], "p12_family_attribution")
            self.assertEqual(cell["ownership_status"], "needs_explicit_claim")
            self.assertIsNone(cell["measurement_owner"])
            self.assertEqual(cell["status"], "unmeasured")

    def test_registration_rejects_conflicting_or_missing_current_contract_fields(self):
        for field in ("native_key", "native_contract", "native_descriptor", "operation",
                      "variant", "input_sha256", "input_bytes", "source_recipe_sha256"):
            with self.subTest(field=field):
                cell = copy.deepcopy(canonical.current_p12_records()[0])
                cell.pop(field)
                with self.assertRaises(ValueError):
                    canonical.register_current_p12([cell])

    def test_candidate_v2_report_reaches_the_existing_frozen_source_normalizer(self):
        report = self.report()
        before = copy.deepcopy(report)
        result = canonical.normalize_report(report)
        self.assertEqual(result["stage"], "candidate")
        self.assertEqual(result["validated_source_identity"]["production_ref"], self.reference)
        self.assertEqual(result["cells"][0]["id"], self.current["id"])
        self.assertEqual(report, before)

    def test_final_v2_report_still_requires_explicit_matching_operator_approval(self):
        report = self.report("final")
        for approval in (None, "f" * 40):
            with self.subTest(approval=approval), self.assertRaises(ValueError):
                canonical.normalize_report(report, approval)
        normalized = canonical.normalize_report(report, self.reference)
        self.assertEqual(normalized["stage"], "final")
        self.assertEqual(normalized["validated_source_identity"]["production_ref"], self.reference)

    def test_v2_unknown_duplicate_and_legacy_alias_keys_are_never_accepted(self):
        original = self.report()
        mutations = []
        unknown = copy.deepcopy(original)
        unknown["cells"][0]["id"] = "p12-current/unknown/256/sparse/selected"
        mutations.append(unknown)
        legacy = copy.deepcopy(original)
        legacy["cells"] = [self.historical()]
        mutations.append(legacy)
        alias = copy.deepcopy(original)
        alias["cells"][0]["baseline_keys"] = self.historical()["baseline_keys"]
        mutations.append(alias)
        duplicate = copy.deepcopy(original)
        duplicate["cells"].append(copy.deepcopy(duplicate["cells"][0]))
        mutations.append(duplicate)
        for index, report in enumerate(mutations):
            with self.subTest(mutation=index), self.assertRaises(ValueError):
                canonical.normalize_report(report)

    def test_v2_source_and_recipe_identity_checks_precede_evidence_import(self):
        for field in ("source_sha256", "recipe_sha256", "core_recipe_sha256"):
            with self.subTest(field=field):
                report = self.report()
                report[field] = "0" * 64
                with self.assertRaises(ValueError):
                    canonical.normalize_report(report)

    def test_direct_staged_normalizer_cannot_bypass_current_key_or_recipe_validation(self):
        for mutation in ("unknown-key", "legacy-alias", "recipe"):
            with self.subTest(mutation=mutation):
                report = self.report()
                if mutation == "unknown-key":
                    report["cells"][0]["id"] = "p12-current/unknown/256/sparse/selected"
                elif mutation == "legacy-alias":
                    report["cells"][0]["baseline_keys"] = self.historical()["baseline_keys"]
                else:
                    report["core_recipe_sha256"] = "0" * 64
                with self.assertRaises(ValueError):
                    canonical.normalize_staged_report(report)

    def test_manifest_ingestion_keeps_current_ids_and_historical_shards_distinct(self):
        manifest = self.directory / "current.json"
        report = self.report()
        report["cells"][0].update(
            family="p12_family_attribution", grain="native_engine_record",
            coverage="canonical_existing_source_contract",
        )
        manifest.write_text(json.dumps(report))
        output = self.directory / "registry.json"
        arguments = [
            "canonical_inventory.py", "--output", str(output),
            "--expressions-output", str(self.directory / "expressions.json"),
            "--manifest", str(manifest),
        ]
        documents = {
            canonical.BENCHES / "instruction_baseline.json": {"counts": {}},
            canonical.HERE / "heldouts.json": {"cells": [], "inputs": {}},
            canonical.ROOT / "expressions.json": [],
        }
        read_text = Path.read_text

        def fixture_text(path, *args, **kwargs):
            if path in documents:
                return json.dumps(documents[path])
            return read_text(path, *args, **kwargs)

        with patch.object(sys, "argv", arguments), \
                patch.object(Path, "read_text", fixture_text), \
                patch.object(canonical, "source_catalog", return_value=({}, defaultdict(list))), \
                patch.object(canonical, "native_records", return_value=[]), \
                patch.object(canonical, "heldout_records", return_value=[]), \
                patch.object(canonical, "target_catalog", return_value=[]), \
                redirect_stdout(io.StringIO()):
            canonical.main()
        registry = json.loads(output.read_text())
        self.assertEqual(len(registry["cells"]), 1344)
        self.assertEqual({cell["id"] for cell in registry["cells"]}, {cell["id"] for cell in self.cells})
        current = next(cell for cell in registry["cells"] if cell["id"] == self.current["id"])
        self.assertEqual(current["resolved_by"], self.current["id"])
        self.assertEqual(current["baseline_keys"], [self.current["native_key"]])
        for shard in range(3):
            historical = json.loads((self.directory / f"p12_shard{shard}.json").read_text())
            self.assertIn("historical_baseline_only", historical["scope"])
            self.assertEqual(historical["cells"], [])

    def test_v2_contract_mutations_are_not_accepted_under_a_known_id(self):
        for field in ("native_key", "native_family", "operation", "variant", "native_contract",
                      "native_descriptor", "pattern", "kind", "input_sha256", "input_bytes",
                      "input_recipe", "input_recipe_sha256", "native_contract_sha256"):
            with self.subTest(field=field):
                report = self.report()
                report["cells"][0].pop(field)
                with self.assertRaises(ValueError):
                    canonical.normalize_report(report)

    def test_current_rows_merge_only_into_registered_current_keys_not_historical_aliases(self):
        cells = [self.historical()]
        canonical.register_current_p12(cells)
        before = copy.deepcopy(cells[0])
        report = self.report()
        source_contexts = {}
        sources = canonical.merge_results(
            cells, [("current-fixture", json.dumps(report).encode())],
            source_contexts=source_contexts,
        )
        self.assertIn("current-fixture", sources)
        self.assertIn("current-fixture", source_contexts)
        self.assertEqual(cells[0], before)
        with self.assertRaises(ValueError):
            canonical.merge_results([before], [("unregistered", json.dumps(report).encode())])

    def test_explicit_historical_bridge_preserves_original_ids_and_proves_current_contract(self):
        original = self.historical()
        before = copy.deepcopy(original)
        result = replay.historical_memberships({original["id"]: original})
        self.assertEqual(original, before)
        self.assertEqual(len(result), 1)
        row = result[0]
        self.assertEqual(row["id"], original["id"])
        self.assertEqual(row["native_key"], original["native_key"])
        self.assertEqual(row["current_native_key"], self.current["native_key"])
        self.assertEqual(row["historical_membership"]["input_sha256"], self.current["input_sha256"])
        self.assertEqual(
            row["historical_membership"]["status"],
            "explicit_membership_with_verified_unchanged_contract",
        )

    def test_historical_bridge_rejects_foreign_ids_and_changed_contracts_not_aliases_them(self):
        for field in ("native_contract", "operation", "pattern", "input_sha256", "variant"):
            with self.subTest(field=field):
                original = self.historical()
                original.pop(field)
                with self.assertRaises(ValueError):
                    replay.historical_memberships({original["id"]: original})
        for identifier in (
            self.current["id"],
            "baseline/p12_family_attribution/count-lazy-suffix/256/sparse/selected",
            "baseline/p12_family_attribution/count-exact-literal/compilation/selected",
        ):
            with self.subTest(identifier=identifier):
                original = dict(self.historical(), id=identifier)
                with self.assertRaises(ValueError):
                    replay.historical_memberships({identifier: original})

    def test_dfa_owner_entrypoint_dispatches_its_historical_membership_instead_of_empty_filter(self):
        original = self.historical()
        dispatched = []
        args = SimpleNamespace(native_family=None, stage="candidate")

        def execute(unused_args, report):
            dispatched.extend(copy.deepcopy(report["cells"]))

        with patch.object(dfa, "metadata", side_effect=lambda scope, args: {"scope": scope, "cells": []}), \
                patch.object(dfa, "checkpoint"), patch.object(replay, "execute", side_effect=execute):
            dfa.p12({"cells": [original]}, self.directory / "owner.json", args)
        self.assertEqual(len(dispatched), 1)
        self.assertEqual(dispatched[0]["id"], original["id"])
        self.assertEqual(dispatched[0]["current_native_key"], self.current["native_key"])

    def test_pike_extensions_entrypoint_dispatches_all_twenty_original_p12_memberships(self):
        dispatched = []
        retained = []
        source = extensions.load(extensions.SOURCE)
        original_ids = {
            cell["id"] for cell in source["cells"]
            if cell["id"].startswith("baseline/p12_family_attribution/")
        }
        self.assertEqual(len(original_ids), 20)
        work = replay.ROOT / "target" / self.directory.name
        self.addCleanup(lambda: shutil.rmtree(work) if work.exists() else None)
        guard = SimpleNamespace(identity=self.identity, assert_frozen=lambda: None)

        def execute(unused_args, report):
            dispatched.extend(copy.deepcopy(report["cells"]))
            report["native_source_identity"] = self.identity

        arguments = [
            "pike_extensions.py", "--stage", "candidate", "--group", "p12",
            "--work", str(work), "--publish", str(self.directory / "extensions.json"),
        ]
        with patch.object(sys, "argv", arguments), \
                patch.object(extensions, "configure_stage", return_value=(
                    self.reference, self.identity["production_fingerprint"]
                )), patch.object(extensions, "extension_guard", return_value=guard), \
                patch.object(extensions, "write_json", side_effect=lambda path, report: retained.append(copy.deepcopy(report))), \
                patch.object(replay, "execute", side_effect=execute):
            self.assertEqual(extensions.main(), 1)
        self.assertEqual({cell["id"] for cell in dispatched}, original_ids)
        self.assertEqual(len(dispatched), 20)
        self.assertTrue(all(cell["current_native_key"].startswith("p12-current/") for cell in dispatched))
        final = {cell["id"]: cell for cell in retained[-1]["cells"]}
        for cell in dispatched:
            self.assertEqual(final[cell["id"]]["current_native_key"], cell["current_native_key"])


if __name__ == "__main__":
    unittest.main()
