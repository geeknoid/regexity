"""Pure-data checks for benchmark source-freeze enforcement."""

import json
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

import run


class SweepProvenanceTests(unittest.TestCase):
    def invoke(self, provenance):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            corpus = root / "corpus.json"
            corpus.write_text(json.dumps([{"expression": "foo"}]))
            args = SimpleNamespace(
                start=0, limit=1, batch_size=1, compile_timeout=180,
                case_timeout_ms=2000, results_dir=root / "results",
                rust_only=False, resume=False,
            )
            with (
                patch.object(run, "CORPUS", corpus),
                patch.object(run, "RESULTS", root / "results"),
                patch.object(run, "arguments", return_value=args),
                patch.object(run, "provenance", side_effect=provenance),
                patch.object(run, "build", return_value=(0, False)) as build,
                patch.object(run, "run_binary", return_value=(0, False)) as binary,
                patch.object(run, "summarize") as summary,
            ):
                try:
                    run.main()
                except SystemExit as error:
                    return str(error), build.call_count, binary.call_count, summary.call_count
                return None, build.call_count, binary.call_count, summary.call_count

    def test_source_changes_stop_before_build_runtime_or_summary(self):
        old, new = {"source": "old"}, {"source": "new"}
        for provenance, stage, builds, binaries in [
            ([old, new], "before build", 0, 0),
            ([old, old, new], "during build", 1, 0),
            ([old, old, old, new], "before summary", 1, 2),
        ]:
            error, actual_builds, actual_binaries, summaries = self.invoke(provenance)
            self.assertIn(stage, error)
            self.assertEqual((actual_builds, actual_binaries, summaries), (builds, binaries, 0))

    def test_unchanged_source_can_finish(self):
        self.assertEqual(
            self.invoke([{"source": "same"}] * 4), (None, 1, 2, 1)
        )


if __name__ == "__main__":
    unittest.main()
