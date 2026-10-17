"""Source-bound dispatch accounting with six expressions, not a corpus rebuild."""

import copy
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import expression_comparability as comparability
import expression_dispatch as dispatch
from test_expression_comparability import bound_identity


class DispatchTests(unittest.TestCase):
    def setUp(self):
        self.expressions = [{"expression": pattern} for pattern in ("(?=a)", "", "a", "b", "c", "d")]
        self.comparisons = [
            {
                "index": index,
                "pattern_sha256": comparability.sha(expression["expression"].encode()),
                "status": status,
                "reference_compile": {"status": reference},
                "regexity_compile": {"status": native},
            }
            for index, (expression, status, reference, native) in enumerate(zip(
                self.expressions, comparability.Status,
                ("syntax_rejected", "accepted", "resource_failure", "accepted", "accepted", "accepted"),
                ("not_run", "not_run", "accepted", "source_generation_rejected", "timeout", "accepted"),
            ))
        ]
        self.report = {
            "corpus": bound_identity(comparability.ROOT / "expressions.json"),
            "expressions": 6, "declared_count_cells": 6 * 13,
            "shard_count": 3, "partition_count": 64,
            "partitions": [
                {"shard_index": shard, "partition_index": partition, "declared_cells": 0}
                for shard in range(3) for partition in range(64)
            ],
        }
        for comparison in self.comparisons:
            digest = int(comparison["pattern_sha256"], 16)
            owner = digest % 3, (digest // 3) % 64
            row = self.partition(owner)
            row["declared_cells"] += 13

    def partition(self, owner):
        return next(row for row in self.report["partitions"]
                    if (row["shard_index"], row["partition_index"]) == owner)

    def update(self):
        with (
            patch.object(dispatch, "load", return_value=self.report),
            patch.object(dispatch, "syntax_inventory", return_value=(self.expressions, {})),
            patch.object(dispatch, "inventory", return_value=self.comparisons),
            patch.object(dispatch, "identity", side_effect=bound_identity),
            patch.object(dispatch, "save") as save,
        ):
            result = dispatch.update(HERE / "unused-test-dispatch.json")
        self.assertEqual(save.call_count, 1)
        return result, save.call_args.args[1]

    def test_192_partitions_preserve_every_correctness_obligation_and_explicit_gap(self):
        counts, report = self.update()
        self.assertEqual(len(report["partitions"]), 192)
        self.assertEqual(counts, {status: 13 for status in comparability.Status})
        self.assertEqual(report["expression_comparison_statuses"],
                         {status: 1 for status in comparability.Status})
        self.assertEqual(report["regexity_correctness_required_cells"], 78)
        self.assertEqual(report["confirmed_comparable_by_operation_oracle"], 0)
        self.assertEqual(report["actual_compiler_statuses"], {
            "reference": {"syntax_rejected": 1, "accepted": 4, "resource_failure": 1},
            "regexity": {"not_run": 2, "accepted": 2,
                         "source_generation_rejected": 1, "timeout": 1},
        })
        self.assertEqual(sum(row["declared_cells"] for row in report["partitions"]), 78)
        self.assertEqual(sum(row["unsupported_comparison_cells"]
                             for row in report["partitions"]), 13)
        self.assertEqual(sum(row["jobs_requiring_compile_or_measurement"]
                             for row in report["partitions"]), 65)
        for row in report["partitions"]:
            self.assertEqual(row["regexity_correctness_required_cells"], row["declared_cells"])
            self.assertEqual(sum(row["comparison_statuses"].values()), row["declared_cells"])
            self.assertEqual(row["confirmed_comparable_by_operation_oracle"], 0)
            self.assertEqual(row["measured_pairs"], 0)

    def test_hashed_source_ownership_drives_partition_counts_not_row_order(self):
        first = copy.deepcopy(self.report)
        self.update()
        expected = copy.deepcopy(self.report)
        self.report = first
        self.report["partitions"].reverse()
        self.comparisons.reverse()
        self.update()
        by_owner = lambda rows: {
            (row["shard_index"], row["partition_index"]): row for row in rows
        }
        self.assertEqual(by_owner(self.report["partitions"]), by_owner(expected["partitions"]))

    def test_empty_partitions_are_retained_and_require_no_measurement_jobs(self):
        _, report = self.update()
        empty = [row for row in report["partitions"] if row["declared_cells"] == 0]
        self.assertTrue(empty)
        for row in empty:
            self.assertEqual(row["comparison_statuses"], {})
            self.assertEqual(row["jobs_requiring_compile_or_measurement"], 0)
            self.assertEqual(row["regexity_correctness_required_cells"], 0)

    def test_changed_source_expression_count_cell_count_or_partition_count_fails_closed(self):
        original = copy.deepcopy(self.report)
        for field in ("corpus", "expressions", "declared_count_cells", "partitions"):
            with self.subTest(field=field):
                self.report = copy.deepcopy(original)
                if field == "corpus":
                    self.report[field]["sha256"] = "0" * 64
                elif field == "partitions":
                    self.report[field].pop()
                else:
                    self.report[field] += 1
                with self.assertRaisesRegex(ValueError, "source/counts differ"):
                    self.update()

    def test_duplicate_partition_owner_fails_closed(self):
        self.report["partitions"][-1] = copy.deepcopy(self.report["partitions"][0])
        with self.assertRaisesRegex(ValueError, "duplicate bounded partition"):
            self.update()

    def test_wrong_per_partition_cell_count_fails_closed(self):
        self.report["partitions"][0]["declared_cells"] += 13
        with self.assertRaisesRegex(ValueError, "ownership/count differs"):
            self.update()

    def test_empty_owner_cannot_be_replaced_with_invalid_coordinates(self):
        original = copy.deepcopy(self.report)
        for field, invalid_values in (
            ("shard_index", (-1, 3, True, False, "0", 0.0, None)),
            ("partition_index", (-1, 64, True, False, "0", 0.0, None)),
        ):
            for value in invalid_values:
                with self.subTest(field=field, value=value):
                    self.report = copy.deepcopy(original)
                    empty = next(row for row in self.report["partitions"]
                                 if row["declared_cells"] == 0)
                    empty[field] = value
                    with self.assertRaises(ValueError):
                        self.update()

    def test_partition_dimensions_must_be_positive_integers_not_booleans(self):
        original = copy.deepcopy(self.report)
        for field in ("shard_count", "partition_count"):
            for value in (0, -1, True, False, "3", 3.0, None):
                with self.subTest(field=field, value=value):
                    self.report = copy.deepcopy(original)
                    self.report[field] = value
                    with self.assertRaises(ValueError):
                        self.update()

    def test_summary_retains_source_bindings_and_human_authorization(self):
        _, report = self.update()
        self.assertEqual(report["comparison_census_sources"], [
            bound_identity(comparability.SYNTAX), bound_identity(comparability.ACTUAL),
        ])
        self.assertEqual(report["comparison_authorization"], comparability.AUTHORIZATION)
        self.assertEqual(report["comparison_generator"],
                         bound_identity(HERE / "expression_dispatch.py"))


if __name__ == "__main__":
    unittest.main()
