"""Ledger contract regressions; synthetic ELF/profiles are not performance evidence."""

import argparse
from contextlib import redirect_stdout
import copy
import fcntl
import importlib.util
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "benches/performance_runs"))
sys.path.insert(0, str(ROOT / "tools"))

import coverage_ledger as ledger

SPEC = importlib.util.spec_from_file_location(
    "focused_ledger_test_driver", ROOT / "tools/focused-instructions/run.py"
)
focused = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(focused)

FINGERPRINT = "a" * 64
SOURCE = "e1701e9d" + "0" * 32
OPTIONS = {
    "dialect": "Rust", "force_backend": None, "force_operation": None,
    "source_contract": "",
}

INVALID_FOCUSED_COLUMNS = (
    ("duplicate Ir", "Dr Ir Ir", "4 7 7"),
    ("duplicate other event", "Dr Ir Dr", "4 7 5"),
    ("negative other counter", "Dr Ir Dw", "-4 7 5"),
    ("nondecimal other counter", "Dr Ir Dw", "4 7 invalid"),
    ("floating other counter", "Dr Ir Dw", "4 7 5.0"),
    ("missing Ir", "Dr Dw", "4 5"),
    ("unprovided Ir column", "Dr Dw Ir", "4 5"),
    ("zero Ir", "Dr Ir Dw", "4 0 5"),
    ("extra counter", "Dr Ir", "4 7 5"),
    ("negative Ir", "Dr Ir Dw", "4 -7 5"),
    ("floating Ir", "Dr Ir Dw", "4 7.0 5"),
)
RAW_COLUMN_ERROR = r"(?i)(raw|profile|event|counter|summary|Ir)"


class FocusedRawColumnTests(unittest.TestCase):
    def setUp(self):
        (ROOT / "target").mkdir(exist_ok=True)
        temporary = tempfile.TemporaryDirectory(prefix="focused-columns-", dir=ROOT / "target")
        self.addCleanup(temporary.cleanup)
        self.home = Path(temporary.name)

    def profile(self, events, counters):
        path = self.home / "regexity.count" / "callgrind.out"
        path.parent.mkdir(exist_ok=True)
        header = (
            "version: 1\ncmd: /retained/focused --bench\n"
            f"events: {events}\nsummary: {counters}\n"
        ).encode()
        path.write_bytes(header + b"fn=synthetic\n1 2\n")
        return path, header

    def reject(self, index):
        _, events, counters = INVALID_FOCUSED_COLUMNS[index]
        self.profile(events, counters)
        with self.assertRaisesRegex(ValueError, RAW_COLUMN_ERROR):
            focused.raw_instructions(self.home)

    def test_unique_nine_events_with_seven_counters_preserve_physical_hashes(self):
        path, header = self.profile("Dr Dw Ir I1mr D1mr D1mw ILmr DLmr DLmw", "0 0 7 0 0 0 0")
        self.assertEqual(focused.raw_instructions(self.home), [{
            "profile": "regexity.count/callgrind.out",
            "commands": ["/retained/focused --bench"], "Ir": 7,
            "sha256": ledger.sha(path.read_bytes()), "header_sha256": ledger.sha(header),
        }])

    def test_ir_at_last_provided_column_accepts_omitted_trailing_events(self):
        self.profile("Dr Dw I1mr D1mr D1mw ILmr Ir DLmr DLmw", "0 0 0 0 0 0 7")
        self.assertEqual(focused.raw_instructions(self.home)[0]["Ir"], 7)

    def test_large_explicit_decimal_ir_is_not_truncated(self):
        count = 2 ** 128
        self.profile("Dr Ir Dw", f"0 {count} 0")
        self.assertEqual(focused.raw_instructions(self.home)[0]["Ir"], count)

    def test_duplicate_ir_is_rejected(self):
        self.reject(0)

    def test_duplicate_non_ir_event_is_rejected(self):
        self.reject(1)

    def test_negative_non_ir_counter_is_rejected(self):
        self.reject(2)

    def test_nondecimal_non_ir_counter_is_rejected(self):
        self.reject(3)

    def test_floating_non_ir_counter_is_rejected(self):
        self.reject(4)

    def test_missing_ir_event_is_rejected(self):
        self.reject(5)

    def test_ir_outside_provided_columns_is_rejected(self):
        self.reject(6)

    def test_zero_ir_is_rejected(self):
        self.reject(7)

    def test_extra_summary_counter_is_rejected(self):
        self.reject(8)

    def test_negative_ir_is_rejected(self):
        self.reject(9)

    def test_floating_ir_is_rejected(self):
        self.reject(10)


