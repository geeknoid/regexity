"""Tiny native collector fixtures; no compiler, profiler, or performance claims."""

import copy
import unittest
from unittest.mock import patch

import test_corpus_batch_cache as batch
import corpus_batch_measure as corpus


class ComparisonCollectorTests(batch.BatchFixture):
    def setUp(self):
        super().setUp()
        self.write_contracts(6)
        self.comparisons = [
            {
                "index": index,
                "pattern_sha256": corpus.sha(f"{chr(97 + index)}+".encode()),
                "status": status, "reason": f"fixture {status}",
                "regexity_correctness_status": "generated_rust_and_oracle_pending"
                if status == corpus.expression_comparability.Status.SOURCE_ACCEPTED
                else "compile_evidence_pending",
            }
            for index, status in enumerate(corpus.expression_comparability.Status)
        ]
        self.enterContext(patch.object(
            corpus.expression_comparability, "inventory", return_value=self.comparisons,
        ))

    def all_statuses(self, status):
        for comparison in self.comparisons:
            comparison["status"] = status

    def assert_no_claims(self, cells):
        for cell in cells:
            self.assertTrue(cell["regexity_correctness_required"])
            self.assertEqual(cell["parity"], "not_run")
            self.assertFalse(cell.get("measured", False))
            self.assertFalse(cell.get("win", False))
            self.assertIsNone(cell.get("family_candidate_regexity_ir"))

    def test_all_statuses_stay_in_report_but_only_unsupported_leaves_build_queue(self):
        queued = []

        def fail_build(build, directory, timeout, env, target):
            queued.append([int(index) for index in env["CORPUS_INDEXES"].split(",")])
            return 1, "compiler failed", None, None

        with patch.object(corpus, "compile_batch", side_effect=fail_build):
            report = self.collect()
        self.assertEqual(len(report["cells"]), 6)
        self.assertEqual(report["regexity_correctness_required_cells"], 6)
        self.assertEqual(report["comparison_eligibility_counts"],
                         {status: 1 for status in corpus.expression_comparability.Status})
        self.assertEqual(queued[0], [1, 2, 3, 4, 5])
        self.assertEqual({index for indexes in queued for index in indexes}, {1, 2, 3, 4, 5})
        self.assertEqual([indexes[0] for indexes in queued if len(indexes) == 1],
                         [1, 2, 3, 4, 5])
        self.assertEqual(report["cells"][0]["status"],
                         corpus.expression_comparability.Status.UNSUPPORTED)
        self.assertEqual([cell["status"] for cell in report["cells"][1:]],
                         ["compile_failure"] * 5)
        self.assertEqual(report["summary"], {
            corpus.expression_comparability.Status.UNSUPPORTED: 1, "compile_failure": 5,
        })
        self.assert_no_claims(report["cells"])

    def test_unsupported_only_report_retains_all_cells_without_build_or_profiles(self):
        self.all_statuses(corpus.expression_comparability.Status.UNSUPPORTED)
        report = self.collect()
        self.assertEqual(len(report["cells"]), 6)
        self.assertEqual(report["summary"],
                         {corpus.expression_comparability.Status.UNSUPPORTED: 6})
        self.assertEqual(self.fixture.invocations, [])
        self.assertEqual(report["builds"], {})
        self.assert_no_claims(report["cells"])

    def test_syntax_accepted_pending_cells_are_actually_queued(self):
        self.all_statuses(corpus.expression_comparability.Status.PENDING)
        report = self.collect()
        self.assertEqual(len(self.builds()), 1)
        self.assertEqual(report["summary"], {"measured": 6})
        for cell in report["cells"]:
            self.assertEqual(cell["comparison_eligibility"],
                             corpus.expression_comparability.Status.PENDING)
            self.assertEqual(cell["compile_outcome"]["status"], "compiled")
            self.assertEqual(cell["parity"], "matched")

    def test_source_accepted_still_requires_native_build_and_timeout_is_not_unsupported(self):
        self.all_statuses(corpus.expression_comparability.Status.SOURCE_ACCEPTED)
        with patch.object(corpus, "compile_batch",
                          return_value=(None, "build watchdog", None, None)):
            report = self.collect()
        self.assertEqual(report["summary"], {"resource_timeout": 6})
        self.assertEqual(len(report["cells"]), 6)
        self.assert_no_claims(report["cells"])
        for cell in report["cells"]:
            self.assertEqual(cell["watchdog"]["phase"], "isolated_native_build")
            self.assertEqual(cell["comparison_eligibility"],
                             corpus.expression_comparability.Status.SOURCE_ACCEPTED)

    def test_reference_resource_failure_remains_visible_without_syntax_exclusion(self):
        self.all_statuses(corpus.expression_comparability.Status.RESOURCE)
        with patch.object(corpus, "compile_batch",
                          return_value=(None, "resource limit", None, None)):
            report = self.collect()
        self.assertEqual(report["comparison_eligibility_counts"],
                         {corpus.expression_comparability.Status.RESOURCE: 6})
        self.assertEqual(report["summary"], {"resource_timeout": 6})
        self.assert_no_claims(report["cells"])

    def test_resume_annotations_override_stale_unmeasured_comparison_metadata(self):
        self.all_statuses(corpus.expression_comparability.Status.UNSUPPORTED)
        first = self.collect()
        previous = copy.deepcopy(first)
        for cell in previous["cells"]:
            cell.update(status="unmeasured", comparison_eligibility="stale",
                        regexity_correctness_required=False)
        corpus.save(self.args.output, previous)
        second = self.collect()
        self.assertEqual(second["cells"], first["cells"])
        self.assertEqual(self.fixture.invocations, [])

    def test_resume_cannot_turn_measured_pairs_into_unsupported_syntax(self):
        self.all_statuses(corpus.expression_comparability.Status.PENDING)
        self.collect()
        self.fixture.invocations.clear()
        self.all_statuses(corpus.expression_comparability.Status.UNSUPPORTED)
        with self.assertRaisesRegex(ValueError, "unsupported syntax.*measured"):
            self.collect()
        self.assertEqual(self.fixture.invocations, [])

    def test_repeated_unsupported_resume_is_idempotent_without_builds(self):
        self.all_statuses(corpus.expression_comparability.Status.UNSUPPORTED)
        first = self.collect()
        second = self.collect()
        self.assertEqual(first["cells"], second["cells"])
        self.assertEqual(first["summary"], second["summary"])
        self.assertEqual(self.fixture.invocations, [])


if __name__ == "__main__":
    unittest.main()
