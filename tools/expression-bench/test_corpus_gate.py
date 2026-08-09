#!/usr/bin/env python3
import json
import tempfile
import unittest
from pathlib import Path

from corpus_gate import load_timeouts


class CorpusGateTimeoutTests(unittest.TestCase):
    def test_excludes_a_timeout_after_both_regexity_implementations_finish(self):
        rows = [
            {"kind": "regime_start", "index": 7, "regime": "large"},
            {
                "kind": "runtime",
                "index": 7,
                "regime": "large",
                "implementation": "regexity-native",
            },
            {
                "kind": "runtime",
                "index": 7,
                "regime": "large",
                "implementation": "regexity-rust",
            },
            {"kind": "timeout", "index": 7, "timeout_ms": 10_000},
        ]
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "runtime.ndjson"
            path.write_text("".join(json.dumps(row) + "\n" for row in rows))
            self.assertEqual(load_timeouts([path]), set())

    def test_keeps_a_timeout_before_regexity_finishes(self):
        rows = [
            {"kind": "regime_start", "index": 8, "regime": "large"},
            {
                "kind": "runtime",
                "index": 8,
                "regime": "large",
                "implementation": "regexity-native",
            },
            {"kind": "timeout", "index": 8, "timeout_ms": 10_000},
        ]
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "runtime.ndjson"
            path.write_text("".join(json.dumps(row) + "\n" for row in rows))
            self.assertEqual(load_timeouts([path]), {8})


if __name__ == "__main__":
    unittest.main()