class LedgerFixture(unittest.TestCase):
    def setUp(self):
        target = ROOT / "target"
        target.mkdir(exist_ok=True)
        temporary = tempfile.TemporaryDirectory(prefix="ledger-tests-", dir=target)
        self.addCleanup(temporary.cleanup)
        self.directory = Path(temporary.name)
        self.sources = {"crates/regexity/src/lib.rs": "b" * 64}
        self.tools = {"cargo": {"sha256": "c" * 64}, "callgrind": {"engine": "d" * 64}}
        self.enterContext(patch.object(focused, "source_fingerprint", return_value=self.sources))
        self.enterContext(patch.object(focused, "tool_fingerprint", return_value=self.tools))
        self.enterContext(patch.dict(sys.modules, {"run": focused}))
        self.enterContext(redirect_stdout(io.StringIO()))
        self.rows = [self.row(index) for index in range(4)]
        self.corpus = {
            "cells": self.rows,
            "inputs": {"recipe": {"kind": "text", "text": "abc"}},
        }
        self.corpus_path = self.directory / "corpus.json"
        self.ledger_path = self.directory / "ledger.json"
        ledger.save(self.corpus_path, self.corpus)
        ledger.save(self.ledger_path, {
            "sources": [ledger.identity(self.corpus_path)],
            "summary": {"native_contract_records": 7},
            "cells": [dict(row, scope="corpus_count", status="unmeasured") for row in self.rows],
        })
        self.enterContext(patch.object(ledger, "CORPUS", self.corpus_path))
        self.enterContext(patch.object(ledger, "production_fingerprint", return_value=FINGERPRINT))
        self.enterContext(patch.object(
            ledger, "expression_inventory", side_effect=self.comparison_inventory,
        ))

    def comparison_inventory(self):
        return [
            {
                "index": row["expression_index"], "pattern_sha256": row["pattern_sha256"],
                "status": ledger.Status.PENDING, "reason": "synthetic compiler evidence pending",
                "regexity_correctness_status": "compile_evidence_pending",
            }
            for row in self.rows
        ]

    def row(self, index):
        return {
            "id": f"corpus/{index}/empty/count", "expression_index": index,
            "pattern": "a", "pattern_sha256": ledger.sha(b"a"),
            "operation": "count", "regime": "empty", "dialect": "Rust",
            "input_sha256": ledger.sha(b"abc"), "input_bytes": 3,
            "input_recipe_ref": "recipe", "iterations": 1,
        }

    def write(self, path, data):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        return path

    def evidence(self, directory, row=None, ours=7, reference=11):
        row = row or self.rows[0]
        private = directory / "private"
        executable = self.write(private / "focused", b"\x7fELF synthetic fixture")
        private.chmod(0o700)
        executable.chmod(0o555)
        artifact = {
            "path": str(executable.relative_to(ROOT)),
            "sha256": ledger.sha(executable.read_bytes()),
            "build_identity": {"tools": self.tools},
        }
        ledger.save(private / "artifact.json", artifact)
        self.write(directory / "haystack.txt", b"abc")
        logs = {
            "run.log": (
                "focused::focused::regexity count:(setup(Operation :: Count))\n"
                "FOCUSED_PARITY Count regexity=1 reference=1\n"
                "FOCUSED_SPANS regexity=[(0, 1)] reference=[(0, 1)]\n"
                "focused::focused::reference count:(setup(Operation :: Count))\n"
                "FOCUSED_PARITY Count regexity=1 reference=1\n"
                "FOCUSED_SPANS regexity=[(0, 1)] reference=[(0, 1)]\n"
                "Gungraun result: Ok.\n"
            ).encode(),
        }
        for engine, count in (("regexity", ours), ("reference", reference)):
            self.write(
                directory / "gungraun" / f"{engine}.count" / "callgrind.out",
                (f"version: 1\ncmd: {executable} --bench\n"
                 f"events: Dr Ir Dw\nsummary: 4 {count} 5\n"
                 "fn=synthetic\n1 2 3 4\n").encode(),
            )
            logs[f"gungraun/{engine}.count/callgrind.log"] = (
                f"==123== Command: {executable} --bench\n"
            ).encode()
        for path, data in logs.items():
            self.write(directory / path, data)
        provenance = {
            "artifact": artifact, "production_fingerprint": FINGERPRINT,
            "input_sha256": row["input_sha256"], "pattern": row["pattern"],
            "iterations": row["iterations"], "compile_options": dict(OPTIONS),
            "operation_exit_codes": {"count": 0},
            "source_unchanged": True, "executable_unchanged": True,
            "profile_executable_verified": True, "source_sha256": self.sources,
            "oracle_logs": {path: ledger.sha(data) for path, data in logs.items()},
        }
        ledger.save(directory / "provenance.json", provenance)
        ledger.save(directory / "instructions.json", focused.raw_instructions(directory / "gungraun"))
        return provenance, executable

    def receipt(self, shard="shard0", index=0, ours=7, reference=11, status="measured"):
        row = self.rows[index]
        directory = self.directory / "evidence" / shard / ledger.sha(row["id"].encode())
        record = {
            "contract": copy.deepcopy(row), "production_fingerprint": FINGERPRINT,
            "status": status, "parity": "matched", "scope": "warm",
            "regexity_ir": ours, "regex_ir": reference,
            "comparison": "win" if ours < reference else "loss",
        }
        if status == "measured":
            self.evidence(directory, row, ours, reference)
            record["provenance"] = ledger.identity(directory / "provenance.json")
        path = directory.with_suffix(".json")
        ledger.save(path, record)
        return path, record

    def summary(self):
        args = argparse.Namespace(
            ledger=self.ledger_path, evidence=self.directory / "evidence",
            output=self.directory / "summary.json",
        )
        ledger.summarize(args)
        return ledger.load(args.output)


