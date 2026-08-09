#!/usr/bin/env python3
"""Unit tests for `reduce.py`'s reduction mechanics.

These test the delta-debugging algorithm, the deficit/ratio acceptance
arithmetic, and the haystack/pattern alternation loop in isolation, by
monkeypatching the Cargo- and Gungraun-facing functions (`build_ad_hoc`,
`evaluate`). None of this touches cargo, Gungraun/Callgrind, or the
filesystem beyond what `tempfile` needs for `Path` plumbing -- deliberately,
per B5's requirement for reducer-mechanics tests that need neither mutation
testing nor Miri. End-to-end validation against a real pattern (that
`reduce.py` actually shrinks a real outlier while preserving the measured
instruction deficit) is a separate, slower, manual exercise described in
`README.md`; it is not repeated here because it would make routine test runs
depend on a release cargo build and a working Callgrind installation.

Run with:

    python3 tools/expression-bench/test_reduce.py
"""

from __future__ import annotations

import unittest
from pathlib import Path
from unittest import mock

import reduce


class DdminTests(unittest.TestCase):
    def test_removes_irrelevant_elements(self):
        # Only the byte 'X' matters; ddmin should strip every filler byte
        # around it and land on exactly "X".
        sequence = list("aaaaXbbbb")
        result = reduce.ddmin(sequence, lambda candidate: "X" in candidate)
        self.assertEqual("".join(result), "X")

    def test_keeps_every_element_the_predicate_needs(self):
        # The predicate needs both 'A' and 'B' to remain, in either order;
        # ddmin must not over-shrink past what the predicate actually needs.
        sequence = list("..A..B..")
        result = reduce.ddmin(sequence, lambda candidate: "A" in candidate and "B" in candidate)
        self.assertIn("A", result)
        self.assertIn("B", result)
        self.assertEqual(len(result), 2)

    def test_already_minimal_sequence_is_unchanged(self):
        sequence = ["X"]
        result = reduce.ddmin(sequence, lambda candidate: "X" in candidate)
        self.assertEqual(result, ["X"])

    def test_is_deterministic(self):
        sequence = list("abcXdefXghi")
        predicate = lambda candidate: candidate.count("X") == 2
        first = reduce.ddmin(sequence, predicate)
        second = reduce.ddmin(sequence, predicate)
        self.assertEqual(first, second)

    def test_never_returns_a_candidate_that_fails_the_predicate(self):
        sequence = list("needle-in-a-haystack-of-filler-bytes")
        predicate = lambda candidate: "needle" in "".join(candidate)
        result = reduce.ddmin(sequence, predicate)
        self.assertTrue(predicate(result))


class EvaluateAcceptanceTests(unittest.TestCase):
    """`evaluate`'s deficit/ratio/parity arithmetic, with the two Cargo- and
    Gungraun-facing calls it makes (`answer_parity`, `workload_instructions`)
    replaced by controllable stubs.

    `evaluate` itself still writes the candidate haystack to `scratch` (that
    part of its job is pure file I/O, not a Cargo/Gungraun call), so these
    tests point it at a real, gitignored scratch path under `results/`
    rather than mocking `Path.write_text` too.
    """

    def setUp(self):
        reduce.RESULTS.mkdir(parents=True, exist_ok=True)
        self.scratch = reduce.RESULTS / "test_reduce_scratch.txt"

    def tearDown(self):
        self.scratch.unlink(missing_ok=True)

    def _evaluate(self, *, regexity_count, regex_count, regexity_instr, regex_instr, **kwargs):
        with (
            mock.patch.object(reduce, "answer_parity", return_value=(regexity_count, regex_count)),
            mock.patch.object(
                reduce,
                "workload_instructions",
                side_effect=lambda binary, path, engine, repeats: (
                    regexity_instr if engine == "regexity" else regex_instr
                ),
            ),
        ):
            return reduce.evaluate(
                Path("/fake/binary"),
                "haystack",
                min_deficit=kwargs.get("min_deficit", 0),
                min_ratio=kwargs.get("min_ratio", 1.0),
                repeats=1,
                scratch=self.scratch,
            )

    def test_accepts_when_deficit_and_parity_hold(self):
        result = self._evaluate(
            regexity_count=5, regex_count=5, regexity_instr=500, regex_instr=100, min_deficit=100
        )
        self.assertTrue(result["ok"])
        self.assertEqual(result["deficit"], 400)

    def test_rejects_on_parity_mismatch(self):
        with self.assertRaises(reduce.Invalid):
            self._evaluate(
                regexity_count=5, regex_count=6, regexity_instr=500, regex_instr=100
            )

    def test_rejects_below_min_deficit(self):
        result = self._evaluate(
            regexity_count=1,
            regex_count=1,
            regexity_instr=150,
            regex_instr=100,
            min_deficit=100,
        )
        self.assertFalse(result["ok"])
        self.assertEqual(result["deficit"], 50)

    def test_rejects_below_min_ratio(self):
        result = self._evaluate(
            regexity_count=1,
            regex_count=1,
            regexity_instr=110,
            regex_instr=100,
            min_deficit=0,
            min_ratio=2.0,
        )
        self.assertFalse(result["ok"])

    def test_accepts_at_or_above_min_ratio(self):
        result = self._evaluate(
            regexity_count=1,
            regex_count=1,
            regexity_instr=250,
            regex_instr=100,
            min_deficit=0,
            min_ratio=2.5,
        )
        self.assertTrue(result["ok"])

    def test_infinite_ratio_when_regex_does_no_work(self):
        result = self._evaluate(
            regexity_count=1, regex_count=1, regexity_instr=10, regex_instr=0, min_deficit=0
        )
        self.assertEqual(result["ratio"], float("inf"))
        self.assertTrue(result["ok"])


