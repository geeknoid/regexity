"""CI coverage for coarse AST classification and conservative HIR union."""

import hashlib
import io
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

import inventory
import parsed_ast_families
import parsed_families


def leaf(label="literal:ascii"):
    return label, ()


class ParsedAstFamilyTests(unittest.TestCase):
    def artifact(self, directory, filename, rows, provenance):
        path = Path(directory) / filename
        path.write_text("\n".join(json.dumps(row) for row in [provenance, *rows]) + "\n")
        return path

    def test_cli_requires_hir_partner_before_reading_any_results(self):
        with (
            patch.object(sys, "argv", [
                "inventory.py", ".", "--ast-families", "ast.ndjson",
            ]),
            patch("sys.stderr", new_callable=io.StringIO) as stderr,
            patch.object(Path, "read_text", side_effect=AssertionError("unexpected file read")),
            self.assertRaises(SystemExit) as error,
        ):
            inventory.main()
        self.assertEqual(error.exception.code, 2)
        self.assertIn("--ast-families requires --families", stderr.getvalue())

    def test_recanonicalized_concat_alternation_flips_are_symmetric(self):
        atom = leaf()
        cases = [
            (
                ("alternation", (("concat", (atom, atom)), atom)),
                ("alternation", (atom, atom, atom)),
            ),
            (
                ("alternation", (("concat", (atom, atom)), atom)),
                ("concat", (atom, atom, atom)),
            ),
            (
                ("concat", (("capture", (("concat", (atom, atom)),)), atom)),
                ("concat", (("capture", (("alternation", (atom, atom)),)), atom)),
            ),
        ]
        for left, right in cases:
            _, components = parsed_ast_families.group({0: left, 1: right})
            _, reordered = parsed_ast_families.group({1: right, 0: left})
            self.assertEqual(components[0], components[1])
            self.assertEqual(components, reordered)

    def test_union_is_transitive_across_alternating_ast_and_hir_edges(self):
        families = {
            index: hashlib.sha256(str(index).encode()).hexdigest() for index in range(3)
        }
        ast_components = {0: "a", 1: "a", 2: "b"}
        hir = {
            index: {"shape": families[index], "shape_component": value}
            for index, value in enumerate(["c", "d", "d"])
        }
        components = parsed_ast_families.combined_components(families, ast_components, hir)
        reordered = parsed_ast_families.combined_components(
            dict(reversed(list(families.items()))), ast_components, hir,
        )
        self.assertEqual(len(set(components.values())), 1)
        self.assertEqual(components, reordered)

    def test_empty_alternative_is_not_normalized_into_a_nonnullable_literal(self):
        tree = parsed_ast_families.freeze([
            "alternation", [["empty", []], ["literal:ascii", []]],
        ])
        self.assertNotEqual(tree, leaf())
        self.assertEqual(tree[1][0], ("empty", ()))

    def test_unknown_labels_flags_and_invalid_arities_are_rejected(self):
        for tree in [
            ["*", []], ["capture", []], ["literal:ascii", [["empty", []]]],
            ["concat", [["empty", []]]], ["assertion:12", []],
            ["perl-class:3:false", []], ["flags:", []],
            ["scope:7:true", [["literal:ascii", []]]],
            ["scope:0:True", [["literal:ascii", []]]],
            ["scope:1:true,0:false", [["literal:ascii", []]]],
            ["flags:0:true,0:false", []],
        ]:
            with self.subTest(tree=tree), self.assertRaises(ValueError):
                parsed_ast_families.freeze(tree)

    def test_hir_quarantine_is_preserved_and_semantic_errors_cannot_train(self):
        corpus = [
            {"expression": "foo", "url": "https://github.com/held/source/a"},
            {"expression": "barbar", "url": "https://github.com/train/source/a"},
            {"expression": "(", "url": "https://github.com/train/source/b"},
            {"expression": r"(?-u:\xFF)", "url": "https://github.com/train/source/c"},
            {"expression": "(", "url": "https://github.com/held/source/b"},
        ]
        ast = [
            {
                "kind": "family", "index": index, "expression": corpus[index]["expression"],
                **({"status": "parsed", "tree": [
                    "concat", [["literal:ascii", []]] * (3 if index == 0 else 6),
                ]} if index < 2 else
                   {"status": "semantic_failure", "error": "invalid UTF-8", "tree": [
                       "scope:4:false", [["literal:unicode", []]],
                   ]} if index == 3 else
                   {"status": "parse_failure", "error": "invalid syntax"}),
            }
            for index in range(len(corpus))
        ]
        hir = [
            {
                "kind": "family", "index": index, "expression": corpus[index]["expression"],
                **({"status": "parsed", "tree": ["literal:ascii", []]}
                   if index < 2 else {"status": "parse_failure", "error": "invalid pattern"}),
            }
            for index in range(len(corpus))
        ]
        with tempfile.TemporaryDirectory() as directory:
            output, metadata = parsed_ast_families.load(
                self.artifact(directory, "ast.ndjson", ast, parsed_ast_families.PROVENANCE),
                self.artifact(directory, "hir.ndjson", hir, parsed_families.PROVENANCE),
                corpus, inventory.source_family, {"held/source"},
            )
        self.assertEqual(
            [output[index]["partition"] for index in range(5)],
            ["holdout", "quarantine", "parse_failure", "semantic_failure", "holdout"],
        )
        self.assertEqual(output[3]["shape_parse_error"], "invalid UTF-8")
        self.assertTrue(output[3]["shape_component"])
        self.assertEqual(metadata["parse_statuses"], {
            "parsed": 2, "parse_failure": 2, "semantic_failure": 1,
        })
        self.assertEqual(metadata["holdout_status"], "source-selected screening split; not sealed")

    def test_wrong_bindings_parser_and_acceptance_fail_closed(self):
        corpus = [{"expression": "foo", "url": "https://github.com/train/source/a"}]
        good = {
            "kind": "family", "index": 0, "expression": "foo",
            "status": "parsed", "tree": ["concat", [["literal:ascii", []]] * 3],
        }
        hir = [{**good, "tree": ["literal:ascii", []]}]
        cases = [
            ([], None), ([good, good], None), ([{**good, "index": True}], None),
            ([{**good, "expression": "bar"}], None),
            ([good], {**parsed_ast_families.PROVENANCE, "parser_version": "0.0.0"}),
            ([{**good, "status": "semantic_failure", "error": "failed"}], None),
            ([{**good, "error": "unexpected error"}], None),
        ]
        with tempfile.TemporaryDirectory() as directory:
            hir_path = self.artifact(directory, "hir.ndjson", hir, parsed_families.PROVENANCE)
            for rows, provenance in cases:
                with self.subTest(rows=rows), self.assertRaises(ValueError):
                    parsed_ast_families.load(
                        self.artifact(
                            directory, "ast.ndjson", rows,
                            parsed_ast_families.PROVENANCE if provenance is None else provenance,
                        ),
                        hir_path, corpus, inventory.source_family, set(),
                    )
            wrong_hir = [{**hir[0], "expression": "bar"}]
            with self.assertRaisesRegex(ValueError, "corpus changed"):
                parsed_ast_families.load(
                    self.artifact(directory, "ast.ndjson", [good], parsed_ast_families.PROVENANCE),
                    self.artifact(directory, "hir.ndjson", wrong_hir, parsed_families.PROVENANCE),
                    corpus, inventory.source_family, set(),
                )


if __name__ == "__main__":
    unittest.main()