class RawReceiptGuardTests(LedgerFixture):
    def setUp(self):
        super().setUp()
        self.result = self.directory / "result"
        self.provenance, self.executable = self.evidence(self.result)

    def verify(self):
        return ledger.verify_result(self.result, self.rows[0], FINGERPRINT)

    def test_positive_pair_uses_ir_event_column_and_preserves_full_denominator(self):
        pair = self.verify()
        self.assertEqual((pair["regexity"]["Ir"], pair["reference"]["Ir"]), (7, 11))
        self.assertTrue((ROOT / pair["regexity"]["profile"]).is_file())

    def rewrite_retained_profile(self, events, counters):
        relative = "regexity.count/callgrind.out"
        path = self.result / "gungraun" / relative
        header = (
            f"version: 1\ncmd: {self.executable} --bench\n"
            f"events: {events}\nsummary: {counters}\n"
        ).encode()
        path.write_bytes(header + b"fn=synthetic\n1 2 3 4\n")
        manifest = ledger.load(self.result / "instructions.json")
        for record in manifest:
            if record["profile"] == relative:
                record["sha256"] = ledger.sha(path.read_bytes())
                record["header_sha256"] = ledger.sha(header)
        ledger.save(self.result / "instructions.json", manifest)
        for record in ledger.load(self.result / "instructions.json"):
            retained = (self.result / "gungraun" / record["profile"]).read_bytes()
            self.assertEqual(record["sha256"], ledger.sha(retained))
            self.assertEqual(record["header_sha256"], ledger.sha(retained.split(b"fn=", 1)[0]))

    def test_rehashed_malformed_profiles_are_rejected_with_consistent_physical_hashes(self):
        for label, events, counters in INVALID_FOCUSED_COLUMNS:
            with self.subTest(case=label):
                self.rewrite_retained_profile(events, counters)
                with self.assertRaisesRegex(ValueError, RAW_COLUMN_ERROR):
                    self.verify()

    def test_rehashed_short_counter_tail_keeps_paired_count_and_oracle_guards(self):
        self.rewrite_retained_profile(
            "Dr Dw Ir I1mr D1mr D1mw ILmr DLmr DLmw", "0 0 7 0 0 0 0",
        )
        pair = self.verify()
        self.assertEqual((pair["regexity"]["Ir"], pair["reference"]["Ir"]), (7, 11))
        path = self.result / "run.log"
        original = path.read_bytes()
        path.write_bytes(original + b"tampered oracle\n")
        with self.assertRaisesRegex(ValueError, "oracle log"):
            self.verify()
        path.unlink()
        with self.assertRaises(OSError):
            self.verify()

    def test_missing_oracle_log_is_rejected_despite_recorded_success(self):
        (self.result / "run.log").unlink()
        with self.assertRaises((ValueError, OSError)):
            self.verify()

    def test_missing_engine_log_is_rejected_despite_positive_raw_ir(self):
        (self.result / "gungraun/reference.count/callgrind.log").unlink()
        with self.assertRaises((ValueError, OSError)):
            self.verify()

    def test_raw_oracle_log_tamper_is_rejected(self):
        path = self.result / "run.log"
        path.write_bytes(path.read_bytes() + b"unexpected append\n")
        with self.assertRaises(ValueError):
            self.verify()

    def test_old_provenance_cannot_invent_missing_original_log_hashes(self):
        self.provenance.pop("oracle_logs")
        ledger.save(self.result / "provenance.json", self.provenance)
        with self.assertRaises((ValueError, KeyError)):
            self.verify()

    def rewrite_oracle_log(self, path, data):
        self.write(self.result / path, data)
        self.provenance["oracle_logs"][path] = ledger.sha(data)
        ledger.save(self.result / "provenance.json", self.provenance)

    def test_rehashed_wrong_count_spans_or_runner_failure_are_rejected(self):
        original = (self.result / "run.log").read_bytes()
        for changed in (
            original.replace(b"regexity=1 reference=1", b"regexity=1 reference=2"),
            original.replace(b"reference=[(0, 1)]", b"reference=[(1, 2)]"),
            original.replace(b"regexity=1 reference=1", b"regexity=2 reference=2"),
            original.replace(b"Gungraun result: Ok.", b"Gungraun result: Err(1)"),
            original.replace(b"focused::focused::reference count:", b"other::reference count:"),
            original.replace(b"FOCUSED_SPANS", b"NOT_ORDERED_SPANS"),
            original.replace(b"[(0, 1)]", b"[(1, 0)]"),
        ):
            with self.subTest(changed=changed):
                self.rewrite_oracle_log("run.log", changed)
                with self.assertRaises(ValueError):
                    self.verify()

    def test_rehashed_engine_log_for_foreign_executable_is_rejected(self):
        path = "gungraun/reference.count/callgrind.log"
        self.rewrite_oracle_log(path, b"==123== Command: /foreign/executable --bench\n")
        with self.assertRaises(ValueError):
            self.verify()

    def test_conflicting_engine_oracle_sections_are_rejected(self):
        path = "run.log"
        original = (self.result / path).read_bytes()
        changed = original.replace(
            b"FOCUSED_SPANS regexity=[(0, 1)] reference=[(0, 1)]",
            b"FOCUSED_SPANS regexity=[(1, 2)] reference=[(1, 2)]",
            1,
        )
        self.rewrite_oracle_log(path, changed)
        with self.assertRaises(ValueError):
            self.verify()

    def test_zero_answers_are_valid_with_positive_paired_instructions(self):
        log = (self.result / "run.log").read_bytes()
        log = log.replace(b"regexity=1 reference=1", b"regexity=0 reference=0")
        log = log.replace(b"[(0, 1)]", b"[]")
        self.rewrite_oracle_log("run.log", log)
        paired = self.verify()
        self.assertEqual((paired["regexity"]["Ir"], paired["reference"]["Ir"]), (7, 11))

    def test_rehashed_spans_cannot_split_utf8_scalars(self):
        data = "\u00e9".encode()
        self.write(self.result / "haystack.txt", data)
        self.rows[0]["input_sha256"] = ledger.sha(data)
        self.rows[0]["input_bytes"] = len(data)
        self.provenance["input_sha256"] = ledger.sha(data)
        log = (self.result / "run.log").read_bytes().replace(b"[(0, 1)]", b"[(1, 2)]")
        self.rewrite_oracle_log("run.log", log)
        with self.assertRaises(ValueError):
            self.verify()

    def test_missing_raw_pair_is_rejected_even_with_retained_scalar_counters(self):
        (self.result / "gungraun/reference.count/callgrind.out").unlink()
        with self.assertRaisesRegex(ValueError, "raw profile"):
            self.verify()

    def test_raw_body_or_header_tamper_is_rejected(self):
        path = self.result / "gungraun/regexity.count/callgrind.out"
        original = path.read_bytes()
        for changed in (
            original + b"2 9 9 9\n",
            original.replace(b"version: 1", b"version: 2"),
            original.replace(b"summary: 4 7 5", b"summary: 4 1 5"),
        ):
            with self.subTest(changed=changed):
                path.write_bytes(changed)
                with self.assertRaisesRegex(ValueError, "raw profile"):
                    self.verify()
        path.write_bytes(original)

    def record_profile_logs(self):
        profiles = focused.raw_instructions(self.result / "gungraun")
        paths = [self.result / "run.log"]
        for profile in profiles:
            path = (self.result / "gungraun" / profile["profile"]).with_suffix(".log")
            self.write(path, f"==123== Command: {profile['commands'][0]}\n".encode())
            paths.append(path)
        self.provenance["oracle_logs"] = {
            str(path.relative_to(self.result)): ledger.sha(path.read_bytes()) for path in paths
        }
        ledger.save(self.result / "provenance.json", self.provenance)
        ledger.save(self.result / "instructions.json", profiles)

    def test_nonpositive_duplicate_wrong_operation_and_foreign_command_are_rejected(self):
        home = self.result / "gungraun"
        path = home / "regexity.count/callgrind.out"
        original = path.read_bytes()
        for changed in (
            original.replace(b"summary: 4 7 5", b"summary: 4 0 5"),
            original.replace(b"summary: 4 7 5", b"summary: 4 -1 5"),
            original.replace(str(self.executable).encode(), b"/foreign/executable"),
            original.replace(str(self.executable).encode(),
                             (str(self.executable) + "-foreign").encode()),
        ):
            with self.subTest(changed=changed):
                path.write_bytes(changed)
                with self.assertRaises(ValueError):
                    self.record_profile_logs()
                    self.verify()
        path.write_bytes(original)
        duplicate = self.write(home / "duplicate/regexity.count/callgrind.out", original)
        self.record_profile_logs()
        with self.assertRaisesRegex(ValueError, "invalid/duplicate"):
            self.verify()
        duplicate.unlink()
        (home / "regexity.find").mkdir()
        path.rename(home / "regexity.find/callgrind.out")
        self.record_profile_logs()
        with self.assertRaisesRegex(ValueError, "invalid/duplicate"):
            self.verify()

    def test_missing_pair_is_rejected_when_scalar_manifest_is_also_rewritten(self):
        home = self.result / "gungraun"
        (home / "reference.count/callgrind.out").unlink()
        self.record_profile_logs()
        with self.assertRaisesRegex(ValueError, "missing paired"):
            self.verify()

    def test_changed_source_and_tool_bytes_are_rejected(self):
        for function in ("source_fingerprint", "tool_fingerprint"):
            with self.subTest(function=function), patch.object(
                focused, function, return_value={"changed": "0" * 64}
            ), self.assertRaisesRegex(ValueError, "source/tool"):
                self.verify()

    def test_false_or_nonboolean_guards_and_oracle_failure_are_rejected(self):
        original = copy.deepcopy(self.provenance)
        changes = [
            (field, value)
            for field in ("source_unchanged", "executable_unchanged",
                          "profile_executable_verified")
            for value in (False, 1, None)
        ] + [
            ("operation_exit_codes", {"count": 1}),
            ("operation_exit_codes", {"find": 0}),
            ("production_fingerprint", "0" * 64),
            ("input_sha256", "0" * 64), ("pattern", "b"), ("iterations", 2),
            ("compile_options", dict(OPTIONS, force_operation="Nfa")),
        ]
        for field, value in changes:
            with self.subTest(field=field, value=value):
                ledger.save(self.result / "provenance.json", dict(original, **{field: value}))
                with self.assertRaisesRegex(ValueError, "provenance differs"):
                    self.verify()

    def test_input_tamper_is_rejected(self):
        (self.result / "haystack.txt").write_bytes(b"abd")
        with self.assertRaisesRegex(ValueError, "retained input"):
            self.verify()

    def test_executable_bytes_permissions_and_private_directory_are_guarded(self):
        for mode in (0o755, 0o444):
            with self.subTest(mode=mode):
                self.executable.chmod(mode)
                with self.assertRaisesRegex(ValueError, "immutable ELF"):
                    self.verify()
        self.executable.chmod(0o555)
        self.executable.parent.chmod(0o755)
        with self.assertRaisesRegex(ValueError, "immutable ELF"):
            self.verify()
        self.executable.parent.chmod(0o700)
        self.executable.chmod(0o755)
        self.executable.write_bytes(b"\x7fELF modified")
        self.executable.chmod(0o555)
        with self.assertRaisesRegex(ValueError, "immutable ELF"):
            self.verify()

    def test_symlink_elf_and_tampered_snapshot_metadata_are_rejected(self):
        original = self.executable.read_bytes()
        self.executable.unlink()
        destination = self.write(self.result / "other", original)
        destination.chmod(0o555)
        self.executable.symlink_to(destination)
        with self.assertRaisesRegex(ValueError, "immutable ELF"):
            self.verify()
        self.executable.unlink()
        self.write(self.executable, original).chmod(0o555)
        ledger.save(self.executable.parent / "artifact.json", {"tampered": True})
        with self.assertRaisesRegex(ValueError, "immutable ELF"):
            self.verify()


