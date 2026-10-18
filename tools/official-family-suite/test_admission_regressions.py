"""Full-observable admission with real retained files; synthetic, not native proof."""

import copy
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import Mock


PACKAGE = Path(__file__).resolve().parent
ROOT = PACKAGE.parents[1]
SPEC = importlib.util.spec_from_file_location("family_admission_collector", PACKAGE / "run.py")
collector = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(collector)


class ObservableCertificateTests(unittest.TestCase):
    def setUp(self):
        (ROOT / "target").mkdir(exist_ok=True)
        temporary = tempfile.TemporaryDirectory(dir=ROOT / "target")
        self.addCleanup(temporary.cleanup)
        self.output = Path(temporary.name)
        self.job = {
            "target": "p12_family_attribution", "scope": "core",
            "name": "fixture", "length": 256, "regime": "sparse",
            "variant": "selected", "pointer_boundary": False, "operation": "Find",
            "partition": "heldout", "reference_status": "gap-no-original-independent-reference",
        }
        self.data = b"x" * 256
        self.row = {
            "job": self.job, "input_sha256": collector.sha(self.data),
            "actual_length": len(self.data),
        }
        self.binary = {"path": str((self.output / "measured").relative_to(ROOT)), "sha256": "a" * 64}
        self.control = {"path": str((self.output / "oracle").relative_to(ROOT)), "sha256": "b" * 64}
        self.oracle = {
            "job": self.job, "answer": 131, "control": 131,
            "input_sha256": self.row["input_sha256"], "measured": False,
            "scope": "separate-process-correctness-only",
            "observations": {"operation": "Find", "selected": [126, 130], "forced": [126, 130]},
        }
        self.guard = Mock(spec=collector.FrozenSource)

    def write(self, name, data):
        path = self.output / name
        path.write_bytes(data if isinstance(data, bytes) else data.encode())
        return path

    def certificate(self):
        job = self.write("job.json", json.dumps(self.job))
        oracle = self.write("oracle.log", json.dumps(self.oracle))
        input_path = self.write("input.bin", self.data)
        measured = self.write(
            "measured.log",
            f"OFFICIAL_FAMILY_INPUT {len(self.data)} {collector.sha(self.data)}\n",
        )
        profile_path = self.write(
            "callgrind.out",
            f"cmd: {ROOT / self.binary['path']}\nevents: Ir\nsummary: 1\n"
            "fn=regexity_official_family_measure_boundary\n",
        )
        profile = collector.read_profile(profile_path, self.binary)
        raw = collector.archive(
            self.output / "raw.tar.gz", [job, oracle, input_path, measured, profile_path])
        return {
            "job": self.job, "input_sha256": collector.sha(self.data),
            "executable_sha256": self.binary["sha256"],
            "oracle_executable_sha256": self.control["sha256"],
            "raw_archive": raw, "job_file": collector.retained(job),
            "oracle_log": collector.retained(oracle), "oracle": self.oracle,
            "input": collector.retained(input_path), "log": collector.retained(measured),
            "home": str(self.output / "home"),
            "invocation": [
                str(ROOT / self.binary["path"]), "*::original_cold", "--nocapture",
                "--home", str(self.output / "home")],
            "oracle_invocation": [str(ROOT / self.control["path"]), "oracle", str(job)],
            "callback_environment": {
                "OFFICIAL_FAMILY_TARGET": self.job["target"],
                "OFFICIAL_FAMILY_JOB": str(job), "OFFICIAL_FAMILY_INPUT": str(input_path)},
            "profiles": [profile], "Ir": 1,
            "profile_symbol": "regexity_official_family_measure_boundary",
        }

    def verify(self):
        collector.verify_certificate(
            self.certificate(), self.row, self.guard, self.binary, self.control)

    def test_equal_full_find_spans_are_admitted(self):
        self.verify()

    def test_same_end_checksum_but_wrong_start_is_rejected_for_either_route(self):
        for variant in ("selected", "forced"):
            with self.subTest(variant=variant):
                self.oracle["observations"][variant] = [125, 130]
                with self.assertRaises(ValueError):
                    self.verify()
                self.oracle["observations"][variant] = [126, 130]

    def test_equal_nine_slot_optional_captures_including_group_zero_are_admitted(self):
        self.job["operation"] = "Captures"
        captures = [[126, 130], [126, 127], None, [128, 130], None, None, None, None, None]
        self.oracle.update(answer=9, control=9)
        self.oracle["observations"] = {
            "operation": "Captures", "selected": captures, "forced": copy.deepcopy(captures)}
        self.verify()

    def test_nine_capture_slots_with_changed_boundaries_are_rejected(self):
        self.job["operation"] = "Captures"
        captures = [[126, 130], [126, 127], None, [128, 130], None, None, None, None, None]
        self.oracle.update(answer=9, control=9)
        for variant in ("selected", "forced"):
            for index in (0, 1, 3):
                with self.subTest(variant=variant, group=index):
                    self.oracle["observations"] = {
                        "operation": "Captures", "selected": copy.deepcopy(captures),
                        "forced": copy.deepcopy(captures)}
                    self.oracle["observations"][variant][index][0] -= 1
                    self.assertEqual(len(self.oracle["observations"][variant]), 9)
                    with self.assertRaises(ValueError):
                        self.verify()

    def test_equal_absent_find_is_admitted(self):
        self.oracle.update(answer=0, control=0)
        self.oracle["observations"].update(selected=None, forced=None)
        self.verify()

    def test_missing_full_observation_cannot_admit_matching_reduced_answers(self):
        del self.oracle["observations"]
        with self.assertRaises((ValueError, KeyError)):
            self.verify()

    def test_observable_operation_must_match_selected_job(self):
        self.oracle["observations"]["operation"] = "Count"
        self.oracle["observations"].update(selected=131, forced=131)
        with self.assertRaises(ValueError):
            self.verify()

    def test_rebound_input_certificate_is_rejected(self):
        self.oracle["input_sha256"] = collector.sha(b"different input")
        with self.assertRaises(ValueError):
            self.verify()

    def test_measured_process_is_not_a_separate_oracle(self):
        self.oracle["measured"] = True
        with self.assertRaises(ValueError):
            self.verify()

    def test_equal_malformed_find_spans_are_not_full_observations(self):
        for value in (131, [], [130], [125, 130, 131], [-1, 130], [130, 125],
                      [0, 257], [False, 130], ["125", 130]):
            with self.subTest(value=value):
                self.oracle["observations"].update(selected=value, forced=value)
                with self.assertRaises(ValueError):
                    self.verify()

    def test_missing_group_zero_is_not_an_indexed_capture_certificate(self):
        self.job["operation"] = "Captures"
        for value in ([], [None] * 9, [[-1, 130]] + [None] * 8):
            with self.subTest(value=value):
                self.oracle["observations"] = {
                    "operation": "Captures", "selected": value, "forced": value}
                with self.assertRaises(ValueError):
                    self.verify()


