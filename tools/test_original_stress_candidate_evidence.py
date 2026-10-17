"""Reconcile all original stress results using only committed native evidence."""

import gzip
import hashlib
import json
from pathlib import Path, PurePosixPath
import shlex
import sys
import tarfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
RUNS = ROOT / "benches/performance_runs"
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(RUNS))

from native_source import digest, instruction_count
from native_region_artifact import profile_header_sha256
from pike_native import PRODUCTION

FINGERPRINT = "7f85fd62c09de49c40f64a735067c7f3f2c19df1a9b05738506eafc2764add3e"
PREFIX = "sswork_stress_00_29"


def sha(data):
    return hashlib.sha256(data).hexdigest()


class OriginalStressEvidenceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.summary = json.loads((RUNS / f"{PREFIX}.json").read_bytes())
        cls.records = json.loads(gzip.decompress(
            (RUNS / f"{PREFIX}_measurements.json.gz").read_bytes()))
        with tarfile.open(RUNS / f"{PREFIX}_raw.tar.gz", "r:gz") as archive:
            members = archive.getmembers()
            names = [member.name for member in members]
            if len(names) != len(set(names)):
                raise ValueError("duplicate archive member")
            for member in members:
                path = PurePosixPath(member.name)
                if (member.issym() or member.islnk() or path.is_absolute()
                        or ".." in path.parts or not path.is_relative_to("target")):
                    raise ValueError("unsafe retained evidence member")
            cls.files = {member.name: archive.extractfile(member).read()
                         for member in members if member.isfile()}
            cls.modes = {member.name: member.mode
                         for member in members if member.isfile()}

    def test_complete_registry_and_truthful_loss_denominator(self):
        self.assertEqual(len(self.records), 30)
        self.assertEqual([r["case_index"] for r in self.summary["rows"]], list(range(30)))
        self.assertEqual([r["parity"]["index"] for r in self.records], list(range(30)))
        self.assertEqual(self.summary["counts"], {"original": {"win": 29, "loss": 1}})
        self.assertFalse(self.summary["global_coverage_complete"])
        self.assertEqual([r["case_index"] for r in self.summary["rows"]
                          if r["result"] == "loss"], [3])
        self.assertEqual([r["case_index"] for r in self.summary["rows"]
                          if 100 * r["regexity_Ir"] > 85 * r["reference_Ir"]],
                         [3, 6, 15, 21])
        for name, expected in self.summary["artifacts"].items():
            self.assertEqual(sha((RUNS / name).read_bytes()), expected)
        for row, record in zip(self.summary["rows"], self.records, strict=True):
            raw = self.files[f"target/stress-matrix/{row['case_index']:02}/measurement.json"]
            self.assertEqual(json.loads(raw), record)
            self.assertEqual(sha(raw), row["measurement_sha256"])
            self.assertEqual(row["temperature"], "original_setup")
            self.assertEqual(row["status"], "measured")
        self.assertFalse(any(name.endswith("/failure.json") for name in self.files))

    def test_same_candidate_source_and_unchanged_original_setup_contract(self):
        sources = self.records[0]["source_identity"]["source_sha256"]
        self.assertEqual(self.summary["production_fingerprint"], FINGERPRINT)
        for index, record in enumerate(self.records):
            with self.subTest(case=index):
                identity = record["source_identity"]
                self.assertEqual(record["schema"], "regexity-original-stress-native-v2")
                self.assertEqual(identity["production_ref"], self.summary["production_ref"])
                self.assertEqual(identity["production_fingerprint"], FINGERPRINT)
                self.assertEqual(identity["expected_source_fingerprint"], FINGERPRINT)
                self.assertEqual(identity["source_sha256"], sources)
                production = {name: value for name, value in sources.items()
                              if any(name == prefix or name.startswith(prefix + "/")
                                     for prefix in PRODUCTION)}
                self.assertEqual(digest(production), FINGERPRINT)
                self.assertEqual(sources["crates/regexity/benches/stress_gungraun.rs"],
                                 "8f93c7d2078262e2cf9b726a69880e45144a0948fc5bcc35a006c2b703805866")
                self.assertEqual(record["recipe"]["case_index"], index)
                self.assertEqual(record["recipe"]["lifecycle"],
                                 "Original selected setup does not search selected; reference retains its original presearch")
                self.assertEqual(identity["environment"]["REGEXITY_ORIGINAL_STRESS_INDEX"],
                                 str(index))
                self.assertEqual(identity["environment"]["CARGO_BUILD_JOBS"], "1")

    def test_isolated_native_oracle_original_repetitions_and_arm_setup(self):
        four_repetitions = {0, 3, 5, 9, 10, 11, 12, 16, 25, 29}
        for index, record in enumerate(self.records):
            with self.subTest(case=index):
                parity = record["parity"]
                self.assertEqual(parity["iterations"], 4 if index in four_repetitions else 512)
                self.assertEqual(parity["regexity"], parity["expected"])
                self.assertEqual(parity["reference"], parity["expected"])
                self.assertEqual(self.summary["rows"][index]["expected_matches"],
                                 parity["expected"])
                oracle = record["oracle"]
                log = self.files[oracle["log"]]
                self.assertEqual(sha(log), oracle["log_sha256"])
                attestations = [json.loads(line.split("ORIGINAL_STRESS ", 1)[1])
                                for line in log.decode().splitlines()
                                if line.startswith("ORIGINAL_STRESS ")]
                self.assertEqual(attestations, [parity])
                self.assertEqual(len(oracle["command"]), 1)
                self.assertTrue(oracle["command"][0].endswith("/" + oracle["artifact"]["path"]))
                expected = {key: value for key, value in parity.items()
                            if key not in ("regexity", "reference")}
                for engine in ("regexity", "reference"):
                    lines = self.files[f"target/stress-matrix/{index:02}/{engine}.log"]
                    setups = {line.split("ORIGINAL_STRESS_SETUP ", 1)[1]
                              for line in lines.decode().splitlines()
                              if "ORIGINAL_STRESS_SETUP " in line}
                    self.assertEqual(len(setups), 1)
                    self.assertEqual(json.loads(setups.pop()),
                                     {"engine": engine, "contract": expected})

    def test_all_sixty_retained_native_and_oracle_elf_certificates(self):
        for index, record in enumerate(self.records):
            for artifact in (record["artifact"], record["oracle"]["artifact"]):
                with self.subTest(case=index, artifact=artifact["name"]):
                    path = artifact["path"]
                    self.assertTrue(self.files[path].startswith(b"\x7fELF"))
                    self.assertEqual(sha(self.files[path]), artifact["sha256"])
                    self.assertEqual(self.modes[path] & 0o222, 0)
                    self.assertNotEqual(self.modes[path] & 0o111, 0)
                    certificate = str(PurePosixPath(path).parent /
                                      f"{artifact['name']}-executable.json")
                    self.assertEqual(json.loads(self.files[certificate]), artifact)
                    self.assertEqual(artifact["frozen"], digest(record["source_identity"]))
                    recipe = record["recipe"]
                    if artifact["name"] == "native_parity":
                        recipe = recipe | {"purpose": "Separate-process exact original reduction parity"}
                    self.assertEqual(artifact["recipe"], digest(recipe))
                    self.assertEqual(artifact["environment"],
                                     record["source_identity"]["environment"])

    def test_all_sixty_positive_actual_ir_profiles_and_exact_invocations(self):
        for index, (record, row) in enumerate(zip(self.records, self.summary["rows"], strict=True)):
            self.assertEqual(set(record["profiles"]), {"regexity", "reference"})
            for engine, column, selector_index in (
                ("regexity", "regexity_Ir", 0),
                ("reference", "reference_Ir", 1),
            ):
                with self.subTest(case=index, engine=engine):
                    profile = record["profiles"][engine]
                    raw = self.files[profile["profile"]]
                    self.assertEqual(sha(raw), profile["profile_sha256"])
                    self.assertEqual(profile_header_sha256(raw), profile["header_sha256"])
                    count = instruction_count(raw, profile["profile"])
                    self.assertGreater(count, 0)
                    self.assertEqual(count, profile["Ir"])
                    self.assertEqual(count, row[column])
                    commands = [line for line in raw.decode().splitlines()
                                if line.startswith("cmd:")]
                    self.assertEqual(commands, [profile["command"]])
                    command = shlex.split(commands[0].removeprefix("cmd:"))
                    # The original literal-set case has its own pair of native bodies.
                    selector = f"{selector_index + (2 if index == 29 else 0):05}"
                    self.assertEqual(command[1:], ["--gungraun-run", "00000", selector, "00000"])
                    self.assertEqual(command[0], record["commands"][engine][0])
                    self.assertTrue(command[0].endswith("/" + record["artifact"]["path"]))
                    self.assertEqual(profile["executable_sha256"], record["artifact"]["sha256"])
                    self.assertEqual(profile["identity_sha256"], digest(record["artifact"]))
            result = "win" if row["regexity_Ir"] < row["reference_Ir"] else "loss"
            self.assertEqual(row["result"], result)


if __name__ == "__main__":
    unittest.main()