class SummaryContractTests(LedgerFixture):
    def test_empty_evidence_keeps_every_contract_unresolved(self):
        report = self.summary()
        self.assertEqual(report["corpus_count"]["declared"], 4)
        self.assertEqual(report["corpus_count"]["without_pairs"], 4)
        self.assertEqual(report["corpus_count"]["applicability"],
                         {"confirmed_by_operation_oracle": 0, "unresolved": 4, "excluded": 0,
                          "unsupported_syntax_comparisons": 0, "regexity_correctness_required": 4})
        self.assertEqual((report["warm_measured"], report["cold_measured"]), (0, 0))

    def test_duplicate_alias_attempts_count_once_and_native_records_never_become_pairs(self):
        self.receipt("shard0")
        self.receipt("shard1")
        report = self.summary()
        counts = report["corpus_count"]
        self.assertEqual(len(report["attempts"]), 2)
        self.assertEqual((counts["unique_attempted"], counts["paired_measured"],
                          counts["strict_wins"], counts["without_pairs"]), (1, 1, 1, 3))
        self.assertEqual(report["native"]["declared_contract_records"], 7)
        self.assertEqual(report["native"]["fresh_pairs_in_this_collector"], 0)

    def test_ties_losses_failures_and_unattempted_cells_keep_the_denominator(self):
        self.receipt(index=0, ours=7, reference=11)
        self.receipt(index=1, ours=11, reference=11)
        self.receipt(index=2, ours=12, reference=11)
        self.receipt(index=3, status="correctness_failure")
        report = self.summary()
        counts = report["corpus_count"]
        self.assertEqual((counts["declared"], counts["paired_measured"], counts["strict_wins"],
                          counts["losses_including_ties"], counts["ties"]), (4, 3, 1, 2, 1))
        self.assertEqual(counts["applicability"],
                         {"confirmed_by_operation_oracle": 3, "unresolved": 1, "excluded": 0,
                          "unsupported_syntax_comparisons": 0, "regexity_correctness_required": 4})
        self.assertEqual({row["id"] for row in report["residuals"]},
                         {self.rows[1]["id"], self.rows[2]["id"]})

    def test_forged_receipt_verdict_scope_parity_and_counters_are_rejected(self):
        path, record = self.receipt()
        for key, value in (
            ("comparison", "loss"), ("scope", "cold"), ("parity", "mismatched"),
            ("regexity_ir", 1), ("regex_ir", 100),
        ):
            with self.subTest(key=key):
                ledger.save(path, dict(record, **{key: value}))
                with self.assertRaisesRegex(ValueError, "receipt counters/verdict/scope"):
                    self.summary()

    def test_foreign_contract_and_mixed_source_receipts_are_rejected(self):
        path, record = self.receipt()
        changed = copy.deepcopy(record)
        changed["contract"]["iterations"] = 2
        ledger.save(path, changed)
        with self.assertRaisesRegex(ValueError, "exact declared contract"):
            self.summary()
        ledger.save(path, dict(record, production_fingerprint="0" * 64))
        with self.assertRaisesRegex(ValueError, "mixed production"):
            self.summary()

    def test_conflicting_duplicate_measurements_are_rejected(self):
        self.receipt("shard0", ours=7)
        self.receipt("shard1", ours=8)
        with self.assertRaisesRegex(ValueError, "conflicting duplicate"):
            self.summary()

    def test_conflicting_failure_and_measured_duplicate_are_rejected(self):
        self.receipt("shard0")
        self.receipt("shard1", status="correctness_failure")
        with self.assertRaisesRegex(ValueError, "conflicting duplicate"):
            self.summary()

    def test_summary_rechecks_raw_files_instead_of_trusting_prior_receipt(self):
        path, unused = self.receipt()
        (path.with_suffix("") / "gungraun/reference.count/callgrind.out").unlink()
        with self.assertRaisesRegex(ValueError, "raw profile"):
            self.summary()

    def test_summary_rejects_rewritten_provenance_even_when_logs_are_rehashed(self):
        path, unused = self.receipt()
        directory = path.with_suffix("")
        provenance_path = directory / "provenance.json"
        provenance = ledger.load(provenance_path)
        log = directory / "run.log"
        log.write_bytes(log.read_bytes() + b"rewritten receipt\n")
        provenance["oracle_logs"]["run.log"] = ledger.sha(log.read_bytes())
        ledger.save(provenance_path, provenance)
        with self.assertRaises(ValueError):
            self.summary()


