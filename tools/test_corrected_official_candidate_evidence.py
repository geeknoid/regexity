"""Reconcile retained corrected original official pairs at the approved source."""

import hashlib
import json
from pathlib import Path, PurePosixPath
import re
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

PREFIX = "sswork_hal_657bbb3"
FINGERPRINT = "9c86986cc113b89c84867f16b2bfac401cbc089e321a8ee07bbb97c3cabd3696"
REFERENCE = "657bbb308329feb985fe7806116f47c881593a59"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def payload(path):
    with tarfile.open(path, "r:gz") as archive:
        members = archive.getmembers()
        names = [member.name for member in members]
        if len(names) != len(set(names)):
            raise ValueError("duplicate retained native member")
        for member in members:
            name = PurePosixPath(member.name)
            if name.is_absolute() or ".." in name.parts or member.issym() or member.islnk():
                raise ValueError("unsafe retained native member")
        return {member.name: (archive.extractfile(member).read(), member.mode)
                for member in members if member.isfile()}


class CorrectedOfficialEvidenceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inventory = json.loads((RUNS / f"{PREFIX}_official_inventory.json").read_bytes())
        cls.sources = payload(RUNS / f"{PREFIX}_official_sources.tar.gz")
        cls.cases = []
        for path in sorted(RUNS.glob(f"{PREFIX}_*_raw.tar.gz")):
            files = payload(path)
            records = [name for name in files if name.endswith("/measurement.json")]
            if len(records) != 1 or any(name.endswith("/failure.json") for name in files):
                raise ValueError(f"archive is not one completed native case: {path}")
            name = records[0]
            cls.cases.append((path, files, str(PurePosixPath(name).parent),
                              json.loads(files[name][0])))

    def test_complete_declared_denominator_and_all_twelve_reduced_operations(self):
        targets = self.inventory["targets"]
        self.assertEqual(len(targets), 22)
        self.assertEqual(len({target["target"] for target in targets}), 22)
        self.assertTrue(all(target["declared_source_matches"] for target in targets))
        declared = {target["target"]: target for target in targets}
        self.assertEqual({name: declared[name]["collector_case_count"] for name in
                          ("reduced_regressions", "bounded_cps_attribution",
                           "backend_attribution", "alternation_candidate_attribution")},
                         {"reduced_regressions": 12, "bounded_cps_attribution": 84,
                          "backend_attribution": 7, "alternation_candidate_attribution": 4})
        completed = [(record["recipe"]["suite"], record["recipe"]["case_index"])
                     for _, _, _, record in self.cases]
        self.assertEqual(len(completed), len(set(completed)))
        self.assertEqual(sorted(index for target, index in completed
                                if target == "reduced_regressions"), list(range(12)))
        for _, _, _, record in self.cases:
            recipe = record["recipe"]
            self.assertEqual(declared[recipe["suite"]]["selectors"][recipe["case_index"]],
                             recipe["selector"])
            self.assertFalse(record["global_coverage_complete"])

    def test_exact_production_original_bodies_and_corrected_setup_source_bytes(self):
        source_hashes = {path: sha(data) for path, (data, _) in self.sources.items()}
        for _, _, _, record in self.cases:
            identity = record["source_identity"]
            self.assertEqual(identity["production_ref"], REFERENCE)
            self.assertEqual(identity["production_fingerprint"], FINGERPRINT)
            self.assertEqual(identity["expected_source_fingerprint"], FINGERPRINT)
            production = {name: value for name, value in identity["source_sha256"].items()
                          if any(name == prefix or name.startswith(prefix + "/")
                                 for prefix in PRODUCTION)}
            self.assertEqual(digest(production), FINGERPRINT)
            for path, expected in identity["source_sha256"].items():
                self.assertEqual(source_hashes[path], expected)
            self.assertTrue(record["source_unchanged"])
        setup = self.sources["tools/official-bounded/src/lib.rs"][0].decode()
        warm_body = setup.split("pub fn warm() -> Input {", 1)[1].split("}", 1)[0]
        self.assertIn("prepare_native(false)", warm_body)
        self.assertNotIn("run(", warm_body)

    def test_separate_repeated_native_parity_and_only_input_attestation_in_each_arm(self):
        for _, files, directory, record in self.cases:
            parity = record["parity"]
            attestations = [line.split("ORIGINAL_OFFICIAL ", 1)[1]
                            for line in files[directory + "/parity.log"][0].decode().splitlines()
                            if "ORIGINAL_OFFICIAL " in line]
            self.assertEqual(len(attestations), 1)
            self.assertEqual(json.loads(attestations.pop()), parity)
            self.assertEqual(parity["regexity"], parity["reference"])
            self.assertEqual(set(record["profiles"]), set(record["recipe"]["engines"]))
            if "forced-cps" in record["profiles"]:
                self.assertEqual(parity["forced-cps"], parity["reference"])
            self.assertGreater(parity["iterations"], 0)
            expected = {key: value for key, value in parity.items()
                        if key not in ("regexity", "reference", "forced-cps")}
            self.assertEqual(record["recipe"]["parity_lifecycle"],
                             "Separate native process before fresh measured processes")
            for engine in record["profiles"]:
                lines = files[f"{directory}/{engine}.log"][0].decode().splitlines()
                inputs = [line.split("ORIGINAL_OFFICIAL_INPUT ", 1)[1]
                          for line in lines if "ORIGINAL_OFFICIAL_INPUT " in line]
                self.assertEqual(len(inputs), 1)
                self.assertEqual(json.loads(inputs.pop()), expected)
                self.assertFalse(any("ORIGINAL_OFFICIAL " in line for line in lines))

    def test_actual_native_and_isolated_oracle_elf_hashes_modes_and_sidecars(self):
        for _, files, _, record in self.cases:
            artifacts = [(record["isolated_parity_artifact"], record["source_identity"])]
            artifacts += [(profile["artifact"], profile["source_identity"])
                          for profile in record["profiles"].values()]
            for artifact, identity in artifacts:
                binary, mode = files[artifact["path"]]
                self.assertTrue(binary.startswith(b"\x7fELF"))
                self.assertEqual(sha(binary), artifact["sha256"])
                self.assertEqual(mode & 0o222, 0)
                self.assertNotEqual(mode & 0o111, 0)
                self.assertEqual(artifact["frozen"], digest(identity))
                self.assertEqual(artifact["recipe"], digest(record["recipe"]))
                self.assertEqual(artifact["environment"], identity["environment"])
                sidecar = str(PurePosixPath(artifact["path"]).parent /
                              f"{artifact['name']}-executable.json")
                self.assertEqual(json.loads(files[sidecar][0]), artifact)

    def test_all_actual_positive_ir_headers_and_native_child_commands(self):
        for _, files, _, record in self.cases:
            for engine, profile in record["profiles"].items():
                with self.subTest(target=record["recipe"]["suite"],
                                  index=record["recipe"]["case_index"], engine=engine):
                    raw = files[profile["profile"]][0]
                    self.assertEqual(sha(raw), profile["profile_sha256"])
                    self.assertEqual(profile_header_sha256(raw), profile["header_sha256"])
                    count = instruction_count(raw, profile["profile"])
                    self.assertGreater(count, 0)
                    self.assertEqual(count, profile["Ir"])
                    self.assertEqual(profile["identity_sha256"], digest(profile["artifact"]))
                    self.assertEqual(profile["executable_sha256"], profile["artifact"]["sha256"])
                    commands = [line for line in raw.decode().splitlines()
                                if line.startswith("cmd:")]
                    self.assertEqual(commands, [profile["command"]])
                    command = shlex.split(commands[0].removeprefix("cmd:"))
                    self.assertEqual(command[1:], ["--gungraun-run", "00000", "00000", "00000"])
                    self.assertEqual(command[0], record["commands"][engine][0])
                    self.assertTrue(command[0].endswith("/" + profile["artifact"]["path"]))
                    self.assertEqual(profile["source_identity"]["environment"]
                                     ["REGEXITY_OFFICIAL_ENGINE"], engine)

    def test_bounded_reference_companions_never_become_original_official_arms(self):
        for _, _, _, record in self.cases:
            bounded = record["recipe"]["suite"] == "bounded_cps_attribution"
            self.assertEqual(record["recipe"]["independent_companion_arms"],
                             ["regex"] if bounded else [])
            for row in record["rows"]:
                companion = row["target"] == "bounded_cps_attribution" and row["engine"] == "regex"
                self.assertEqual(row["arm_contract"], "independent_reference_companion"
                                 if companion else "original_official_arm")

    def test_complete_bounded_matrix_reconciles_all_84_cases_without_omitting_losses(self):
        summary = json.loads((RUNS / f"{PREFIX}_bounded_results.json").read_bytes())
        self.assertEqual(summary["production_ref"], REFERENCE)
        self.assertEqual(summary["production_fingerprint"], FINGERPRINT)
        self.assertFalse(summary["global_coverage_complete"])
        self.assertFalse(summary["final_integrated_source"])
        self.assertEqual({key: summary[key] for key in
                          ("measured_cases", "measured_arms", "strict_wins", "losses", "ties")},
                         {"measured_cases": 84, "measured_arms": 168,
                          "strict_wins": 58, "losses": 26, "ties": 0})
        cases = {record["recipe"]["case_index"]: (path, record)
                 for path, _, _, record in self.cases
                 if record["recipe"]["suite"] == "bounded_cps_attribution"}
        self.assertEqual(sorted(cases), list(range(84)))
        self.assertEqual([row["case_index"] for row in summary["rows"]], list(range(84)))
        outcomes = {"strict_win": 0, "loss": 0, "tie": 0}
        for row in summary["rows"]:
            path, record = cases[row["case_index"]]
            self.assertEqual(ROOT / row["raw_archive"], path)
            self.assertEqual(row["recipe"], record["recipe"])
            self.assertEqual(row["selector"], record["recipe"]["selector"])
            self.assertEqual(row["operation"], "Count")
            self.assertEqual(row["input_parity"], record["parity"])
            ours = record["profiles"]["ours"]["Ir"]
            reference = record["profiles"]["regex"]["Ir"]
            self.assertEqual(row["ours_ir"], ours)
            self.assertEqual(row["reference_companion_ir"], reference)
            outcome = "strict_win" if ours < reference else "loss" if ours > reference else "tie"
            self.assertEqual(row["result"], outcome)
            outcomes[outcome] += 1
        self.assertEqual(outcomes, {"strict_win": summary["strict_wins"],
                                    "loss": summary["losses"], "tie": summary["ties"]})

    def test_every_bounded_loss_retains_full_actual_exclusive_native_attribution(self):
        losses = [record for _, _, _, record in self.cases
                  if record["recipe"]["suite"] == "bounded_cps_attribution"
                  and record["profiles"]["ours"]["Ir"] >= record["profiles"]["regex"]["Ir"]]
        self.assertEqual(len(losses), 26)
        for record in losses:
            index = record["recipe"]["case_index"]
            for engine, profile in record["profiles"].items():
                with self.subTest(index=index, engine=engine):
                    report = (RUNS / f"{PREFIX}_bounded_{index:02}_{engine}_attribution.txt").read_text()
                    self.assertIn(profile["profile"], report)
                    totals = re.findall(r"(?m)^([\d,]+)\s+\(100\.0%\)\s+PROGRAM TOTALS$", report)
                    self.assertEqual([int(value.replace(",", "")) for value in totals],
                                     [profile["Ir"]])
                    body = report.split("file:function\n", 1)[1]
                    costs = re.findall(r"(?m)^\s*([\d,]+)\s+\([^)]*%\)\s+", body)
                    self.assertEqual(sum(int(value.replace(",", "")) for value in costs),
                                     profile["Ir"])

    def test_complete_four_target_matrix_preserves_all_107_cases_and_218_actual_arms(self):
        summary = json.loads((RUNS / f"{PREFIX}_official_107_results.json").read_bytes())
        self.assertEqual(summary["production_ref"], REFERENCE)
        self.assertEqual(summary["production_fingerprint"], FINGERPRINT)
        self.assertFalse(summary["global_coverage_complete"])
        self.assertFalse(summary["final_integrated_source"])
        self.assertEqual(summary["original_target_denominator"], 22)
        self.assertEqual(summary["measured_collector_targets"], 4)
        self.assertEqual((summary["measured_cases"], summary["measured_arms"]), (107, 218))
        cases = {(record["recipe"]["suite"], record["recipe"]["case_index"]): (path, record)
                 for path, _, _, record in self.cases}
        self.assertEqual(len(cases), 107)
        expected_counts = {"reduced_regressions": 12, "bounded_cps_attribution": 84,
                           "backend_attribution": 7, "alternation_candidate_attribution": 4}
        targets = {target["target"]: target for target in summary["targets"]}
        self.assertEqual(set(targets), set(expected_counts))
        self.assertEqual(sum(len(record["profiles"]) for _, record in cases.values()), 218)
        for target, count in expected_counts.items():
            self.assertEqual(sorted(index for suite, index in cases if suite == target),
                             list(range(count)))
            self.assertEqual(targets[target]["measured_cases"], count)
        rows = summary["rows"]
        keys = [(row["target"], row["case_index"]) for row in rows]
        self.assertEqual(len(keys), len(set(keys)))
        self.assertEqual(set(keys), set(cases))
        counts = {"strict_win": 0, "loss": 0, "tie": 0}
        for row in rows:
            path, record = cases[(row["target"], row["case_index"])]
            self.assertEqual(ROOT / row["raw_archive"], path)
            self.assertEqual(row["recipe"], record["recipe"])
            self.assertEqual(row["input_parity"], record["parity"])
            self.assertEqual(row["selector"], record["recipe"]["selector"])
            self.assertEqual(row["operation"], record["recipe"]["operation"])
            self.assertEqual(row["arms"], {
                engine: {key: profile[key] for key in
                         ("Ir", "profile_sha256", "executable_sha256")}
                for engine, profile in record["profiles"].items()})
            ours, reference = (record["profiles"][engine]["Ir"] for engine in ("ours", "regex"))
            outcome = "strict_win" if ours < reference else "loss" if ours > reference else "tie"
            self.assertEqual(row["selected_result"], outcome)
            counts[outcome] += 1
        self.assertEqual(counts, {"strict_win": 81, "loss": 26, "tie": 0})
        self.assertEqual((summary["selected_strict_wins"], summary["selected_losses"],
                          summary["selected_ties"]), (81, 26, 0))
        for target, details in targets.items():
            selected = [row["selected_result"] for row in rows if row["target"] == target]
            self.assertEqual((details["selected_strict_wins"], details["selected_losses"],
                              details["selected_ties"]),
                             tuple(selected.count(name) for name in ("strict_win", "loss", "tie")))
            self.assertEqual(details["measured_arms"],
                             sum(len(row["arms"]) for row in rows if row["target"] == target))

    def test_full_evidence_checksum_manifest_has_no_missing_duplicate_or_changed_artifacts(self):
        manifest = RUNS / f"{PREFIX}_official_107_evidence.sha256"
        entries = [line.split("  ", 1) for line in manifest.read_text().splitlines()]
        expected = {str(path.relative_to(ROOT)) for path, _, _, _ in self.cases}
        expected.update(str((RUNS / name).relative_to(ROOT)) for name in
                        (f"{PREFIX}_official_sources.tar.gz", f"{PREFIX}_official_inventory.json",
                         f"{PREFIX}_official_107_results.json", f"{PREFIX}_bounded_results.json"))
        for _, _, _, record in self.cases:
            if (record["recipe"]["suite"] == "bounded_cps_attribution"
                    and record["profiles"]["ours"]["Ir"] >= record["profiles"]["regex"]["Ir"]):
                index = record["recipe"]["case_index"]
                expected.update(str((RUNS / f"{PREFIX}_bounded_{index:02}_{engine}_attribution.txt")
                                    .relative_to(ROOT)) for engine in record["profiles"])
        names = [name for _, name in entries]
        self.assertEqual(len(names), len(set(names)))
        self.assertEqual(set(names), expected)
        for checksum, name in entries:
            with self.subTest(artifact=name):
                self.assertRegex(checksum, r"^[0-9a-f]{64}$")
                self.assertEqual(sha((ROOT / name).read_bytes()), checksum)


if __name__ == "__main__":
    unittest.main()