class ReducePairMechanicsTests(unittest.TestCase):
    """The haystack/pattern alternation loop, with `build_ad_hoc` and
    `evaluate` replaced so the whole reduction runs in-process against a
    synthetic predicate: keep the substring "NEEDLE" in the pattern and
    "TARGET" in the haystack, discard everything else."""

    @staticmethod
    def _fake_build_ad_hoc(pattern: str) -> Path:
        return Path(f"/fake/{pattern}")

    @staticmethod
    def _fake_evaluate(binary, haystack, *, min_deficit, min_ratio, repeats, scratch):
        pattern = Path(binary).name
        ok = "NEEDLE" in pattern and "TARGET" in haystack
        return {
            "ok": ok,
            "regexity_count": 1,
            "regex_count": 1,
            "regexity_instructions": 1000,
            "regex_instructions": 1,
            "deficit": 999,
            "ratio": 1000.0,
        }

    def test_shrinks_pattern_and_haystack_to_the_minimal_pair(self):
        with (
            mock.patch.object(reduce, "build_ad_hoc", side_effect=self._fake_build_ad_hoc),
            mock.patch.object(reduce, "evaluate", side_effect=self._fake_evaluate),
        ):
            result = reduce.reduce_pair(
                "junk-NEEDLE-more-junk",
                "filler-TARGET-more-filler",
                min_deficit=0,
                min_ratio=1.0,
                search_repeats=1,
                final_repeats=1,
                max_rounds=6,
                scratch=Path("/fake/scratch.txt"),
            )
        self.assertEqual(result["pattern"], "NEEDLE")
        self.assertEqual(result["haystack"], "TARGET")
        self.assertTrue(result["ok"])

    def test_raises_when_seed_does_not_satisfy_predicate(self):
        with (
            mock.patch.object(reduce, "build_ad_hoc", side_effect=self._fake_build_ad_hoc),
            mock.patch.object(reduce, "evaluate", side_effect=self._fake_evaluate),
        ):
            with self.assertRaises(reduce.Invalid):
                reduce.reduce_pair(
                    "no needle here",
                    "no target here",
                    min_deficit=0,
                    min_ratio=1.0,
                    search_repeats=1,
                    final_repeats=1,
                    max_rounds=6,
                    scratch=Path("/fake/scratch.txt"),
                )

    def test_is_deterministic(self):
        with (
            mock.patch.object(reduce, "build_ad_hoc", side_effect=self._fake_build_ad_hoc),
            mock.patch.object(reduce, "evaluate", side_effect=self._fake_evaluate),
        ):
            first = reduce.reduce_pair(
                "junk-NEEDLE-more-junk",
                "filler-TARGET-more-filler",
                min_deficit=0,
                min_ratio=1.0,
                search_repeats=1,
                final_repeats=1,
                max_rounds=6,
                scratch=Path("/fake/scratch.txt"),
            )
            second = reduce.reduce_pair(
                "junk-NEEDLE-more-junk",
                "filler-TARGET-more-filler",
                min_deficit=0,
                min_ratio=1.0,
                search_repeats=1,
                final_repeats=1,
                max_rounds=6,
                scratch=Path("/fake/scratch.txt"),
            )
        self.assertEqual(first, second)


class ParseArgsTests(unittest.TestCase):
    def test_index_requires_regime(self):
        with self.assertRaises(SystemExit):
            reduce.parse_args(["--index", "3839"])

    def test_pattern_requires_haystack(self):
        with self.assertRaises(SystemExit):
            reduce.parse_args(["--pattern", "foo"])

    def test_index_with_regime_parses(self):
        args = reduce.parse_args(["--index", "3839", "--regime", "literal-dense"])
        self.assertEqual(args.index, 3839)
        self.assertEqual(args.regime, "literal-dense")

    def test_pattern_with_inline_haystack_parses(self):
        args = reduce.parse_args(["--pattern", "foo", "--haystack", "bar"])
        self.assertEqual(args.pattern, "foo")
        self.assertEqual(args.haystack, "bar")

    def test_pattern_with_haystack_file_parses(self):
        args = reduce.parse_args(["--pattern", "foo", "--haystack-file", "seed.txt"])
        self.assertEqual(args.haystack_file, Path("seed.txt"))

    def test_defaults_are_reproducible_and_non_random(self):
        first = reduce.parse_args(["--pattern", "foo", "--haystack", "bar"])
        second = reduce.parse_args(["--pattern", "foo", "--haystack", "bar"])
        self.assertEqual(vars(first), vars(second))


if __name__ == "__main__":
    unittest.main()