class InventoryContractTests(LedgerFixture):
    def inventory(self, native_rows, corpus=None, expressions=None, retained_sources=None):
        expression_path = ROOT / "expressions.json"
        corpus = corpus or {
            "corpus": ledger.identity(expression_path), "regimes": list(ledger.REGIMES),
            "cells": [dict(self.rows[0], id=f"corpus/0/{regime}/count", regime=regime)
                      for regime in ledger.REGIMES],
        }
        native = {"cells": native_rows, "sources": retained_sources or {}}
        documents = {self.corpus_path: corpus, ledger.NATIVE: native,
                     expression_path: expressions if expressions is not None else [{}]}
        output = self.directory / "inventory.json"
        with patch.object(ledger, "load", side_effect=lambda path: documents[path]), patch.object(
            ledger, "command", return_value="evidence-head"
        ):
            ledger.inventory(output)
        return ledger.load(output)

    def test_native_aliases_and_non_ir_axes_are_inventory_only_not_measured_cells(self):
        native_rows = [
            {"id": "cps_bound_geometric/regexity/count", "family": "cps_bound_geometric",
             "operation": "count", "regime": None},
            {"id": "cps_bound_geometric/reference/count", "family": "cps_bound_geometric",
             "operation": "count", "regime": None},
            {"id": "compile/size", "family": "compile", "operation": "code_size"},
        ]
        report = self.inventory(native_rows)
        self.assertEqual(report["summary"]["corpus_count_declared"], len(ledger.REGIMES))
        self.assertEqual(report["summary"]["native_contract_records"], 3 + 1344)
        self.assertEqual(report["summary"]["unmeasured_records"], len(ledger.REGIMES) + 3 + 1344)
        self.assertEqual(
            sum(row["id"].startswith("p12-current/") for row in report["cells"]), 1344
        )
        self.assertEqual((report["summary"]["measured"], report["summary"]["cold_measured"]), (0, 0))
        self.assertTrue(all(row["status"] == "unmeasured" for row in report["cells"]))
        target = next(row for row in report["native_targets"]
                      if row["name"] == "cps_bound_attribution")
        self.assertEqual(set(target["member_ids"]), {row["id"] for row in native_rows[:2]})
        self.assertEqual(set(target["historical_member_ids"]), {row["id"] for row in native_rows[:2]})
        self.assertEqual(target["current_source_member_ids"], [])
        p12 = next(row for row in report["native_targets"] if row["name"] == "p12_family_attribution")
        self.assertEqual(len(p12["current_source_member_ids"]), 1344)
        self.assertEqual(set(p12["member_ids"]), set(p12["current_source_member_ids"]))
        self.assertEqual(p12["historical_member_ids"], [])
        self.assertEqual(target["source_audit"], "no_retained_source_hash")

    def test_native_target_membership_uses_exact_components_not_prefix_substrings(self):
        report = self.inventory([
            {"id": "cps_bound_attribution_extra/count", "family": "other",
             "native_key": "not_cps_bound_geometric/count", "operation": "count"},
        ])
        target = next(row for row in report["native_targets"]
                      if row["name"] == "cps_bound_attribution")
        self.assertEqual(target["member_ids"], [])
        self.assertEqual(target["status"], "unresolved_native_enumeration")
        adapter = next(row for row in report["native_targets"]
                       if row["name"] == "command_gungraun")
        self.assertEqual(adapter["status"], "adapter_only")

    def test_duplicate_contract_ids_are_rejected(self):
        duplicate = dict(self.rows[0], id=f"corpus/0/{ledger.REGIMES[0]}/count",
                         family="native")
        with self.assertRaisesRegex(ValueError, "duplicate ledger cell"):
            self.inventory([duplicate])

    def test_incomplete_corpus_or_changed_regime_contract_is_rejected(self):
        for changes in ({"cells": []}, {"regimes": []}, {"corpus": {"sha256": "0" * 64}}):
            corpus = {
                "corpus": ledger.identity(ROOT / "expressions.json"),
                "regimes": list(ledger.REGIMES), "cells": self.rows,
            }
            corpus.update(changes)
            with self.subTest(changes=changes), self.assertRaisesRegex(
                ValueError, "complete Count contract"
            ):
                self.inventory([], corpus=corpus)

    def test_changed_native_source_stays_an_explicit_reenumeration_gap(self):
        path = "crates/regexity/benches/cps_bound_attribution.rs"
        report = self.inventory([], retained_sources={path: {"sha256": "0" * 64}})
        target = next(row for row in report["native_targets"]
                      if row["name"] == "cps_bound_attribution")
        self.assertEqual(target["source_audit"], "changed_reenumeration_required")
        self.assertEqual(report["summary"]["measured"], 0)


