"""Original-source admission tests; synthetic Git replies, not native execution."""

from contextlib import ExitStack
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch


PACKAGE = Path(__file__).resolve().parent
ROOT = PACKAGE.parents[1]
SPEC = importlib.util.spec_from_file_location("operation_admission_collector", PACKAGE / "run.py")
collector = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(collector)
APPROVED = "657bbb308329feb985fe7806116f47c881593a59"


class OriginalSourceAdmissionTests(unittest.TestCase):
    def setUp(self):
        (ROOT / "target").mkdir(exist_ok=True)
        temporary = tempfile.TemporaryDirectory(dir=ROOT / "target")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.original = {
            "crates/regexity/benches/performance.rs": b"original callback and warmup\n",
            "crates/regexity/benches/reverse_gungraun.rs": b"original pointer callback\n",
            "crates/regexity/benches/regime_matrix.rs": b"original cold callback\n",
            "crates/regexity/benches/customer_suite.rs": b"original selected customer input\n",
            "crates/regexity/benches/gungraun_config.rs": b"original repetitions\n",
            "crates/regexity_bench_corpus/fixtures/input.txt": b"original corpus bytes\n",
        }
        for relative, data in self.original.items():
            path = self.root / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
        declared = self.root / "benches/performance_runs/native_source_inventory.json"
        declared.parent.mkdir(parents=True)
        declared.write_text(json.dumps({"targets": []}))
        paths = [self.root / relative for relative in self.original]
        paths.append(declared)
        stack = self.enterContext(ExitStack())
        stack.enter_context(patch.object(collector, "ROOT", self.root))
        stack.enter_context(patch.object(collector, "BENCHES", self.root / "crates/regexity/benches"))
        stack.enter_context(patch.object(collector, "sources", return_value=paths))
        stack.enter_context(patch.object(collector, "selectors", return_value=["fixture"]))
        self.git = stack.enter_context(patch.object(
            collector.subprocess, "check_output", side_effect=self.original_git))

    def original_git(self, command, **kwargs):
        self.assertEqual(command[0], "git")
        if command[1] == "ls-tree":
            self.assertIn(APPROVED, command)
            return "crates/regexity_bench_corpus/fixtures/input.txt\n"
        self.assertEqual(command[1], "show")
        self.assertTrue(command[2].startswith(APPROVED + ":"), command)
        return self.original[command[2].split(":", 1)[1]]

    def test_declared_source_is_exact_approved_original_not_current_head(self):
        self.assertEqual(collector.APPROVED, APPROVED)
        collector.inventory()
        self.assertTrue(self.git.called, "inventory must actually compare original source bytes")

    def test_selected_callback_setup_and_corpus_edits_are_rejected(self):
        for relative, original in self.original.items():
            with self.subTest(path=relative):
                path = self.root / relative
                path.write_bytes(original + b"changed while preserving registry membership\n")
                with self.assertRaises(ValueError):
                    collector.inventory()
                path.write_bytes(original)

    def test_added_corpus_member_is_rejected(self):
        path = self.root / "crates/regexity_bench_corpus/fixtures/new.txt"
        path.write_bytes(b"new source not in original657 inventory")
        with self.assertRaises(ValueError):
            collector.inventory()

    def test_removed_corpus_member_is_rejected(self):
        (self.root / "crates/regexity_bench_corpus/fixtures/input.txt").unlink()
        with self.assertRaises((ValueError, FileNotFoundError)):
            collector.inventory()


if __name__ == "__main__":
    unittest.main()
