"""Independently admit the thirteen historical fe1f568 native Count pairs."""

import gzip
import hashlib
import json
from pathlib import Path, PurePosixPath
import sys
import tarfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
RUNS = ROOT / "benches/performance_runs"
sys.path.insert(0, str(RUNS))
sys.path.insert(0, str(ROOT / "tools"))

import corpus_batch_measure as collector
import expression_comparability as comparability
from corpus_coverage_summary import verify_cell

PREFIX = "sswork_hal_fe1f_expression1"


def load(path):
    return json.loads(gzip.decompress(path.read_bytes()))


def sha(data):
    return hashlib.sha256(data).hexdigest()


def archive_files(path):
    with tarfile.open(path, "r:gz") as archive:
        members = archive.getmembers()
        names = [member.name for member in members]
        if len(names) != len(set(names)):
            raise ValueError("duplicate native archive member")
        for member in members:
            name = PurePosixPath(member.name)
            if name.is_absolute() or ".." in name.parts or member.issym() or member.islnk():
                raise ValueError("unsafe native archive member")
        return {
            member.name: (archive.extractfile(member).read(), member.mode)
            for member in members if member.isfile()
        }


class ExpressionOneEvidenceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.report = load(RUNS / f"{PREFIX}.json.gz")
        cls.historical = load(RUNS / "sswork_4ab_expression01.json.gz")
        cls.manifest = load(RUNS / "sswork_all_expression_contracts.json.gz")
        cls.artifacts = archive_files(RUNS / f"{PREFIX}_measured_artifacts.tar.gz")

    def test_exact_thirteen_original_input_contracts_and_single_repetition(self):
        cells = self.report["cells"]
        previous = [cell for cell in self.historical["cells"] if cell["expression_index"] == 1]
        self.assertEqual(len(cells), 13)
        self.assertEqual(len(previous), 13)
        self.assertEqual(self.report["manifest_sha256"], self.historical["manifest_sha256"])
        for cell, old in zip(cells, previous, strict=True):
            self.assertEqual({key: cell[key] for key in comparability.CONTRACT_KEYS},
                             {key: old[key] for key in comparability.CONTRACT_KEYS})
            self.assertEqual(cell["iterations"], 1)

    def test_all_actual_named_region_oracles_profiles_and_invocation_certificates(self):
        for cell in self.report["cells"]:
            with self.subTest(regime=cell["regime"]):
                selected, reference = verify_cell(cell, self.report, self.manifest)
                self.assertGreater(selected, 0)
                self.assertGreater(reference, 0)
                for profile in cell["family_candidate_raw_profiles"].values():
                    self.assertEqual(sha(self.artifacts[profile["profile"]][0]),
                                     profile["sha256"])
                invocation = cell["runtime_invocation"]
                self.assertEqual(sha(self.artifacts[invocation["path"]][0]),
                                 invocation["sha256"])
                self.assertEqual(cell["comparison_eligibility"], comparability.CONFIRMED)

    def test_measured_private_elf_and_generated_source_are_retained_not_just_claimed(self):
        for cell in self.report["cells"]:
            binary, mode = self.artifacts[cell["measured_executable"]]
            self.assertTrue(binary.startswith(b"\x7fELF"))
            self.assertEqual(mode, 0o555)
            self.assertEqual(sha(binary), cell["executable_sha256"])
            build = self.report["builds"][cell["build_id"]]
            self.assertEqual(sha(self.artifacts[build["generated_source"]][0]),
                             build["generated_source_sha256"])
            self.assertEqual(build["identity"]["sources"], self.report["source_sha256"])
            self.assertEqual(build["identity"]["drivers"], self.report["driver_sha256"])
            self.assertEqual(build["identity"]["tools"], self.report["tool_sha256"])

    def test_fixed_historical_candidate_source_and_untampered_retained_source_bytes(self):
        self.assertEqual(self.report["stage"], "candidate")
        self.assertEqual(self.report["production_ref"],
                         "fe1f5686240f21fbab4966cf313bd4b150c48244")
        self.assertEqual(self.report["production_fingerprint"],
                         "df379a6b41f79d3e8cc9ccbf95a0556e7fcb577741eb69b04f5ddc520cefa963")
        self.assertEqual(collector.production_fingerprint(self.report["source_sha256"]),
                         self.report["production_fingerprint"])
        self.assertTrue(self.report["source_unchanged"])
        sources = archive_files(RUNS / f"{PREFIX}_sources.tar.gz")
        sources.update(archive_files(RUNS / f"{PREFIX}_prebuild.tar.gz"))
        for path, expected in self.report["source_sha256"].items():
            with self.subTest(source=path):
                self.assertEqual(sha(sources[path][0]), expected)

    def test_truthful_twelve_wins_one_loss_without_frontend_or_global_claims(self):
        self.assertEqual(self.report["summary"], {"measured": 13})
        losses = [cell for cell in self.report["cells"]
                  if cell["family_candidate_reference_comparison"] == "loss"]
        self.assertEqual([cell["regime"] for cell in losses], ["pattern-text"])
        self.assertEqual(losses[0]["family_candidate_regexity_ir"], 29829)
        self.assertEqual(losses[0]["family_candidate_reference_ir"], 4683)
        for cell in self.report["cells"]:
            ours, reference = (cell["family_candidate_regexity_ir"],
                               cell["family_candidate_reference_ir"])
            self.assertEqual(cell["family_candidate_reference_comparison"],
                             "win" if ours < reference else "loss" if ours > reference else "tie")
            self.assertEqual(cell["census_comparison"]["status"], comparability.Status.PENDING)
            self.assertEqual(cell["census_comparison"]["census_provenance"]["scope"],
                             "source_bound_pending_inventory")
            for engine in ("reference", "regexity"):
                self.assertEqual(cell["census_comparison"][engine + "_compile"],
                                 {"status": "not_run"})
        self.assertIsNone(self.report["whole_corpus_final_candidate_ir"])

    def test_published_summary_exactly_reconciles_all_original_regimes(self):
        summary = json.loads((RUNS / f"{PREFIX}_results.json").read_bytes())
        self.assertEqual(summary["production_ref"], self.report["production_ref"])
        self.assertEqual(summary["production_fingerprint"], self.report["production_fingerprint"])
        self.assertEqual(summary["measured_cells"], 13)
        self.assertEqual(summary["strict_wins"], 12)
        self.assertEqual(summary["losses"], 1)
        self.assertEqual(summary["ties"], 0)
        self.assertFalse(summary["global_coverage_complete"])
        self.assertFalse(summary["final_integrated_source"])
        self.assertEqual(summary["goal_status"], "Strict-all-wins objective NOT MET")
        for cell, row in zip(self.report["cells"], summary["rows"], strict=True):
            self.assertEqual(row["id"], cell["id"])
            self.assertEqual(row["regexity_ir"], cell["family_candidate_regexity_ir"])
            self.assertEqual(row["reference_ir"], cell["family_candidate_reference_ir"])
            self.assertEqual(row["result"], cell["family_candidate_reference_comparison"])
        for path, expected in summary["artifact_sha256"].items():
            self.assertEqual(sha((ROOT / path).read_bytes()), expected)


if __name__ == "__main__":
    unittest.main()