class CollectContractTests(LedgerFixture):
    def setUp(self):
        super().setUp()
        self.args = argparse.Namespace(
            ledger=self.ledger_path, output=self.directory / "collection",
            target_dir=self.directory / "build", production_ref=SOURCE,
            expression_index=[0], regime=["empty"],
        )
        self.committed = self.enterContext(patch.object(ledger, "require_committed_source"))
        self.commit = self.enterContext(patch.object(ledger, "commit"))
        self.enterContext(patch.object(ledger, "command", return_value="evidence-head"))
        self.run = self.enterContext(patch.object(ledger.subprocess, "run", side_effect=self.invoke))

    def invoke(self, invocation, **kwargs):
        directory = Path(invocation[invocation.index("--output") + 1])
        self.evidence(directory)
        return subprocess.CompletedProcess(invocation, 0)

    def collect(self):
        ledger.collect(self.args)
        return ledger.load(self.args.output / "summary.json")

    def receipt_path(self):
        return self.args.output / (ledger.sha(self.rows[0]["id"].encode()) + ".json")

    def test_receipt_is_durable_before_checkpoint_and_resume_does_not_recollect(self):
        def checkpoint(message):
            if "paired" in message:
                record = ledger.load(self.receipt_path())
                self.assertEqual((record["status"], record["parity"], record["scope"]),
                                 ("measured", "matched", "warm"))
                self.assertEqual(record["production_ref"], SOURCE)
                self.assertEqual(record["controller_head"], "evidence-head")
                self.assertTrue((self.receipt_path().with_suffix("") / "instructions.json").is_file())

        self.commit.side_effect = checkpoint
        first = self.collect()
        second = self.collect()
        self.assertEqual(first, second)
        self.assertEqual((second["measured"], second["unmeasured_corpus_count"]), (1, 3))
        self.assertEqual(self.run.call_count, 1)
        self.committed.assert_called_with(SOURCE)
        invocation = self.run.call_args.args[0]
        self.assertEqual(invocation[invocation.index("--production-ref") + 1], SOURCE)
        self.assertEqual(invocation[invocation.index("--expected-source-fingerprint") + 1],
                         FINGERPRINT)

    def test_resume_rechecks_raw_profiles(self):
        self.collect()
        (self.receipt_path().with_suffix("") / "gungraun/regexity.count/callgrind.out").unlink()
        with self.assertRaisesRegex(ValueError, "raw profile"):
            self.collect()
        self.assertEqual(self.run.call_count, 1)

    def test_resume_contract_source_and_controller_changes_are_rejected(self):
        self.collect()
        path = self.receipt_path()
        record = ledger.load(path)
        changes = [
            dict(record, production_fingerprint="0" * 64),
            dict(record, contract=dict(record["contract"], iterations=2)),
        ]
        for key in ("ledger", "driver", "inventory"):
            controller = copy.deepcopy(record["controller"])
            controller[key]["sha256"] = "0" * 64
            changes.append(dict(record, controller=controller))
        for changed in changes:
            with self.subTest(changed=changed):
                ledger.save(path, changed)
                with self.assertRaisesRegex(ValueError, "resume contract/source"):
                    self.collect()
        self.assertEqual(self.run.call_count, 1)

    def test_changed_inventory_contract_source_fails_before_execution(self):
        ledger.save(self.corpus_path, dict(self.corpus, changed=True))
        with self.assertRaisesRegex(ValueError, "ledger contract source"):
            self.collect()
        self.run.assert_not_called()

    def test_empty_and_oversized_shards_fail_before_execution(self):
        self.args.expression_index = [99]
        with self.assertRaisesRegex(ValueError, "1..32"):
            self.collect()
        self.rows[:] = [self.row(index) for index in range(33)]
        ledger.save(self.corpus_path, self.corpus)
        ledger.save(self.ledger_path, {"sources": [ledger.identity(self.corpus_path)]})
        self.args.expression_index = list(range(33))
        with self.assertRaisesRegex(ValueError, "1..32"):
            self.collect()
        self.run.assert_not_called()

    def test_maximum_32_cell_shard_is_accepted_without_denominator_extrapolation(self):
        self.rows[:] = [self.row(index) for index in range(32)]
        ledger.save(self.corpus_path, self.corpus)
        ledger.save(self.ledger_path, {"sources": [ledger.identity(self.corpus_path)]})
        self.args.expression_index = list(range(32))
        summary = self.collect()
        self.assertEqual((summary["selected"], summary["declared_corpus_count"],
                          summary["measured"], summary["unmeasured_corpus_count"]), (32, 32, 32, 0))
        self.assertEqual(self.run.call_count, 32)

    def test_duplicate_selection_arguments_do_not_duplicate_receipts_or_measurements(self):
        self.args.expression_index = [0, 0]
        self.args.regime = ["empty", "empty"]
        summary = self.collect()
        self.assertEqual((summary["selected"], summary["measured"]), (1, 1))
        self.assertEqual(self.run.call_count, 1)

    def test_shard_collection_holds_exclusive_lock_during_external_invocation(self):
        def invoke(invocation, **kwargs):
            with (self.args.output / "collection.lock").open("a") as lock:
                with self.assertRaises(BlockingIOError):
                    fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            return self.invoke(invocation, **kwargs)

        self.run.side_effect = invoke
        self.collect()
        with (self.args.output / "collection.lock").open("a") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)

    def test_declared_recipe_hash_mismatch_fails_before_execution(self):
        with patch.object(ledger, "materialize", return_value=b"changed"):
            with self.assertRaisesRegex(ValueError, "declared recipe"):
                self.collect()
        self.run.assert_not_called()

    def test_invalid_generated_code_and_oracle_disagreement_never_become_wins_or_exclusions(self):
        for diagnostic in ("error[E0308]: invalid generated code",
                           "assertion failed: oracle answers differ", "panicked at parity"):
            with self.subTest(diagnostic=diagnostic):
                self.args.output = self.directory / ledger.sha(diagnostic.encode())

                def failure(invocation, **kwargs):
                    kwargs["stdout"].write(diagnostic)
                    return subprocess.CompletedProcess(invocation, 1)

                self.run.side_effect = failure
                summary = self.collect()
                record = ledger.load(self.receipt_path())
                self.assertEqual(record["status"], "correctness_failure")
                self.assertNotIn("profiles", record)
                self.assertEqual((summary["failed"], summary["measured"], summary["wins"],
                                  summary["unmeasured_corpus_count"]), (1, 0, 0, 4))
                calls = self.run.call_count
                self.assertEqual(self.collect(), summary)
                self.assertEqual(self.run.call_count, calls)

    def test_timeout_and_infrastructure_failure_remain_unmeasured(self):
        for returncode, expected in ((None, "resource_timeout"), (2, "collection_failure")):
            with self.subTest(returncode=returncode):
                self.args.output = self.directory / expected
                if returncode is None:
                    self.run.side_effect = subprocess.TimeoutExpired("synthetic", 900)
                else:
                    self.run.side_effect = lambda *args, **kwargs: subprocess.CompletedProcess([], 2)
                summary = self.collect()
                self.assertEqual(ledger.load(self.receipt_path())["status"], expected)
                self.assertEqual((summary["failed"], summary["measured"],
                                  summary["unmeasured_corpus_count"]), (1, 0, 4))


