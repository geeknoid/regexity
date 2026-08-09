#!/usr/bin/env python3
"""Pure-data checks for sweep classification and benchmark registration."""

import json
import tempfile
import unittest
from pathlib import Path

import inventory
import loss_cases


def compiled(index, pattern, source="owner/repo"):
    return {
        "index": index, "expression": pattern,
        "url": f"https://github.com/{source}/blob/rev/file.rs",
        "rust_regexity_status": "accepted", "reference_accepts": True,
        "rust_strategy": "Disabled",
        "rust_operation_portfolios": (
            "{Count: OperationPortfolio { plan: OperationPlan { "
            "backend: Cps }, backends: BackendPortfolio { attempts: ["
            "Some(BackendAttempt { backend: Cps, outcome: Ok(PlanScore { "
            "total: 1 }), complexity: PolynomialBytes { degree: 2 } })"
            "], count: 1 } }}"
        ),
    }


def runtime(index, count=0, ours_ns=20, reference_ns=10):
    rows = []
    for regime in inventory.REGIMES:
        for arm, ns in (("regexity-rust", ours_ns), ("rust-regex", reference_ns)):
            rows.append({
                "kind": "runtime", "index": index, "regime": regime,
                "implementation": arm, "nanoseconds_per_iteration": ns,
                "count": count,
            })
    rows.append({"kind": "case_end", "index": index})
    return rows


class InventoryTests(unittest.TestCase):
    def test_measures_public_count_and_records_complexity(self):
        rows, totals = inventory.classify(
            [compiled(0, r"(\w+)$")], runtime(0, count=1),
            [{"expression": r"(\w+)$"}],
        )
        self.assertEqual(totals["comparable_pairs"], 13)
        self.assertEqual(totals["pair_losses"], 13)
        self.assertEqual(rows[0]["count_backend"], "Cps")
        self.assertEqual(rows[0]["count_complexity"], "PolynomialBytes")
        self.assertEqual(rows[0]["count_available_backends"], "Cps")
        self.assertEqual(rows[0]["worst_ratio"], 2.0)
        self.assertEqual(rows[0]["worst_count"], 1)
        self.assertEqual(totals[f"{rows[0]['partition']}_p95_ratio"], 2.0)

    def test_timeout_is_not_a_win_and_incomplete_data_is_rejected(self):
        first = compiled(0, "foo")
        corpus = [{"expression": "foo"}]
        partial = runtime(0)[:-1]
        with self.assertRaisesRegex(ValueError, "no terminal record"):
            inventory.classify([first], partial, corpus)
        rows, totals = inventory.classify(
            [first], partial + [{"kind": "timeout", "index": 0}], corpus
        )
        self.assertEqual(rows[0]["status"], "timeout")
        self.assertEqual(totals.get("comparable_pairs", 0), 0)
        missing = runtime(0)[:-2] + [{"kind": "case_end", "index": 0}]
        with self.assertRaisesRegex(ValueError, "missing comparison"):
            inventory.classify([first], missing, corpus)

    def test_mismatch_and_duplicate_fail_closed(self):
        source = compiled(0, "foo")
        corpus = [{"expression": "foo"}]
        samples = runtime(0)
        samples[1]["count"] = 1
        rows, totals = inventory.classify([source], samples, corpus)
        self.assertEqual(rows[0]["status"], "mismatch")
        self.assertEqual(totals.get("comparable_pairs", 0), 0)
        with self.assertRaisesRegex(ValueError, "duplicate measurement"):
            inventory.classify([source], samples + [samples[0]], corpus)

    def test_holdout_quarantines_shared_shapes_across_sources(self):
        group = [compiled(i, f"foo{i}", f"owner/repo{i}") for i in range(30)]
        selected = inventory.holdout_sources(group)
        self.assertTrue(selected)
        self.assertLess(len(selected), len(group))
        train_source = next(
            row["url"] for row in group
            if inventory.source_family(row["url"]) not in selected
        )
        hold_source = next(
            row["url"] for row in group
            if inventory.source_family(row["url"]) in selected
        )
        self.assertEqual(inventory.shape_key("foo42"), inventory.shape_key("bar17"))
        self.assertNotEqual(inventory.shape_key(r"foo+"), inventory.shape_key("foo"))
        self.assertNotEqual(inventory.source_family(train_source), inventory.source_family(hold_source))
        for row in group:
            row["expression"] = "foo"
        rows, _ = inventory.classify(
            group, sum((runtime(i) for i in range(len(group))), []),
            [{"expression": "foo"} for _ in group],
        )
        self.assertEqual(
            {row["partition"] for row in rows}, {"holdout", "quarantine"}
        )

    def test_losses_exclude_partial_timeout_witnesses(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "runtime.ndjson"
            rows = runtime(0) + runtime(1)[:-1] + [
                {"kind": "timeout", "index": 1}
            ]
            path.write_text("".join(json.dumps(row) + "\n" for row in rows))
            self.assertEqual(len(loss_cases.losses(path)), 13)
            with self.assertRaisesRegex(ValueError, "incomplete case"):
                path.write_text(
                    "".join(json.dumps(row) + "\n" for row in rows[:-1])
                )
                loss_cases.losses(path)
            with self.assertRaisesRegex(ValueError, "incomplete regimes"):
                path.write_text(
                    "".join(json.dumps(row) + "\n" for row in runtime(0)[:-3] + [
                        {"kind": "case_end", "index": 0}
                    ])
                )
                loss_cases.losses(path)

    def test_parsed_families_are_used_without_lexical_repartitioning(self):
        source = compiled(0, "foo")
        corpus = [{"expression": "foo", "url": source["url"]}]
        family = {
            "shape": "parsed-digest", "shape_schema": "rust-hir-coarse-tree-v1",
            "shape_component": "component", "shape_parse_status": "parsed",
            "shape_parse_error": "", "partition": "quarantine",
        }
        rows, totals = inventory.classify(
            [source], runtime(0), corpus, {0: family}
        )
        self.assertEqual(rows[0]["shape"], "parsed-digest")
        self.assertEqual(rows[0]["shape_schema"], "rust-hir-coarse-tree-v1")
        self.assertEqual(rows[0]["partition"], "quarantine")
        self.assertEqual(totals["quarantine_pair_losses"], 13)
        with self.assertRaisesRegex(ValueError, "source changed"):
            inventory.classify(
                [source], runtime(0), [{**corpus[0], "url": "another/source"}],
                {0: family},
            )
        with self.assertRaisesRegex(ValueError, "no parsed family"):
            inventory.classify(
                [source], runtime(0), corpus,
                {0: {**family, "shape_parse_status": "parse_failure"}},
            )

    def test_build_failures_are_explicit_not_semantic_rejections(self):
        for status in ("build_timeout", "build_failed"):
            source = {
                **compiled(0, "foo"), "native_status": status,
                "rust_regexity_status": "unknown",
            }
            rows, totals = inventory.classify(
                [source], [], [{"expression": "foo"}]
            )
            self.assertEqual(rows[0]["status"], status)
            self.assertEqual(totals[f"status_{status}"], 1)
            self.assertEqual(totals.get("comparable_pairs", 0), 0)


if __name__ == "__main__":
    unittest.main()
