#!/usr/bin/env python3
import unittest

from refresh_timeout_cases import timeout_details


class TimeoutAttributionTests(unittest.TestCase):
    def test_attributes_the_first_unfinished_implementation(self):
        compile_rows = [
            {
                "index": index,
                "native_status": "accepted",
                "rust_regexity_status": "accepted",
                "strategy": "None",
                "count_plan": "backend: Span",
                "rust_count_plan": "backend: Dfa",
            }
            for index in range(3)
        ]
        rows = [
            {"kind": "regime_start", "index": 0, "regime": "large"},
            {"kind": "timeout", "index": 0},
            {"kind": "regime_start", "index": 1, "regime": "large"},
            {
                "kind": "runtime",
                "index": 1,
                "regime": "large",
                "implementation": "regexity-native",
            },
            {"kind": "timeout", "index": 1},
            {"kind": "regime_start", "index": 2, "regime": "large"},
            {
                "kind": "runtime",
                "index": 2,
                "regime": "large",
                "implementation": "regexity-native",
            },
            {
                "kind": "runtime",
                "index": 2,
                "regime": "large",
                "implementation": "regexity-rust",
            },
            {"kind": "timeout", "index": 2},
        ]

        details = timeout_details(rows, compile_rows, compile_rows)

        self.assertEqual(details[0]["implementation"], "regexity-native")
        self.assertEqual(details[0]["count_backend"], "Span")
        self.assertEqual(details[1]["implementation"], "regexity-rust")
        self.assertEqual(details[1]["count_backend"], "Dfa")
        self.assertEqual(details[2]["implementation"], "rust-regex")


if __name__ == "__main__":
    unittest.main()