class FocusedArtifactTests(LedgerFixture):
    def setUp(self):
        super().setUp()
        self.target = self.directory / "focused-target"
        self.output = self.directory / "focused-output"
        self.output.mkdir()
        self.args = argparse.Namespace(pattern="a", compiled_artifact=None)
        self.metadata = {
            "production_ref": SOURCE, "controller_commit": "first-evidence-head",
            "production_fingerprint": FINGERPRINT, "source_sha256": self.sources,
            "compile_options": dict(OPTIONS), "environment": {
                "RUSTFLAGS": "-C opt-level=3", "FOCUSED_HAYSTACK": "input-one",
                "FOCUSED_ITERATIONS": "1", "GUNGRAUN_HOME": "profiles-one",
            },
            "cargo": "cargo fixture", "rustc": "rustc fixture",
            "valgrind": "valgrind-3.26.0", "gungraun_runner": "gungraun-runner 0.19.4",
        }
        self.build = self.enterContext(patch.object(
            focused.subprocess, "run", side_effect=self.compile
        ))

    def compile(self, invocation, **kwargs):
        original = self.write(self.target / "release/focused", b"\x7fELF compiled fixture")
        generated = self.write(self.target / "generated/pattern.rs", b"synthetic generated route")
        messages = [
            {"reason": "compiler-artifact", "target": {"name": "focused"},
             "executable": str(original)},
            {"reason": "build-script-executed", "package_id": "regexity-focused-instructions",
             "out_dir": str(generated.parent)},
        ]
        return subprocess.CompletedProcess(invocation, 0,
                                           stdout="\n".join(json.dumps(row) for row in messages))

    def prepare(self):
        return focused.prepare_artifact(self.args, self.metadata, {}, self.target, self.output)

    def test_evidence_only_head_and_ref_changes_reuse_identical_generated_source_and_elf(self):
        executable, artifact = self.prepare()
        self.metadata["production_ref"] = "f" * 40
        self.metadata["controller_commit"] = "second-evidence-head"
        self.metadata["environment"].update(
            FOCUSED_HAYSTACK="input-two", FOCUSED_ITERATIONS="2", GUNGRAUN_HOME="profiles-two"
        )
        reused, retained = self.prepare()
        self.assertEqual((reused, retained), (executable, artifact))
        self.assertEqual(artifact["generated_source_sha256"],
                         ledger.sha(b"synthetic generated route"))
        self.assertNotIn("production_ref", artifact["build_identity"])
        self.assertEqual(self.build.call_count, 1)
        self.assertEqual(ledger.load(self.output / "provenance.json")["controller_commit"],
                         "second-evidence-head")

    def test_explicit_cached_artifact_rejects_actual_source_tool_environment_or_recipe_change(self):
        executable, unused = self.prepare()
        self.args.compiled_artifact = executable.parent / "artifact.json"
        original = copy.deepcopy(self.metadata)
        for field, value in (
            ("production_fingerprint", "0" * 64),
            ("source_sha256", {"crates/regexity/src/lib.rs": "0" * 64}),
            ("compile_options", dict(OPTIONS, force_backend="Nfa")),
            ("environment", {"RUSTFLAGS": "-C opt-level=0"}),
            ("rustc", "changed compiler version"),
        ):
            with self.subTest(field=field):
                self.metadata = dict(copy.deepcopy(original), **{field: value})
                source = self.metadata["source_sha256"]
                with patch.object(focused, "source_fingerprint", return_value=source):
                    with self.assertRaisesRegex(RuntimeError, "identity differs"):
                        self.prepare()
        self.metadata = original
        with patch.object(focused, "tool_fingerprint", return_value={"changed": "tool"}):
            with self.assertRaisesRegex(RuntimeError, "identity differs"):
                self.prepare()
        self.args.pattern = "b"
        with self.assertRaisesRegex(RuntimeError, "identity differs"):
            self.prepare()
        self.assertEqual(self.build.call_count, 1)

    def test_source_mutation_before_build_or_after_snapshot_is_rejected(self):
        with patch.object(focused, "source_fingerprint", return_value={}):
            with self.assertRaisesRegex(RuntimeError, "source changed before build"):
                self.prepare()
        self.build.assert_not_called()
        with patch.object(focused, "source_fingerprint", side_effect=[self.sources, {}]):
            with self.assertRaisesRegex(RuntimeError, "source or tools changed"):
                self.prepare()
        self.assertFalse((self.output / "provenance.json").exists())

    def test_cached_elf_hash_permissions_and_metadata_tamper_fail_without_rebuilding(self):
        executable, artifact = self.prepare()
        self.args.compiled_artifact = executable.parent / "artifact.json"
        executable.chmod(0o755)
        with self.assertRaisesRegex(ValueError, "0555 ELF"):
            self.prepare()
        executable.chmod(0o755)
        executable.write_bytes(b"\x7fELF changed")
        executable.chmod(0o555)
        with self.assertRaisesRegex(RuntimeError, "executable hash"):
            self.prepare()
        ledger.save(self.args.compiled_artifact, dict(artifact, build_identity_sha256="0" * 64))
        with self.assertRaisesRegex(RuntimeError, "identity differs"):
            self.prepare()
        self.assertEqual(self.build.call_count, 1)

    def test_tool_change_during_snapshot_fails_without_publishing_provenance(self):
        with patch.object(focused, "tool_fingerprint", side_effect=[self.tools, {}]):
            with self.assertRaisesRegex(RuntimeError, "source or tools changed"):
                self.prepare()
        self.assertFalse((self.output / "provenance.json").exists())

    def test_compile_and_snapshot_are_serialized_by_the_same_exclusive_lock(self):
        def compile(invocation, **kwargs):
            with (self.target / ".focused-build.lock").open("a") as lock:
                with self.assertRaises(BlockingIOError):
                    fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            return self.compile(invocation, **kwargs)

        self.build.side_effect = compile
        self.prepare()
        with (self.target / ".focused-build.lock").open("a") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)

    def test_failed_build_is_not_promoted_to_a_cached_artifact(self):
        self.build.side_effect = None
        self.build.return_value = subprocess.CompletedProcess([], 1, stdout="")
        with self.assertRaises(subprocess.CalledProcessError):
            self.prepare()
        self.assertFalse((self.output / "artifact.json").exists())
        self.assertFalse((self.output / "provenance.json").exists())


