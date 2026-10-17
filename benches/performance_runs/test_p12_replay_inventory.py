"""Current native inventory contracts; no counters here are performance evidence."""

from collections import Counter, defaultdict
from contextlib import redirect_stderr
import copy
import hashlib
import io
import json
from pathlib import Path
import re
import sys
import tempfile
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import p12_replay as replay


def digest(data):
    return hashlib.sha256(data).hexdigest()


def source_names(text, table):
    body = text.split(f"static {table}: &[Case] = &[", 1)[1].split("\n];", 1)[0]
    names = re.findall(
        r'(?:count_case!|primary_case!)\(\s*"([^"]+)"|\bname:\s*"([^"]+)"', body
    )
    return {macro or field for macro, field in names}


class CurrentP12InventoryTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix=".p12-inventory-test-", dir=replay.ROOT)
        self.addCleanup(temporary.cleanup)
        self.directory = Path(temporary.name)
        self.source = self.directory / "native.rs"
        self.core = self.directory / "core.sh"
        self.miss = self.directory / "miss.sh"
        self.source_text = replay.SOURCE.read_text()
        self.source.write_text(self.source_text)
        self.core.write_bytes((replay.ROOT / "crates/regexity/benches/p12_family_attribution.sh").read_bytes())
        self.miss.write_bytes((replay.ROOT / "tools/expression-bench/literal_miss_calibration.sh").read_bytes())
        for name, value in (("SOURCE", self.source), ("CORE_RECIPE", self.core), ("MISS_RECIPE", self.miss)):
            patcher = patch.object(replay, name, value, create=True)
            patcher.start()
            self.addCleanup(patcher.stop)
        self.output = self.directory / "report.json"

    def all_cells(self):
        return [cell for shard in range(3) for cell in replay.inventory(shard)]

    def run_main(self, *extra):
        arguments = [
            "p12_replay.py", "--shard", "0", "--inventory-only",
            "--output", str(self.output), *extra,
        ]
        with patch.object(sys, "argv", arguments), redirect_stderr(io.StringIO()):
            self.assertEqual(replay.main(), 0)
        return json.loads(self.output.read_text())

    def test_current_source_families_and_operations_are_complete(self):
        cases = replay.contracts()
        expected = source_names(self.source_text, "CASES")
        self.assertEqual(len(expected), 72)
        self.assertEqual(set(cases), expected)
        self.assertEqual(
            Counter(case["operation"] for case in cases.values()),
            {"count": 23, "find": 47, "is_match": 1, "captures": 1},
        )
        self.assertIn("count-lazy-suffix-span-decline", cases)
        self.assertNotIn("count-lazy-suffix", cases)

    def test_exact_core_compiler_and_literal_miss_keysets_are_separate(self):
        cells = self.all_cells()
        core = source_names(self.source_text, "CASES")
        misses = {
            "primary-exact-literal", "literal-miss-bytes", "literal-miss-foobar",
            "literal-miss-qwerty", "literal-miss-repeated", "literal-miss-short",
            "literal-miss-long", "literal-miss-unicode",
        }
        expected = {
            (family, length, density, variant)
            for family in core
            for length in (256, 257, 4096, 4097)
            for density in ("sparse", "dense")
            for variant in ("selected", "forced")
        } | {
            (family, None, None, variant)
            for family in core for variant in ("selected", "forced")
        } | {
            (family, length, "miss", "selected")
            for family in misses for length in (256, 257, 4096, 4097, 8192, 8193)
        }
        actual = {
            (cell["native_family"], cell["native_descriptor"]["length"],
             cell["native_descriptor"]["density"], cell["variant"])
            for cell in cells
        }
        self.assertEqual(actual, expected)
        self.assertEqual(len(cells), len(expected))
        self.assertEqual(len(cells), 1344)
        self.assertEqual(Counter(cell["kind"] for cell in cells), {
            "runtime": 1200, "compilation_and_static_cost": 144,
        })
        self.assertEqual(sum(cell["native_descriptor"]["density"] == "miss" for cell in cells), 48)

    def test_shards_are_disjoint_balanced_and_keep_selected_forced_pairs_together(self):
        shards = [replay.inventory(shard) for shard in range(3)]
        self.assertEqual([len(cells) for cells in shards], [448, 448, 448])
        keys = [{cell["native_key"] for cell in cells} for cells in shards]
        self.assertTrue(keys[0].isdisjoint(keys[1]))
        self.assertTrue(keys[0].isdisjoint(keys[2]))
        self.assertTrue(keys[1].isdisjoint(keys[2]))
        groups = defaultdict(list)
        for cells in shards:
            for cell in cells:
                self.assertEqual(cell["pair_index"] % 3, cell["shard_index"])
                groups[cell["pair_index"]].append(cell)
        for pair in groups.values():
            if pair[0]["native_descriptor"]["density"] == "miss":
                self.assertEqual([cell["variant"] for cell in pair], ["selected"])
            else:
                self.assertEqual({cell["variant"] for cell in pair}, {"selected", "forced"})
                for field in ("shard_index", "native_contract", "input_recipe", "input_sha256"):
                    self.assertEqual(pair[0][field], pair[1][field])

    def test_current_keys_indices_and_unmeasured_status_are_not_legacy_results(self):
        cells = self.all_cells()
        self.assertEqual(len({cell["id"] for cell in cells}), 1344)
        self.assertEqual({cell["canonical_index"] for cell in cells}, set(range(1344)))
        for cell in cells:
            self.assertEqual(cell["id"], cell["native_key"])
            self.assertEqual(cell["baseline_keys"], [cell["native_key"]])
            self.assertEqual(cell["status"], "ready")
            self.assertEqual(cell["parity"], "not_run")
            self.assertEqual(cell["resolution_status"], "exact_native_contract")
            for metric in ("baseline_regexity_ir", "current_regex_ir", "final_regexity_ir"):
                self.assertIsNone(cell[metric])

    def test_actual_input_bytes_and_hashes_follow_native_materialization(self):
        for cell in self.all_cells():
            case = cell["native_contract"]
            self.assertEqual(cell["pattern_sha256"], digest(case["pattern"].encode()))
            self.assertEqual(
                cell["native_contract_sha256"],
                digest(json.dumps(case, sort_keys=True).encode()),
            )
            recipe = cell["input_recipe"]
            if cell["kind"] == "compilation_and_static_cost":
                for field in ("input_sha256", "input_bytes", "input_recipe_sha256"):
                    self.assertIsNone(cell[field])
                self.assertIsNone(recipe)
                continue
            length, density = recipe["requested_length"], recipe["density"]
            sample = case["sample"].encode()
            if density == "dense":
                data = (sample + b"~") * (length // (len(sample) + 1))
            else:
                data = bytearray(b"~" * length)
                if density == "sparse" and len(sample) <= length:
                    start = (length - len(sample)) // 2
                    data[start:start + len(sample)] = sample
                data = bytes(data)
            self.assertEqual(cell["input_bytes"], len(data))
            self.assertEqual(cell["input_sha256"], digest(data))
            self.assertEqual(cell["input_recipe_sha256"], digest(json.dumps(recipe, sort_keys=True).encode()))

    def test_literal_miss_prediction_exclusions_remain_measured_jobs(self):
        misses = [cell for cell in self.all_cells() if cell["native_descriptor"]["density"] == "miss"]
        self.assertEqual(Counter(cell["partition"] for cell in misses), {"calibration": 2, "held-out": 46})
        for cell in misses:
            self.assertEqual(cell["operation"], "find")
            self.assertEqual(cell["variant"], "selected")
            self.assertEqual(cell["input_sha256"], digest(b"~" * cell["input_bytes"]))
        for family in ("literal-miss-short", "literal-miss-long", "literal-miss-unicode"):
            self.assertEqual(sum(cell["native_family"] == family for cell in misses), 6)

    def test_materialization_handles_short_zero_and_multibyte_samples(self):
        case = {"sample": "abc"}
        for length, sparse, dense in [
            (0, b"", b""), (2, b"~~", b""), (3, b"abc", b""),
            (4, b"abc~", b"abc~"), (5, b"~abc~", b"abc~"),
            (8, b"~~abc~~~", b"abc~abc~"),
        ]:
            with self.subTest(length=length):
                self.assertEqual(replay.materialize(case, length, "sparse"), sparse)
                self.assertEqual(replay.materialize(case, length, "dense"), dense)
                self.assertEqual(replay.materialize(case, length, "miss"), b"~" * length)
        self.assertEqual(replay.materialize({"sample": "\u00e9"}, 4, "sparse"), b"~\xc3\xa9~")
        with self.assertRaises(ValueError):
            replay.materialize(case, 8, "unknown")

    def test_invalid_shards_are_errors_not_empty_successes(self):
        for shard in (-1, 3, 10):
            with self.subTest(shard=shard), self.assertRaises(ValueError):
                replay.inventory(shard)

    def test_current_inventory_does_not_need_or_rename_historical_cells(self):
        with patch.object(replay, "HERE", self.directory):
            cells = self.all_cells()
        self.assertEqual(len(cells), 1344)
        self.assertNotIn("count-lazy-suffix", {cell["native_family"] for cell in cells})

    def test_inventory_report_preserves_historical_manifests_as_separate_hashes(self):
        paths = [HERE / f"p12_shard{index}_inventory.json" for index in range(3)]
        before = {path: path.read_bytes() for path in paths}
        self.assertTrue(any(b'"count-lazy-suffix"' in data for data in before.values()))
        report = self.run_main()
        self.assertEqual(report["schema"], "regexity-p12-native-v2")
        historical = {row["path"]: row for row in report["historical_inventory"]}
        self.assertEqual(set(historical), {str(path.relative_to(replay.ROOT)) for path in paths})
        for path, data in before.items():
            self.assertEqual(path.read_bytes(), data)
            row = historical[str(path.relative_to(replay.ROOT))]
            self.assertEqual(row["sha256"], digest(data))
            self.assertEqual(row["status"], "historical_only_not_current_inventory")
        self.assertEqual(len(report["cells"]), 448)

    def test_missing_current_family_fails_complete_matrix_audit(self):
        original = replay.contracts

        def missing(table="CASES"):
            cases = original(table)
            if table == "CASES":
                cases.pop("count-exact-literal")
            return cases

        with patch.object(replay, "contracts", side_effect=missing), self.assertRaises(ValueError):
            replay.inventory(0)

    def test_family_filter_cannot_hide_an_unknown_join_in_an_unselected_family(self):
        prefix, cases = self.source_text.split("static CASES: &[Case] = &[", 1)
        self.assertIn("CountExactSelected", cases)
        self.source.write_text(
            prefix + "static CASES: &[Case] = &[" +
            cases.replace("CountExactSelected", "UndeclaredSelected", 1)
        )
        with self.assertRaises((KeyError, ValueError)):
            self.run_main("--family", "primary-exact-literal")
        self.assertFalse(self.output.exists())

    def test_unknown_case_syntax_and_duplicate_family_names_are_rejected(self):
        mutations = [
            self.source_text.replace("    count_case!(", "    unsupported_case!(", 1),
            self.source_text.replace('"count-literal-set"', '"count-exact-literal"', 1),
        ]
        for source in mutations:
            with self.subTest(source=source[:40]):
                self.assertNotEqual(source, self.source_text)
                self.source.write_text(source)
                with self.assertRaises(ValueError):
                    replay.inventory(0)

    def test_changed_variant_or_density_source_expansion_requires_audit(self):
        core = self.core.read_text()
        self.assertIn("for variant in selected forced; do", core)
        self.core.write_text(core.replace("for variant in selected forced; do", "for variant in selected; do"))
        with self.assertRaises(ValueError):
            replay.inventory(0)
        self.core.write_text(core)
        self.assertIn('for density in ["sparse", "dense"]', self.source_text)
        self.source.write_text(self.source_text.replace(
            'for density in ["sparse", "dense"]', 'for density in ["sparse", "bogus"]', 1
        ))
        with self.assertRaises(ValueError):
            replay.inventory(0)

    def test_unknown_requested_family_fails_instead_of_publishing_empty_subset(self):
        with self.assertRaises(SystemExit) as error:
            self.run_main("--family", "not-a-native-family")
        self.assertEqual(error.exception.code, 2)
        self.assertFalse(self.output.exists())

    def test_filtered_diagnostic_retains_exact_source_and_recipe_identity(self):
        report = self.run_main("--family", "primary-exact-literal")
        self.assertEqual(report["family_filter"], ["primary-exact-literal"])
        self.assertTrue(report["cells"])
        self.assertEqual({cell["native_family"] for cell in report["cells"]}, {"primary-exact-literal"})
        self.assertEqual(report["source_sha256"], digest(self.source.read_bytes()))
        self.assertEqual(report["core_recipe_sha256"], digest(self.core.read_bytes()))
        self.assertEqual(report["recipe_sha256"], digest(self.miss.read_bytes()))

    def test_resume_rejects_native_source_and_both_recipe_changes_without_overwrite(self):
        for path in (self.source, self.core, self.miss):
            with self.subTest(path=path.name):
                self.run_main()
                report = self.output.read_bytes()
                original = path.read_bytes()
                path.write_bytes(original + b"\n# changed source fixture\n")
                try:
                    with self.assertRaises(ValueError):
                        self.run_main("--resume")
                    self.assertEqual(self.output.read_bytes(), report)
                finally:
                    path.write_bytes(original)

    def test_resume_rejects_missing_forged_duplicate_and_reordered_native_keys(self):
        report = self.run_main()
        mutations = []
        for key in ("native_key", "native_contract", "input_recipe", "native_descriptor"):
            altered = copy.deepcopy(report)
            altered["cells"][0].pop(key)
            mutations.append(altered)
        altered = copy.deepcopy(report)
        altered["cells"][0]["pattern"] += "forged"
        mutations.append(altered)
        altered = copy.deepcopy(report)
        altered["cells"].append(copy.deepcopy(altered["cells"][0]))
        mutations.append(altered)
        altered = copy.deepcopy(report)
        altered["cells"].reverse()
        mutations.append(altered)
        for index, altered in enumerate(mutations):
            with self.subTest(mutation=index):
                self.output.write_text(json.dumps(altered))
                before = self.output.read_bytes()
                with self.assertRaises((ValueError, KeyError)):
                    self.run_main("--resume")
                self.assertEqual(self.output.read_bytes(), before)


if __name__ == "__main__":
    unittest.main()