class LiteralMissInventoryTests(unittest.TestCase):
    NAMES = (
        "primary-exact-literal", "literal-miss-bytes", "literal-miss-foobar",
        "literal-miss-qwerty", "literal-miss-repeated", "literal-miss-short",
        "literal-miss-long", "literal-miss-unicode",
    )
    LENGTHS = (256, 257, 4096, 4097, 8192, 8193)

    def setUp(self):
        def row(name, length, scope, operation="Find", byte_mode=False, dialect="Rust"):
            return {
                "job": {
                    "target": "p12_family_attribution", "name": name, "length": length,
                    "scope": scope, "operation": operation, "variant": "selected",
                    "partition": "calibration" if name == "primary-exact-literal"
                    and length in (256, 4096) else "held-out",
                },
                "compiler_job": False, "repetitions": 1, "setup_search_calls": 0,
                "temperature": "cold-first-operation", "input_sha256": "a" * 64,
                "bytes": byte_mode, "dialect": dialect,
            }
        runtime = [
            row("count-cps" if index == 0 else f"core-{index}", 256, "core",
                operation="Count" if index < 48 else "Find", byte_mode=index < 112,
                dialect="DotNet" if index == 0 else "Rust")
            for index in range(1152)
        ]
        self.literal = [
            row(name, length, "literal-miss") for name in self.NAMES for length in self.LENGTHS]
        runtime.extend(self.literal)
        self.inventory = {
            "runtime": runtime,
            "compiler": [{"compiler_job": True, "matching_runtime_ir": False} for _ in range(144)],
            "core_operations": {"Count": 23, "Find": 47, "Captures": 1, "IsMatch": 1},
        }

    def verify(self):
        collector.validate_inventory("p12_family_attribution", self.inventory)

    def test_exact_original_48_members_and_two_calibration_members_are_admitted(self):
        self.verify()
        actual = {(row["job"]["name"], row["job"]["length"]) for row in self.literal}
        self.assertEqual(actual, {(name, length) for name in self.NAMES for length in self.LENGTHS})
        calibration = {
            (row["job"]["name"], row["job"]["length"]) for row in self.literal
            if row["job"]["partition"] == "calibration"}
        self.assertEqual(calibration, {
            ("primary-exact-literal", 256), ("primary-exact-literal", 4096)})
        self.assertEqual(sum(row["job"]["partition"] == "held-out" for row in self.literal), 46)

    def test_wrong_literal_member_with_same_total_is_rejected(self):
        self.literal[-1]["job"]["name"] = "substituted-literal"
        with self.assertRaises(ValueError):
            self.verify()

    def test_wrong_length_with_same_total_is_rejected(self):
        self.literal[-1]["job"]["length"] = 8194
        with self.assertRaises(ValueError):
            self.verify()

    def test_partitions_cannot_be_swapped_while_retaining_two_and_46_totals(self):
        self.literal[0]["job"]["partition"] = "held-out"
        self.literal[1]["job"]["partition"] = "calibration"
        with self.assertRaises(ValueError):
            self.verify()


if __name__ == "__main__":
    unittest.main()
