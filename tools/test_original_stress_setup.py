"""Original native setup certificates must not admit historical warmed evidence."""

import copy
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


collector = load("original_stress_collector", ROOT / "tools/stress-warmed/run.py")
matrix = load("original_stress_matrix", ROOT / "tools/sherlock-matrix.py")


class OriginalStressSetupTests(unittest.TestCase):
    def setUp(self):
        directory = ROOT / "target"
        directory.mkdir(exist_ok=True)
        temporary = tempfile.TemporaryDirectory(dir=directory, prefix="stress-setup-test-")
        self.addCleanup(temporary.cleanup)
        self.log = Path(temporary.name) / "native.log"
        self.parity = {
            "index": 0, "name": "original-case", "pattern": "a",
            "iterations": 4, "expected": 1, "regexity": 1, "reference": 1,
            "input_bytes": 1, "input_sha256": "a" * 64,
        }
        self.contract = {key: value for key, value in self.parity.items()
                         if key not in ("regexity", "reference")}
        self.record = {
            "schema": "regexity-original-stress-native-v2",
            "recipe": {
                "lifecycle": "Original selected setup does not search selected; reference retains its original presearch",
            },
            "oracle": {"artifact": {"sha256": "b" * 64}, "log_sha256": "c" * 64},
        }

    def setup_line(self, engine="regexity", contract=None):
        return "ORIGINAL_STRESS_SETUP " + json.dumps({
            "engine": engine, "contract": self.contract if contract is None else contract,
        }) + "\n"

    def test_each_original_arm_accepts_only_its_own_setup(self):
        for engine in ("regexity", "reference"):
            with self.subTest(engine=engine):
                self.log.write_text(self.setup_line(engine))
                collector.verify_setup(self.log, engine, self.parity)

    def test_missing_or_old_warmed_attestation_is_not_native_setup(self):
        for text in ("", "ORIGINAL_STRESS " + json.dumps(self.parity) + "\n"):
            with self.subTest(text=text):
                self.log.write_text(text)
                with self.assertRaisesRegex(ValueError, "only its own original setup"):
                    collector.verify_setup(self.log, "regexity", self.parity)

    def test_wrong_engine_or_additional_engine_setup_is_rejected(self):
        for text in (self.setup_line("reference"),
                     self.setup_line() + self.setup_line("reference")):
            with self.subTest(text=text):
                self.log.write_text(text)
                with self.assertRaises(ValueError):
                    collector.verify_setup(self.log, "regexity", self.parity)

    def test_every_selector_input_repetition_and_expected_field_is_bound(self):
        for key in self.contract:
            with self.subTest(field=key):
                modified = self.contract | {key: "different"}
                self.log.write_text(self.setup_line(contract=modified))
                with self.assertRaisesRegex(ValueError, "differs from separate oracle"):
                    collector.verify_setup(self.log, "regexity", self.parity)

    def test_empty_input_zero_matches_and_last_original_case_are_valid_contracts(self):
        self.parity.update(index=29, input_bytes=0, expected=0, regexity=0, reference=0)
        self.contract = {key: value for key, value in self.parity.items()
                         if key not in ("regexity", "reference")}
        self.log.write_text(self.setup_line())
        collector.verify_setup(self.log, "regexity", self.parity)

    def test_actual_oracle_attestation_is_distinct_from_native_setup(self):
        self.log.write_text(
            self.setup_line() + "ORIGINAL_STRESS " + json.dumps(self.parity) + "\n")
        self.assertEqual(collector.read_parity(self.log), self.parity)
        self.log.write_text(self.setup_line())
        with self.assertRaisesRegex(ValueError, "separate oracle"):
            collector.read_parity(self.log)

    def test_original_matrix_accepts_only_new_lifecycle_with_separate_oracle(self):
        matrix.verify_stress_lifecycle(self.record)
        for change in (
            {"schema": "regexity-original-stress-warmed-v1"},
            {"recipe": {"lifecycle": "both engines warmed"}},
            {"oracle": {"artifact": {}, "log_sha256": "c" * 64}},
            {"oracle": {"artifact": {"sha256": "b" * 64}, "log_sha256": ""}},
        ):
            with self.subTest(change=change):
                with self.assertRaises(ValueError):
                    matrix.verify_stress_lifecycle(self.record | copy.deepcopy(change))

    def test_ambiguous_oracle_or_conflicting_native_setup_is_rejected(self):
        self.log.write_text(
            "ORIGINAL_STRESS " + json.dumps(self.parity) + "\n"
            "ORIGINAL_STRESS " + json.dumps(self.parity | {"index": 1}) + "\n")
        with self.assertRaisesRegex(ValueError, "exactly one"):
            collector.read_parity(self.log)
        self.log.write_text(
            self.setup_line() + self.setup_line(contract=self.contract | {"iterations": 512}))
        with self.assertRaisesRegex(ValueError, "only its own original setup"):
            collector.verify_setup(self.log, "regexity", self.parity)


if __name__ == "__main__":
    unittest.main()
