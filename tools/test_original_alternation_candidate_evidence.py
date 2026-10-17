"""Independently reconcile the four retained original native alternation cases."""

import hashlib
import json
from pathlib import Path, PurePosixPath
import shlex
import sys
import tarfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "benches/performance_runs"))

from native_source import digest, instruction_count
from native_region_artifact import profile_header_sha256
from pike_native import PRODUCTION

REPORT = ROOT / "benches/performance_runs/sswork_hal_alternation_results.json"
FINGERPRINT = "7f85fd62c09de49c40f64a735067c7f3f2c19df1a9b05738506eafc2764add3e"
ENGINES = ("ours", "forced-cps", "regex")


def sha(data):
    return hashlib.sha256(data).hexdigest()


class OriginalAlternationEvidenceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.summary = json.loads(REPORT.read_text())
        cls.cases = []
        for row in cls.summary["rows"]:
            path = ROOT / row["raw_archive"]
            archive = cls.enterClassContext(tarfile.open(path, "r:gz"))
            members = archive.getmembers()
            names = [member.name for member in members]
            if len(names) != len(set(names)):
                raise ValueError("duplicate archive member")
            if any(member.issym() or member.islnk() or
                   PurePosixPath(member.name).is_absolute() or
                   ".." in PurePosixPath(member.name).parts for member in members):
                raise ValueError("native evidence archive must contain only local files")
            files = {
                member.name: archive.extractfile(member).read()
                for member in members if member.isfile()
            }
            measurements = [name for name in files if name.endswith("/measurement.json")]
            if len(measurements) != 1:
                raise ValueError("expected one original native measurement per archive")
            directory = str(PurePosixPath(measurements[0]).parent)
            cls.cases.append((row, path, files, directory,
                              json.loads(files[measurements[0]])))

    def test_complete_original_registry_and_immutable_archive_hashes(self):
        self.assertEqual([row["case_index"] for row in self.summary["rows"]], [0, 1, 2, 3])
        self.assertEqual([row["selector"] for row in self.summary["rows"]], [16, 32, 64, 96])
        for row, path, files, _, measured in self.cases:
            with self.subTest(case=row["case_index"]):
                self.assertEqual(sha(path.read_bytes()), row["raw_archive_sha256"])
                self.assertFalse(any(name.endswith("/failure.json") for name in files))
                self.assertEqual(measured["schema"], "regexity-original-official-bounded-v1")
                self.assertEqual(set(measured["profiles"]), set(ENGINES))
                self.assertEqual(set(measured["commands"]), set(ENGINES))
                self.assertTrue(measured["source_unchanged"])
                self.assertFalse(measured["global_coverage_complete"])

    def test_identical_production_and_original_ast_harness_sources(self):
        original_sources = self.cases[0][-1]["source_identity"]["source_sha256"]
        for row, _, _, _, measured in self.cases:
            with self.subTest(case=row["case_index"]):
                identity = measured["source_identity"]
                self.assertEqual(identity["stage"], "candidate")
                self.assertEqual(identity["production_ref"], row["production_ref"])
                self.assertEqual(identity["production_fingerprint"], FINGERPRINT)
                self.assertEqual(identity["expected_source_fingerprint"], FINGERPRINT)
                self.assertEqual(identity["source_sha256"], original_sources)
                production = {
                    name: value for name, value in identity["source_sha256"].items()
                    if any(name == prefix or name.startswith(prefix + "/")
                           for prefix in PRODUCTION)
                }
                self.assertEqual(digest(production), FINGERPRINT)
                self.assertEqual(
                    original_sources[
                        "crates/regexity/benches/alternation_candidate_attribution.rs"],
                    "49e0ba6b138cdf517397b2090a4763b5710f023fec35c41a14019d22122b0a26",
                )
                for source in ("build.rs", "src/lib.rs", "benches/official_bounded.rs"):
                    self.assertIn("tools/official-bounded/" + source, original_sources)
                recipe = measured["recipe"]
                self.assertEqual(recipe["suite"], self.summary["target"])
                self.assertEqual(recipe["case_index"], row["case_index"])
                self.assertEqual(recipe["selector"], row["selector"])
                self.assertEqual(recipe["engines"], list(ENGINES))
                self.assertEqual(recipe["operation"], "Count")
                self.assertEqual(recipe["iterations"], "Original ITERATIONS constant; no overrides")
                self.assertEqual(
                    recipe["destruction"],
                    "Owned reference moves into original reduction boundary and is destroyed inside it",
                )

    def test_original_input_reductions_and_all_three_setup_attestations(self):
        for row, _, files, directory, measured in self.cases:
            with self.subTest(case=row["case_index"]):
                parity = measured["parity"]
                self.assertEqual(parity["target"], self.summary["target"])
                self.assertEqual(parity["index"], row["case_index"])
                self.assertEqual(parity["selector"], row["selector"])
                self.assertEqual(parity["iterations"], 8)
                self.assertEqual(parity["input_bytes"], self.summary["native_input_bytes"])
                self.assertEqual(parity["input_sha256"], self.summary["native_input_sha256"])
                for key in ("regexity", "reference", "forced-cps"):
                    self.assertEqual(parity[key], 24)
                for engine in ENGINES:
                    attestations = {
                        line.split("ORIGINAL_OFFICIAL ", 1)[1]
                        for line in files[f"{directory}/{engine}.log"].decode().splitlines()
                        if "ORIGINAL_OFFICIAL " in line
                    }
                    self.assertEqual(len(attestations), 1)
                    self.assertEqual(json.loads(attestations.pop()), parity)

    def test_every_positive_native_profile_header_and_summary_counter(self):
        columns = {"ours": "regexity_Ir", "forced-cps": "forced_cps_Ir",
                   "regex": "reference_Ir"}
        for row, _, files, _, measured in self.cases:
            for engine in ENGINES:
                with self.subTest(case=row["case_index"], engine=engine):
                    profile = measured["profiles"][engine]
                    raw = files[profile["profile"]]
                    self.assertEqual(sha(raw), profile["profile_sha256"])
                    self.assertEqual(profile_header_sha256(raw), profile["header_sha256"])
                    count = instruction_count(raw, profile["profile"])
                    self.assertGreater(count, 0)
                    self.assertEqual(count, profile["Ir"])
                    self.assertEqual(count, row[columns[engine]])
                    commands = [line for line in raw.decode().splitlines()
                                if line.startswith("cmd:")]
                    self.assertEqual(commands, [profile["command"]])
                    command = shlex.split(commands[0].removeprefix("cmd:"))
                    self.assertEqual(command[1:], ["--gungraun-run", "00000", "00000", "00000"])
                    self.assertTrue(command[0].endswith("/" + profile["artifact"]["path"]))
                    self.assertEqual(measured["commands"][engine][0], command[0])

    def test_all_private_elf_certificates_environments_and_tool_identities(self):
        for row, _, files, _, measured in self.cases:
            for engine in ENGINES:
                with self.subTest(case=row["case_index"], engine=engine):
                    profile = measured["profiles"][engine]
                    artifact = profile["artifact"]
                    binary = files[artifact["path"]]
                    self.assertTrue(binary.startswith(b"\x7fELF"))
                    self.assertEqual(sha(binary), artifact["sha256"])
                    self.assertEqual(profile["executable_sha256"], artifact["sha256"])
                    self.assertEqual(profile["identity_sha256"], digest(artifact))
                    self.assertEqual(artifact["frozen"], digest(profile["source_identity"]))
                    self.assertEqual(artifact["recipe"], digest(measured["recipe"]))
                    certificate = str(PurePosixPath(artifact["path"]).parent /
                                      "official_bounded-executable.json")
                    self.assertEqual(json.loads(files[certificate]), artifact)
                    identity = profile["source_identity"]
                    self.assertEqual(identity["production_fingerprint"], FINGERPRINT)
                    self.assertEqual(identity["source_sha256"],
                                     measured["source_identity"]["source_sha256"])
                    self.assertEqual(artifact["environment"], identity["environment"])
                    env = identity["environment"]
                    self.assertEqual(env["REGEXITY_OFFICIAL_ENGINE"], engine)
                    self.assertEqual(env["REGEXITY_OFFICIAL_CASE_INDEX"], str(row["case_index"]))
                    self.assertEqual(env["CARGO_BUILD_JOBS"], "1")
                    self.assertEqual(env["REGEXITY_MUTANTS"], "1")
                    tools = identity["tools"]
                    self.assertEqual(tools["valgrind"]["version"], "valgrind-3.26.0")
                    self.assertEqual(tools["gungraun-runner"]["version"], "gungraun-runner 0.19.4")
                    tool_file = ROOT / self.summary["tool_identities"][int(row["case_index"] >= 2)]
                    retained = json.loads(tool_file.read_text())
                    for name, tool in retained.items():
                        if name == "callgrind":
                            self.assertEqual(tools[name], tool)
                        else:
                            self.assertEqual(tools[name]["sha256"], tool["sha256"])

    def test_strict_reference_and_forced_cps_wins_without_scope_inflation(self):
        expected = {"measured": 4, "win": 4, "loss": 0, "tie": 0, "failure": 0}
        self.assertEqual(self.summary["production_fingerprint"], FINGERPRINT)
        self.assertEqual(self.summary["stage"], "candidate")
        self.assertFalse(self.summary["global_coverage_complete"])
        self.assertEqual(self.summary["reference_comparison_counts"], expected)
        self.assertEqual(self.summary["forced_cps_comparison_counts"], expected)
        for row in self.summary["rows"]:
            self.assertLess(row["regexity_Ir"], row["reference_Ir"])
            self.assertLess(row["regexity_Ir"], row["forced_cps_Ir"])
            self.assertLessEqual(100 * row["regexity_Ir"], 85 * row["reference_Ir"])
            self.assertEqual(row["reference_result"], "win")
            self.assertEqual(row["forced_cps_result"], "win")
        self.assertTrue(self.summary["strict_win_all_reference_cases"])
        self.assertTrue(self.summary["at_least_15_percent_fewer_Ir_all_reference_cases"])
        self.assertEqual(set(self.summary["production_refs"]),
                         {row["production_ref"] for row in self.summary["rows"]})


if __name__ == "__main__":
    unittest.main()
