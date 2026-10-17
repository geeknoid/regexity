"""Focused contract guards; synthetic profiles here are unit-test fixtures only."""

import copy
import importlib.util
import json
from pathlib import Path
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
PACKAGE = ROOT / "tools/official-batch-suite"
sys.path.insert(0, str(PACKAGE))
spec = importlib.util.spec_from_file_location("official_batch_runner", PACKAGE / "run.py")
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)
from matrix import inventory, literal_input


class OfficialBatchContracts(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.matrix = inventory()
        cls.batch = [cell for cell in cls.matrix["cells"] if cell["suite"] == "batch"]
        cls.literal = cls.matrix["cells"][-1]

    def test_full_grain_preserves_all_member_aliases_and_modes(self):
        self.assertEqual(len(self.batch), 1144)
        self.assertEqual(len({cell["id"] for cell in self.batch}), 1144)
        self.assertEqual(sum(len(runner.selectors([cell])) for cell in self.batch), 2288)
        duplicates = [cell for cell in self.batch if cell["cohort"] == "duplicates"]
        self.assertEqual(len(duplicates), 286)
        self.assertEqual(len({cell["pattern"] for cell in duplicates}), 1)
        self.assertEqual({cell["mode"] for cell in duplicates}, {"independent", "batch"})

    def test_build_mutations_never_become_matching_jobs(self):
        axes = self.matrix["compiler_axes"]
        self.assertEqual(len(axes), 144)
        self.assertEqual(len({cell["id"] for cell in axes}), 144)
        self.assertEqual({cell["mutation"] for cell in axes}, {"none", "first", "last"})
        self.assertTrue(all(cell["matching_Ir"] is None for cell in axes))
        self.assertTrue(all(cell["status"] == "not_run_compiler_axis" for cell in axes))
        self.assertEqual(self.matrix["generator_analysis_rows"], 48)

    def test_literal_has_only_original_cold_unpaired_arm(self):
        self.assertEqual(len(literal_input()), 70015)
        self.assertEqual(self.literal["literal_count"], 2663)
        self.assertEqual(self.literal["input_sha256"],
                         "379e83970c608da08f847b24ea7131751bf0e2593c9548520b469fba3148124f")
        self.assertEqual(self.literal["reference_status"], "missing_original_reference")
        self.assertEqual(runner.selectors([self.literal]), [(0, "regexity", "*::dictionary")])
        self.assertTrue(all(cell["status"] == "not_run" for cell in self.matrix["cells"]))

    def oracle(self, contracts):
        return [{
            "member": cell["member"], "iterations": 1, "input_bytes": cell["input_bytes"],
            "input_sha256": cell["input_sha256"], "reference_status": cell["reference_status"],
            "pattern": cell.get("pattern"), "regexity": 1,
            "reference": 1 if cell["suite"] == "batch" else None,
        } for cell in contracts]

    def read_oracle(self, records, contracts):
        with tempfile.TemporaryDirectory(dir=ROOT / "target") as directory:
            path = Path(directory) / "oracle.log"
            path.write_text("OFFICIAL_BATCH_ORACLE " + json.dumps(records) + "\n")
            return runner.oracle_records(path, contracts)

    def test_genuine_original_reference_and_native_input_required(self):
        contracts = self.batch[:1]
        original = self.oracle(contracts)
        self.assertEqual(self.read_oracle(original, contracts), original)
        for key, value in (
            ("reference", None), ("reference", True), ("reference", 2),
            ("pattern", "proxy"), ("input_sha256", "wrong"), ("input_bytes", 32),
            ("iterations", 128), ("iterations", True), ("member", 1),
            ("reference_status", "independent_companion"),
        ):
            with self.subTest(key=key, value=value):
                changed = copy.deepcopy(original)
                changed[0][key] = value
                with self.assertRaises(ValueError):
                    self.read_oracle(changed, contracts)

    def test_literal_assertion_is_not_a_fabricated_reference(self):
        contracts = [self.literal]
        original = self.oracle(contracts)
        self.assertEqual(self.read_oracle(original, contracts), original)
        for key, value in (("reference", 1), ("regexity", 0),
                           ("reference_status", "original_regex_arm")):
            changed = copy.deepcopy(original)
            changed[0][key] = value
            with self.assertRaises(ValueError):
                self.read_oracle(changed, contracts)

    def test_order_and_member_multiplicity_are_not_deduplicated(self):
        contracts = [cell for cell in self.batch if cell["cohort"] == "duplicates"
                     and cell["size"] == 2 and cell["mode"] == "batch"]
        original = self.oracle(contracts)
        self.assertEqual(len(self.read_oracle(original, contracts)), 2)
        for changed in (original[:1], list(reversed(original)), [original[0], original[0]]):
            with self.assertRaises(ValueError):
                self.read_oracle(changed, contracts)

    def test_profile_requires_raw_positive_unambiguous_ir(self):
        good = b"events: Ir Dr\nsummary: 9 4\n"
        self.assertEqual(runner.instruction_count(good, "unit fixture"), 9)
        for data in (b"events: Ir\nsummary: 0\n", b"events: Ir\nsummary: -1\n",
                     good + b"summary: 9 4\n", b"events: Ir Ir\nsummary: 9 9\n",
                     b"events: Dr\nsummary: 9\n", b"events: Ir\nsummary: 1.2\n"):
            with self.assertRaises(ValueError):
                runner.instruction_count(data, "unit fixture")

    def test_recipe_preserves_original_setup_and_missing_reference(self):
        batch = runner.recipe_for("duplicates/1/batch", self.batch[:1], "source-hash")
        self.assertFalse(batch["extra_warmup"])
        self.assertEqual(batch["iterations"], 1)
        self.assertIn("parity-searches both engines", batch["setup"])
        literal = runner.recipe_for("literal", [self.literal], None)
        self.assertIn("no search warmup", literal["setup"])
        self.assertEqual(literal["reference"], "missing_original_reference")

    def test_initial_report_has_no_claimed_measurements(self):
        rows = runner.report_cells(self.matrix, {})
        self.assertEqual(len(rows), 1145)
        self.assertTrue(all(cell["status"] == "not_run" for cell in rows.values()))
        self.assertTrue(all("regexity_ir" not in cell for cell in rows.values()))

    def test_resume_rejects_certificate_or_membership_mutation_before_execution(self):
        contracts = self.batch[:1]
        original = {
            "schema": "regexity-official-batch-certificate-v1",
            "group": "duplicates/1/independent", "contracts": contracts,
            "profiles": {"0/regexity": {"Ir": 17}},
        }
        original["certificate_sha256"] = runner.digest(original)
        for key, changed in (
            ("group", "duplicates/1/batch"), ("contracts", []),
            ("profiles", {"0/regexity": {"Ir": 0}}), ("certificate_sha256", "wrong"),
        ):
            record = copy.deepcopy(original)
            record[key] = changed
            with self.assertRaises(ValueError):
                runner.verify(None, record, contracts, "duplicates/1/independent")

    def test_native_builds_use_original_generator_and_private_workspace(self):
        command = runner.build_command("official-batch-generator")
        self.assertEqual(command[-2:], ["--bin", "official-batch-generator"])
        self.assertIn(str(PACKAGE / "Cargo.toml"), command)
        self.assertIn("--locked", command)
        native = runner.build_command("official_batch")
        self.assertEqual(native[:2], ["cargo", "bench"])
        self.assertEqual(native[-3:], ["--bench", "official_batch", "--no-run"])


if __name__ == "__main__":
    unittest.main()
