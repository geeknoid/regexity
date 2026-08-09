"""Pure-data coverage for structural quarantine and artifact binding."""

import json
import tempfile
import unittest
from pathlib import Path

import inventory
import parsed_families


def leaf(label="literal:ascii"):
    return label, ()


class ParsedFamilyTests(unittest.TestCase):
    def test_substitution_unwrapping_and_subtree_deletion_are_symmetric(self):
        cases = [
            (leaf(), leaf("literal:utf8")),
            (leaf(), ("capture", (leaf(),))),
            (leaf(), ("repeat:false:false:true", (leaf(),))),
            (leaf(), ("concat", (leaf(), ("capture", (leaf(),))))),
            (
                ("concat", (leaf(), leaf("look:1"))),
                ("concat", (("capture", (leaf(),)), leaf("look:1"))),
            ),
        ]
        for left, right in cases:
            for trees in ({0: left, 1: right}, {1: right, 0: left}):
                _, components, held = parsed_families.group(trees, {0})
                self.assertEqual(components[0], components[1])
                self.assertIn(components[1], held)

    def test_transitive_neighbors_and_distant_families(self):
        trees = {
            0: leaf(),
            1: ("capture", (leaf(),)),
            2: ("capture", (("capture", (leaf(),)),)),
            3: ("repeat:true:false:false", (("capture", (
                ("repeat:false:true:true", (leaf(),)),
            )),)),
        }
        _, components, held = parsed_families.group(trees, {0})
        self.assertEqual(components[0], components[2])
        self.assertNotIn(components[3], held)
        _, reordered, _ = parsed_families.group(dict(reversed(list(trees.items()))), {0})
        self.assertEqual(components, reordered)

    def artifact(self, directory, rows, provenance=None):
        path = Path(directory) / "families.ndjson"
        path.write_text("\n".join(
            json.dumps(row) for row in [
                parsed_families.PROVENANCE if provenance is None else provenance, *rows
            ]
        ) + "\n")
        return path

    def test_parse_failures_never_enter_training_and_source_split_is_preserved(self):
        corpus = [
            {"expression": "foo", "url": "https://github.com/train/source/a"},
            {"expression": "bar", "url": "https://github.com/held/source/a"},
            {"expression": "(", "url": "https://github.com/train/source/b"},
            {"expression": "(", "url": "https://github.com/held/source/b"},
        ]
        rows = [
            {
                "kind": "family", "index": index, "expression": row["expression"],
                **({"status": "parsed", "tree": ["literal:ascii", []]}
                   if index < 2 else {"status": "parse_failure", "error": "invalid pattern"}),
            }
            for index, row in enumerate(corpus)
        ]
        with tempfile.TemporaryDirectory() as directory:
            output, metadata = parsed_families.load(
                self.artifact(directory, rows), corpus,
                inventory.source_family, {"held/source"},
            )
        self.assertEqual(
            [output[i]["partition"] for i in range(4)],
            ["quarantine", "holdout", "parse_failure", "holdout"],
        )
        self.assertEqual(metadata["parse_statuses"], {"parsed": 2, "parse_failure": 2})
        self.assertEqual(output[2]["shape_parse_error"], "invalid pattern")
        self.assertEqual(metadata["holdout_status"], "source-selected screening split; not sealed")

    def test_wrong_corpus_incomplete_duplicate_and_wrong_parser_fail_closed(self):
        corpus = [{"expression": "foo", "url": "https://github.com/train/source/a"}]
        good = {
            "kind": "family", "index": 0, "expression": "foo",
            "status": "parsed", "tree": ["literal:ascii", []],
        }
        cases = [
            ([], None),
            ([good, good], None),
            ([{**good, "index": 1}], None),
            ([{**good, "expression": "bar"}], None),
            ([good], {**parsed_families.PROVENANCE, "parser_version": "0.0.0"}),
        ]
        with tempfile.TemporaryDirectory() as directory:
            for rows, provenance in cases:
                with self.assertRaises(ValueError):
                    parsed_families.load(
                        self.artifact(directory, rows, provenance),
                        corpus, inventory.source_family, set(),
                    )
            duplicate = [good, good]
            with self.assertRaisesRegex(ValueError, "duplicate"):
                parsed_families.load(
                    self.artifact(directory, duplicate),
                    corpus * 2, inventory.source_family, set(),
                )

    def test_unknown_labels_and_invalid_arity_are_rejected(self):
        for tree in [
            ["*", []], ["capture", []], ["literal:ascii", [["empty", []]]],
            ["concat", [["empty", []]]], ["look:3", []],
        ]:
            with self.assertRaises(ValueError):
                parsed_families.freeze(tree)


if __name__ == "__main__":
    unittest.main()
