"""Original native setup certificates must not admit historical warmed evidence."""

import copy
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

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

    def evidence_fixture(self):
        # Synthetic native bytes/counters exercise admission only, never performance.
        temporary = tempfile.TemporaryDirectory(dir=self.log.parent, prefix="evidence-")
        self.addCleanup(temporary.cleanup)
        root = Path(temporary.name)
        source = root / "fixture.rs"
        source.write_text("synthetic test fixture")
        identity = {
            "environment": {"REGEXITY_ORIGINAL_STRESS_INDEX": "0"},
            "source_sha256": {"fixture.rs": matrix.sha(source.read_bytes())},
        }
        record = copy.deepcopy(self.record)
        record.update(source_identity=identity, parity=self.parity.copy(),
                      profiles={}, commands={})
        for name, directory, key in (
            ("stress_warmed", "artifact", "artifact"),
            ("native_parity", "oracle-artifact", "oracle"),
        ):
            parent = root / "target/case" / directory
            parent.mkdir(parents=True, mode=0o700)
            binary = parent / name
            binary.write_bytes(b"\x7fELF synthetic-test-only")
            binary.chmod(0o555)
            recipe = record["recipe"]
            if key == "oracle":
                recipe = recipe | {"purpose": "Separate-process exact original reduction parity"}
            artifact = {
                "name": name, "path": str(binary.relative_to(root)),
                "sha256": matrix.sha(binary.read_bytes()),
                "frozen": matrix.digest(identity), "recipe": matrix.digest(recipe),
                "environment": identity["environment"].copy(),
            }
            (parent / f"{name}-executable.json").write_text(json.dumps(artifact))
            if key == "oracle":
                oracle_log = root / "target/case/oracle.log"
                oracle_log.write_text("ORIGINAL_STRESS " + json.dumps(self.parity) + "\n")
                record[key] = {
                    "artifact": artifact, "command": [str(binary)],
                    "log": str(oracle_log.relative_to(root)),
                    "log_sha256": matrix.sha(oracle_log.read_bytes()),
                }
            else:
                record[key] = artifact
        for engine in ("regexity", "reference"):
            home = root / "target/case" / engine
            home.mkdir()
            raw = home / "native.out"
            command = f"cmd: {root / record['artifact']['path']} --gungraun-run 00000"
            data = (command + "\nevents: Ir\nsummary: 17\n\nob=fixture\n").encode()
            raw.write_bytes(data)
            record["profiles"][engine] = {
                "profile": str(raw.relative_to(root)), "profile_sha256": matrix.sha(data),
                "header_sha256": matrix.profile_header_sha256(data), "Ir": 17,
                "command": command, "executable_sha256": record["artifact"]["sha256"],
                "identity_sha256": matrix.digest(record["artifact"]),
            }
            record["commands"][engine] = [
                str(root / record["artifact"]["path"]), "*::" + engine,
                "--nocapture", "--home", str(home),
            ]
            (home.parent / f"{engine}.log").write_text(self.setup_line(engine))
        return root, record

    def test_complete_retained_evidence_is_admitted_without_native_tools(self):
        root, record = self.evidence_fixture()
        with patch.object(matrix, "ROOT", root):
            matrix.verify_stress_evidence(record)

    def test_missing_modified_writable_or_nonprivate_native_and_oracle_elf_is_rejected(self):
        for key in ("artifact", "oracle"):
            for mutation in ("missing", "bytes", "writable", "nonprivate", "certificate"):
                with self.subTest(artifact=key, mutation=mutation):
                    root, record = self.evidence_fixture()
                    artifact = record[key] if key == "artifact" else record[key]["artifact"]
                    binary = root / artifact["path"]
                    if mutation == "missing":
                        binary.unlink()
                    elif mutation == "bytes":
                        binary.chmod(0o755)
                        binary.write_bytes(b"\x7fELF changed")
                        binary.chmod(0o555)
                    elif mutation == "writable":
                        binary.chmod(0o755)
                    elif mutation == "nonprivate":
                        binary.parent.chmod(0o755)
                    else:
                        certificate = binary.parent / f"{artifact['name']}-executable.json"
                        certificate.write_text("{}")
                    with patch.object(matrix, "ROOT", root), self.assertRaises(ValueError):
                        matrix.verify_stress_evidence(record)

    def test_changed_oracle_log_command_or_parity_is_rejected(self):
        for mutation in ("missing", "bytes", "command", "parity"):
            with self.subTest(mutation=mutation):
                root, record = self.evidence_fixture()
                log = root / record["oracle"]["log"]
                if mutation == "missing":
                    log.unlink()
                elif mutation == "bytes":
                    log.write_text("not an oracle")
                elif mutation == "command":
                    record["oracle"]["command"] = ["/unrelated/native_parity"]
                else:
                    record["parity"]["index"] = 1
                with patch.object(matrix, "ROOT", root), self.assertRaises(ValueError):
                    matrix.verify_stress_evidence(record)

    def test_changed_source_profile_counter_binding_or_setup_is_rejected(self):
        for mutation in ("source", "counter", "identity", "command", "setup"):
            with self.subTest(mutation=mutation):
                root, record = self.evidence_fixture()
                if mutation == "source":
                    (root / "fixture.rs").write_text("changed")
                elif mutation == "counter":
                    record["profiles"]["regexity"]["Ir"] = 18
                elif mutation == "identity":
                    record["profiles"]["regexity"]["identity_sha256"] = "0" * 64
                elif mutation == "command":
                    record["commands"]["regexity"][1] = "*::reference"
                else:
                    (root / "target/case/regexity.log").write_text(
                        "ORIGINAL_STRESS " + json.dumps(self.parity))
                with patch.object(matrix, "ROOT", root), self.assertRaises(ValueError):
                    matrix.verify_stress_evidence(record)


if __name__ == "__main__":
    unittest.main()