class FocusedProductionPinTests(LedgerFixture):
    def main(self, *extra):
        arguments = [
            "run.py", "--pattern", "a", "--haystack", str(self.directory / "input"),
            "--regime", "empty", "--output", str(self.directory / "cli-output"),
            *extra,
        ]
        with patch.object(sys, "argv", arguments):
            return focused.main()

    def test_explicit_production_pin_requires_full_commit_and_expected_fingerprint(self):
        for reference in ("HEAD", "e1701e9", "--help"):
            with self.subTest(reference=reference), patch.object(
                focused, "prepare_artifact"
            ) as build, patch("sys.stderr", new_callable=io.StringIO):
                with self.assertRaises(SystemExit):
                    self.main("--production-ref=" + reference)
                build.assert_not_called()
        with patch.object(focused, "command", return_value=SOURCE), patch.object(
            focused, "require_committed_source"
        ) as source_guard, patch.object(
            focused, "production_fingerprint", return_value=FINGERPRINT
        ), patch("sys.stderr", new_callable=io.StringIO):
            with self.assertRaises(SystemExit):
                self.main("--production-ref", SOURCE)
            source_guard.assert_called_once_with(SOURCE)

    def test_expected_source_mismatch_fails_before_build(self):
        with patch.object(focused, "command", return_value=SOURCE), patch.object(
            focused, "require_committed_source"
        ), patch.object(focused, "production_fingerprint", return_value=FINGERPRINT), patch.object(
            focused, "prepare_artifact"
        ) as build, patch("sys.stderr", new_callable=io.StringIO):
            with self.assertRaises(SystemExit):
                self.main("--production-ref", SOURCE, "--expected-source-fingerprint", "0" * 64)
            build.assert_not_called()

    def test_actual_production_source_change_propagates_frozen_pin_failure(self):
        with patch.object(focused, "command", return_value=SOURCE), patch.object(
            focused, "require_committed_source",
            side_effect=RuntimeError("production source differs from frozen pin")
        ), patch.object(focused, "prepare_artifact") as build:
            with self.assertRaisesRegex(RuntimeError, "production source differs"):
                self.main("--production-ref", SOURCE,
                          "--expected-source-fingerprint", FINGERPRINT)
            build.assert_not_called()


if __name__ == "__main__":
    unittest.main()
