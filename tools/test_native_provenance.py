"""Independent contract tests; native execution is synthetic, never performance evidence."""

import argparse
from contextlib import ExitStack, redirect_stderr, redirect_stdout
import copy
import importlib.util
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import Mock, patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "benches/performance_runs"))

import corpus_batch_measure as corpus
import native_source as native
import pike_native
from test_corpus_summary_guards import oracle_log
from git_fixture import production_checkout

sys.path.insert(0, str(ROOT / "tools/inventory-gap"))
spec = importlib.util.spec_from_file_location(
    "inventory_gap_collector", ROOT / "tools/inventory-gap/collect.py"
)
inventory = importlib.util.module_from_spec(spec)
spec.loader.exec_module(inventory)


class CheckoutFixture(unittest.TestCase):
    def setUp(self):
        target = ROOT / "target"
        target.mkdir(exist_ok=True)
        self.temporary = tempfile.TemporaryDirectory(prefix="guard-tests-", dir=target)
        self.addCleanup(self.temporary.cleanup)
        self.directory = Path(self.temporary.name)

    def write(self, relative, data):
        path = self.directory / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data if isinstance(data, bytes) else data.encode())
        return path

    def json(self, relative, value):
        return self.write(relative, json.dumps(value))


class StageContractTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        directory, baseline, cls.reference = cls.enterClassContext(production_checkout(ROOT))
        cls.enterClassContext(patch.object(native, "ROOT", directory))
        cls.enterClassContext(patch.object(pike_native, "ROOT", directory))
        cls.enterClassContext(patch.object(native, "BASELINE", baseline))
        cls.fingerprint = native.production_fingerprint()

    def configure(self, *arguments):
        parser = argparse.ArgumentParser()
        native.add_stage_arguments(parser)
        args = parser.parse_args(arguments)
        with redirect_stderr(io.StringIO()):
            return args, native.configure_stage(parser, args)

    def test_original_baseline_requires_unchanged_production_bytes(self):
        from pike_native import PRODUCTION

        changed = subprocess.run(
            ["git", "diff", "--quiet", native.BASELINE, "--", *PRODUCTION],
            cwd=native.ROOT, check=False,
        )
        self.assertIn(changed.returncode, (0, 1))
        if changed.returncode:
            with self.assertRaisesRegex(RuntimeError, "production source differs"):
                self.configure()
        else:
            args, reference = self.configure()
            self.assertEqual(reference, native.BASELINE)
            self.assertEqual(args.stage, "baseline")

    def test_wrong_baseline_pin_is_rejected_before_build(self):
        with patch.object(native.FrozenSource, "build") as build:
            with self.assertRaises(SystemExit):
                self.configure("--production-ref", self.reference)
            build.assert_not_called()

    def test_historical_source_cannot_be_rebound_to_baseline(self):
        with self.assertRaises(RuntimeError):
            native.require_committed_source(native.BASELINE)

    def test_candidate_requires_explicit_full_reference_and_fingerprint(self):
        cases = (
            ("--stage", "candidate"),
            ("--stage", "candidate", "--production-ref", "HEAD"),
            ("--stage", "candidate", "--production-ref", self.reference),
        )
        for arguments in cases:
            with self.subTest(arguments=arguments), self.assertRaises(SystemExit):
                self.configure(*arguments)

    def test_candidate_admitted_without_becoming_final(self):
        args, reference = self.configure(
            "--stage", "candidate", "--production-ref", self.reference,
            "--expected-source-fingerprint", self.fingerprint,
        )
        self.assertEqual(reference, self.reference)
        self.assertEqual(args.stage, "candidate")
        self.assertIsNone(args.approved_combined_source_ref)

    def test_wrong_expected_fingerprint_is_rejected(self):
        with self.assertRaises(SystemExit):
            self.configure(
                "--stage", "candidate", "--production-ref", self.reference,
                "--expected-source-fingerprint", "0" * 64,
            )

    def test_final_requires_same_full_approved_combined_source(self):
        for approved in (None, native.BASELINE, "HEAD"):
            arguments = [
                "--stage", "final", "--production-ref", self.reference,
                "--expected-source-fingerprint", self.fingerprint,
            ]
            if approved:
                arguments += ["--approved-combined-source-ref", approved]
            with self.subTest(approved=approved), self.assertRaises(SystemExit):
                self.configure(*arguments)

    def test_explicit_approved_final_is_admitted(self):
        args, reference = self.configure(
            "--stage", "final", "--production-ref", self.reference,
            "--expected-source-fingerprint", self.fingerprint,
            "--approved-combined-source-ref", self.reference,
        )
        self.assertEqual((args.stage, reference), ("final", self.reference))

    def test_candidate_cannot_claim_combined_approval(self):
        with self.assertRaises(SystemExit):
            self.configure(
                "--stage", "candidate", "--production-ref", self.reference,
                "--expected-source-fingerprint", self.fingerprint,
                "--approved-combined-source-ref", self.reference,
            )

    def test_candidate_fields_preserve_baseline_and_leave_final_null(self):
        original = {"baseline_regexity_ir": 101, "final_regexity_ir": None}
        row = native.stage_fields("candidate", original, 7, 9, {}, {}, "matched")
        self.assertEqual(row["baseline_regexity_ir"], 101)
        self.assertEqual(row["family_candidate_regexity_ir"], 7)
        self.assertIsNone(row["final_regexity_ir"])
        self.assertEqual(original, {"baseline_regexity_ir": 101, "final_regexity_ir": None})

    def test_historical_tracked_output_is_immutable(self):
        with self.assertRaisesRegex(ValueError, "historical tracked"):
            native.writable_output(native.ROOT / "crates/regexity/src/lib.rs")


class FrozenExecutableTests(CheckoutFixture):
    def setUp(self):
        super().setUp()
        self.env = {"PATH": "/synthetic", "CARGO_TARGET_DIR": str(self.directory / "build")}
        self.identity = {
            "stage": "candidate", "production_ref": "a" * 40,
            "production_fingerprint": "b" * 64,
            "source_sha256": {"source.rs": "c" * 64},
            "tools": {"cargo": {"sha256": "d" * 64}},
            "environment": native.environment(self.env),
        }
        self.guard = native.FrozenSource.__new__(native.FrozenSource)
        self.guard.identity = self.identity
        self.guard.reference = "a" * 40
        self.guard.args = argparse.Namespace(expected_source_fingerprint="b" * 64)
        # Only the external source/tool identity provider is replaced; admission,
        # build locking, snapshotting, metadata, and profile checks remain real.
        self.current = patch.object(self.guard, "current", return_value=copy.deepcopy(self.identity)).start()
        self.addCleanup(patch.stopall)
        patch.object(native, "require_committed_source").start()
        self.binary = self.write("cargo/native", b"\x7fELFsynthetic-not-executable")
        self.recipe = {"pattern": "a+", "options": {"unicode": False}}

    def build(self):
        def cargo(invocation, **kwargs):
            self.assertIn("--message-format=json", invocation)
            kwargs["stdout"].write(json.dumps({
                "reason": "compiler-artifact", "target": {"name": "native"},
                "executable": str(self.binary),
            }) + "\n")
            return subprocess.CompletedProcess(invocation, 0)
        with patch.object(native.subprocess, "run", side_effect=cargo):
            return self.guard.build(
                ["cargo", "bench", "--no-run"], self.env,
                self.directory / "private", "native", self.recipe,
            )

    def test_build_snapshots_actual_artifact_under_exclusive_target_lock(self):
        with patch.object(native.fcntl, "flock", wraps=native.fcntl.flock) as lock:
            binary, record = self.build()
        lock.assert_called_once()
        self.assertEqual(lock.call_args.args[1], native.fcntl.LOCK_EX)
        self.assertNotEqual(binary, self.binary)
        self.assertEqual(binary.read_bytes(), self.binary.read_bytes())
        self.assertEqual(binary.stat().st_mode & 0o777, 0o555)
        self.assertEqual(record["sha256"], native.sha(self.binary.read_bytes()))
        self.guard.verify_binary(record, self.recipe)

    def test_changed_shared_cargo_artifact_does_not_change_private_snapshot(self):
        binary, record = self.build()
        self.binary.write_bytes(b"different shared build")
        self.guard.verify_binary(record)
        self.assertNotEqual(binary.read_bytes(), self.binary.read_bytes())

    def test_build_lock_is_held_until_private_snapshot_is_verified(self):
        lock_path = Path(self.env["CARGO_TARGET_DIR"]) / ".native-source-snapshot.lock"
        original = self.guard.verify_binary
        def verify(record):
            with lock_path.open("a") as competing:
                with self.assertRaises(BlockingIOError):
                    native.fcntl.flock(
                        competing, native.fcntl.LOCK_EX | native.fcntl.LOCK_NB
                    )
            original(record)
        with patch.object(self.guard, "verify_binary", side_effect=verify) as checked:
            self.build()
        checked.assert_called_once()
        with lock_path.open("a") as competing:
            native.fcntl.flock(competing, native.fcntl.LOCK_EX | native.fcntl.LOCK_NB)

    def test_missing_original_artifact_has_explicit_error_not_certificate(self):
        self.binary.unlink()
        with self.assertRaises(FileNotFoundError):
            self.build()
        self.assertFalse((self.directory / "private/native-executable.json").exists())

    def test_resume_accepts_only_unchanged_identity(self):
        self.guard.resume(copy.deepcopy(self.identity))
        for key in self.identity:
            previous = copy.deepcopy(self.identity)
            previous[key] = "changed"
            with self.subTest(key=key), self.assertRaisesRegex(ValueError, "resume identity"):
                self.guard.resume(previous)

    def test_source_driver_tool_environment_changes_fail_before_build(self):
        for key in ("source_sha256", "tools", "environment", "stage"):
            changed = copy.deepcopy(self.identity)
            changed[key] = "changed"
            self.current.return_value = changed
            with self.subTest(key=key), patch.object(native.subprocess, "run") as run:
                with self.assertRaisesRegex(RuntimeError, "changed during"):
                    self.build()
                run.assert_not_called()

    def test_recipe_options_and_metadata_changes_fail_resume(self):
        _, record = self.build()
        with self.assertRaisesRegex(ValueError, "recipe differs"):
            self.guard.verify_binary(record, {"pattern": "a+", "options": {"unicode": True}})
        altered = copy.deepcopy(record)
        altered["environment"]["RUSTFLAGS"] = "-C opt-level=0"
        with self.assertRaisesRegex(ValueError, "recipe/environment"):
            self.guard.verify_binary(altered)

    def test_changed_or_missing_private_elf_fails_closed(self):
        binary, record = self.build()
        binary.chmod(0o755)
        binary.write_bytes(b"tampered")
        with self.assertRaisesRegex(ValueError, "missing or changed"):
            self.guard.verify_binary(record)
        binary.unlink()
        with self.assertRaisesRegex(ValueError, "missing or changed"):
            self.guard.verify_binary(record)

    def test_writable_private_elf_is_rejected_even_with_same_sha(self):
        binary, record = self.build()
        binary.chmod(0o755)
        with self.assertRaises(ValueError):
            self.guard.verify_binary(record)

    def test_private_snapshot_directory_is_not_group_or_world_accessible(self):
        binary, _ = self.build()
        self.assertEqual(binary.parent.stat().st_mode & 0o077, 0)

    def test_profile_attests_before_and_after_each_engine(self):
        binary, record = self.build()
        with patch.object(self.guard, "verify_binary", wraps=self.guard.verify_binary) as verify:
            with patch.object(native.subprocess, "run", return_value=subprocess.CompletedProcess([], 0)) as run:
                for engine in ("regexity", "reference"):
                    self.guard.profile(
                        binary, record, self.env, self.directory / "home",
                        self.directory / f"{engine}.log", f"*::{engine}_0",
                    )
        self.assertEqual(verify.call_count, 4)
        self.assertEqual(run.call_count, 2)
        self.assertIn("*::regexity_0", run.call_args_list[0].args[0])
        self.assertIn("*::reference_0", run.call_args_list[1].args[0])

    def test_profile_rejects_post_run_elf_tampering(self):
        binary, record = self.build()
        def tamper(*args, **kwargs):
            binary.chmod(0o755)
            binary.write_bytes(b"replacement")
            return subprocess.CompletedProcess([], 0)
        with patch.object(native.subprocess, "run", side_effect=tamper):
            with self.assertRaisesRegex(ValueError, "missing or changed"):
                self.guard.profile(binary, record, self.env, self.directory / "home",
                                   self.directory / "profile.log", "*::reference_0")

    def test_profile_rejects_changed_environment_before_execution(self):
        binary, record = self.build()
        with patch.object(native.subprocess, "run") as run:
            with self.assertRaisesRegex(ValueError, "environment differs"):
                self.guard.profile(binary, record, {**self.env, "RUSTFLAGS": "-C opt-level=0"},
                                   self.directory / "home", self.directory / "profile.log", "*")
            run.assert_not_called()

    def test_profile_headers_and_bytes_must_match_private_elf(self):
        binary, record = self.build()
        profile = self.write("profile.out", f"cmd: {binary} --nocapture\nevents: Ir\nsummary: 7\n")
        raw = {"regexity": {
            "profile": str(profile.relative_to(ROOT)),
            "profile_sha256": native.sha(profile.read_bytes()),
            "command": f"cmd: {binary} --nocapture",
        }}
        self.guard.verify_profiles(raw, record)
        self.assertEqual(raw["regexity"]["executable_sha256"], record["sha256"])
        profile.write_text("cmd: /wrong/native\n")
        with self.assertRaisesRegex(ValueError, "changed native profile"):
            self.guard.verify_profiles(raw, record)


class CorpusCollectorTests(CheckoutFixture):
    def setUp(self):
        super().setUp()
        self.reference = "a" * 40
        self.production = b"synthetic production identity"
        self.source_hashes = {"crates/fixture/src/lib.rs": corpus.sha(self.production)}
        self.fingerprint = corpus.production_fingerprint(self.source_hashes)
        self.json("expressions.json", [{"expression": "a+"}])
        self.input = b"aaa"
        self.cell = {
            "id": "corpus_losses/0/tiny/count", "family": "corpus_losses",
            "expression_index": 0, "pattern": "a+", "input_recipe_ref": "tiny",
            "pattern_sha256": corpus.sha(b"a+"), "operation": "count",
            "dialect": "Rust", "regime": "tiny", "iterations": 1,
            "input_bytes": 3, "input_sha256": corpus.sha(self.input),
            "status": "measured", "parity": "matched", "baseline_regexity_ir": 101,
            "current_regex_ir": 103,
        }
        self.manifest = self.json("manifest.json", {
            "stage": "baseline", "cells": [self.cell],
            "inputs": {"tiny": {"kind": "text", "text": "aaa"}},
        })
        self.args = argparse.Namespace(
            manifest=self.manifest, output=self.directory / "report.json",
            work=self.directory / "work", target_dir=self.directory / "cargo",
            stage="candidate", production_ref=self.reference,
            expected_source_fingerprint=self.fingerprint, approved_combined_source_ref=None,
            expression_index=[], shard_count=1, shard_index=0,
            partition_count=1, partition_index=0, resume_from=None,
            batch_size=8, build_timeout_seconds=5, timeout_seconds=5,
        )
        self.original = self.write("cargo/original", b"\x7fELFsynthetic-corpus")
        self.out_dir = self.directory / "cargo/out"
        self.json("cargo/out/cases.json", [{"index": 0, "status": "compiled"}])
        self.write("cargo/out/generated.rs", b"synthetic generated corpus routing")
        self.invocations = []
        self.tamper = None
        self.stack = ExitStack()
        self.addCleanup(self.stack.close)
        for target, value in (
            ("ROOT", self.directory), ("fingerprints", lambda: copy.deepcopy(self.source_hashes)),
            ("command", self.command), ("invoke", self.invoke),
        ):
            self.stack.enter_context(patch.object(corpus, target, value))
        self.git_diff = self.stack.enter_context(patch.object(corpus.subprocess, "run"))
        self.stack.enter_context(patch.object(corpus.subprocess, "check_output", return_value=self.production))
        self.stack.enter_context(patch.object(
            corpus.focused, "tool_fingerprint",
            return_value={"synthetic-tool": {"sha256": "b" * 64}},
        ))
        self.stack.enter_context(patch.object(
            corpus.expression_comparability, "inventory", side_effect=self.comparison_inventory,
        ))

    def comparison_inventory(self):
        return [
            {
                "index": index, "pattern_sha256": corpus.sha(row["expression"].encode()),
                "status": corpus.expression_comparability.Status.PENDING,
                "reason": "synthetic compiler evidence pending",
                "regexity_correctness_status": "compile_evidence_pending",
            }
            for index, row in enumerate(corpus.load(self.directory / "expressions.json"))
        ]

    def command(self, arguments):
        if arguments[0] == "git":
            return self.reference if arguments[-1] != "HEAD" else "f" * 40
        return {
            "valgrind": "valgrind-3.26.0",
            "gungraun-runner": "gungraun-runner 0.19.4",
            "rustc": "synthetic rustc", "cargo": "synthetic cargo",
        }[arguments[0]]

    def invoke(self, invocation, directory, timeout, env):
        self.invocations.append(invocation)
        if invocation[0] == "cargo":
            records = [
                {"reason": "compiler-artifact", "target": {"name": "corpus"},
                 "executable": str(self.original)},
                {"reason": "build-script-executed",
                 "package_id": "regexity-corpus-instructions", "out_dir": str(self.out_dir)},
            ]
            (directory / "driver.log").write_text(
                "".join(json.dumps(record) + "\n" for record in records)
            )
        else:
            binary = Path(invocation[0])
            self.assertEqual(binary.stat().st_mode & 0o222, 0)
            self.assertEqual(binary.parent.stat().st_mode & 0o077, 0)
            home = Path(invocation[invocation.index("--home") + 1])
            for selector, (engine, instructions) in enumerate((("regexity", 7), ("reference", 9))):
                profile = home / engine / "callgrind.out"
                profile.parent.mkdir(parents=True)
                profile.write_text(
                    f"cmd: {binary} --gungraun-run 00000 {selector:05d} 00000\n"
                    f"events: Dr Ir\nsummary: 100 {instructions}\n"
                )
            (directory / "driver.log").write_bytes(oracle_log())
            if self.tamper:
                self.tamper(binary)
        return 0

    def collect(self):
        with redirect_stdout(io.StringIO()):
            corpus.collect(self.args)
        return json.loads(self.args.output.read_text())

    def test_candidate_positive_preserves_baseline_and_attests_both_regions(self):
        report = self.collect()
        cell = report["cells"][0]
        self.assertEqual(cell["baseline_regexity_ir"], 101)
        self.assertEqual(cell["family_candidate_regexity_ir"], 7)
        self.assertEqual(cell["family_candidate_reference_ir"], 9)
        self.assertIsNone(cell["final_regexity_ir"])
        attestation = cell["executable_attestation"]
        self.assertEqual(attestation["before"], attestation["after"])
        self.assertIn("both engine", attestation["scope"])
        for profile in cell["family_candidate_raw_profiles"].values():
            self.assertEqual(profile["executable_attestation"], attestation)

    def test_wrong_source_fingerprint_is_rejected_before_build(self):
        self.args.expected_source_fingerprint = "0" * 64
        with self.assertRaisesRegex(ValueError, "fingerprint differs before"):
            self.collect()
        self.assertEqual(self.invocations, [])
        self.assertFalse(self.args.output.exists())

    def test_wrong_baseline_reference_is_rejected_before_build(self):
        self.args.stage = "baseline"
        with self.assertRaisesRegex(ValueError, "baseline production"):
            self.collect()
        self.assertEqual(self.invocations, [])

    def test_wrong_committed_source_bytes_are_rejected_before_build(self):
        with patch.object(corpus.subprocess, "check_output", return_value=b"wrong source"):
            with self.assertRaisesRegex(ValueError, "source differs from"):
                self.collect()
        self.assertEqual(self.invocations, [])

    def test_final_rejects_different_approved_source_before_build(self):
        self.args.stage = "final"
        self.args.approved_combined_source_ref = "e" * 40
        original = self.command
        def command(arguments):
            if arguments[-1] == "e" * 40 + "^{commit}":
                return "e" * 40
            return original(arguments)
        with patch.object(corpus, "command", side_effect=command):
            with self.assertRaisesRegex(ValueError, "approved combined"):
                self.collect()
        self.assertEqual(self.invocations, [])

    def test_explicit_final_populates_only_final_counters(self):
        self.args.stage = "final"
        self.args.approved_combined_source_ref = self.reference
        cell = self.collect()["cells"][0]
        self.assertEqual(cell["final_regexity_ir"], 7)
        self.assertEqual(cell["baseline_regexity_ir"], 101)
        self.assertNotIn("family_candidate_regexity_ir", cell)

    def test_sha_and_mode_tampering_never_admit_instruction_counts(self):
        def mode(binary):
            binary.chmod(0o755)
        def contents(binary):
            binary.chmod(0o755)
            binary.write_bytes(b"tampered ELF")
            binary.chmod(0o555)
        for tamper in (mode, contents):
            with self.subTest(tamper=tamper.__name__):
                self.args.output.unlink(missing_ok=True)
                self.tamper = tamper
                cell = self.collect()["cells"][0]
                self.assertEqual(cell["status"], "collection_failure")
                self.assertNotIn("family_candidate_regexity_ir", cell)
                self.assertIsNone(cell["final_regexity_ir"])
                self.assertIsNone(cell["executable_attestation"]["after"])

    def test_source_mutation_during_profile_prevents_accepted_checkpoint(self):
        self.tamper = lambda binary: self.source_hashes.update({"driver.rs": "changed"})
        with self.assertRaisesRegex(RuntimeError, "sources changed"):
            self.collect()
        saved = json.loads(self.args.output.read_text())["cells"][0]
        self.assertNotEqual(saved["status"], "measured")
        self.assertNotIn("family_candidate_regexity_ir", saved)

    def test_resume_unchanged_does_not_rebuild(self):
        first = self.collect()
        self.invocations.clear()
        second = self.collect()
        self.assertEqual(self.invocations, [])
        for key in ("baseline_regexity_ir", "family_candidate_regexity_ir",
                    "family_candidate_raw_profiles", "final_regexity_ir"):
            self.assertEqual(first["cells"][0][key], second["cells"][0][key])

    def test_resume_rejects_identity_changes(self):
        original = self.collect()
        for key in (
            "source_sha256", "driver_sha256", "environment", "stage", "production_ref",
            "expected_source_fingerprint", "approved_combined_source_ref", "tools",
            "manifest_sha256", "partition_count", "expression_index_filter",
        ):
            previous = copy.deepcopy(original)
            previous[key] = "changed"
            self.args.output.write_text(json.dumps(previous))
            self.invocations.clear()
            with self.subTest(key=key), self.assertRaisesRegex(ValueError, "resume"):
                self.collect()
            self.assertEqual(self.invocations, [])

    def test_resume_rejects_missing_measured_original_elf(self):
        self.collect()
        binary = next(self.args.work.glob("batch-*/corpus"))
        binary.unlink()
        with self.assertRaises((ValueError, FileNotFoundError)):
            self.collect()

    def test_resume_rejects_tampered_measured_elf(self):
        self.collect()
        binary = next(self.args.work.glob("batch-*/corpus"))
        binary.chmod(0o755)
        binary.write_bytes(b"changed retained ELF")
        binary.chmod(0o555)
        with self.assertRaises(ValueError):
            self.collect()

    def test_resume_rejects_changed_recipe_options(self):
        self.collect()
        self.args.timeout_seconds += 1
        self.args.batch_size = 16
        with self.assertRaises(ValueError):
            self.collect()

    def test_resume_cannot_default_unproven_measurement_to_warmed(self):
        report = self.collect()
        cell = report["cells"][0]
        cell.pop("executable_attestation")
        cell.pop("family_candidate_raw_profiles")
        self.args.output.write_text(json.dumps(report))
        with self.assertRaises(ValueError):
            self.collect()

    def test_baseline_resume_also_rejects_driver_and_environment_changes(self):
        self.args.stage = "baseline"
        self.reference = corpus.PIN
        manifest = json.loads(self.manifest.read_text())
        manifest["cells"][0].update(status="unmeasured", parity="not_run")
        self.manifest.write_text(json.dumps(manifest))
        original = self.collect()
        for key in ("driver_sha256", "environment"):
            previous = copy.deepcopy(original)
            previous[key] = {"changed": "identity"}
            self.args.output.write_text(json.dumps(previous))
            with self.subTest(key=key), self.assertRaisesRegex(ValueError, "resume"):
                self.collect()

    def test_missing_original_build_elf_never_invents_certificate(self):
        self.original.unlink()
        with self.assertRaises(FileNotFoundError):
            self.collect()
        saved = json.loads(self.args.output.read_text())["cells"][0]
        self.assertNotIn("executable_attestation", saved)
        self.assertNotIn("family_candidate_regexity_ir", saved)

    def test_empty_or_missing_engine_profiles_cannot_be_accepted(self):
        home = self.directory / "empty"
        home.mkdir()
        with self.assertRaisesRegex(ValueError, "missing named-region"):
            corpus.profiles(home, self.original)
        self.write(
            "empty/regexity/one.out",
            f"cmd: {self.original} --gungraun-run 00000 00000 00000\nevents: Ir\nsummary: 1\n",
        )
        with self.assertRaisesRegex(ValueError, "missing named-region"):
            corpus.profiles(home, self.original)

    def test_attestation_rejects_symlink_even_with_matching_bytes(self):
        symlink = self.directory / "symlink"
        symlink.symlink_to(self.original)
        self.original.chmod(0o555)
        with self.assertRaisesRegex(ValueError, "identity changed"):
            corpus.attest_binary(symlink, corpus.sha(self.original.read_bytes()))


class InventorySourceExpectationTests(CheckoutFixture):
    def setUp(self):
        super().setUp()
        self.cells = [{
            "id": f"cmp_set/{index}", "set_index": index, "model": "matches",
            "input_recipe": 'Inline("a")', "input_bytes": 1,
            "input_sha256": native.sha(b"a"), "expected": 2,
        } for index in range(63)]
        self.json("history/manifest.json", {"cells": self.cells})
        self.json("history/00.json", {**self.cells[0], "baseline_regexity_ir": 101})
        self.observed = {
            **self.cells[0], "ours_answer": 1, "reference_answer": 1,
        }
        self.output = self.directory / "result.json"
        self.guard = Mock(spec=native.FrozenSource)
        self.guard.identity = {"production_ref": "a" * 40}
        self.guard.build.side_effect = self.build
        self.guard.profile.side_effect = self.profile
        self.stack = ExitStack()
        self.addCleanup(self.stack.close)
        for name, value in (
            ("ROOT", self.directory), ("HISTORY", self.directory / "history"),
            ("configure_stage", lambda parser, args: "a" * 40),
            ("FrozenSource", lambda *args: self.guard),
        ):
            self.stack.enter_context(patch.object(inventory, name, value))

    def build(self, invocation, env, directory, name, recipe):
        directory.mkdir(parents=True, exist_ok=True)
        binary = directory / "native"
        binary.write_bytes(b"synthetic-not-executed")
        return binary, {"sha256": native.sha(binary.read_bytes())}

    def profile(self, binary, record, env, home, log, selection):
        engine = selection.removeprefix("*::")
        path = home / engine / "callgrind.out"
        path.parent.mkdir(parents=True)
        path.write_text(f"cmd: {binary}\nevents: Ir\nsummary: 7\n")
        log.write_text("GAP_METADATA=" + json.dumps(self.observed) + "\n")
        return [str(binary), selection]

    def collect(self):
        argv = [
            "collect.py", "--stage", "candidate", "--production-ref", "a" * 40,
            "--expected-source-fingerprint", "b" * 64,
            "--start", "0", "--end", "1", "--output", str(self.output),
        ]
        with patch.object(sys, "argv", argv), redirect_stdout(io.StringIO()):
            inventory.main()
        return json.loads(self.output.read_text())

    def test_source_expected_error_is_explicit_even_when_engines_agree(self):
        report = self.collect()
        row = report["cells"]["cmp_set/0"]
        self.assertEqual(
            row["family_candidate_status"],
            "measured-engine-parity-matched-source-expected-mismatch",
        )
        self.assertTrue(row["family_candidate_engine_parity"])
        self.assertFalse(row["family_candidate_source_expected_parity"])
        self.assertEqual(row["baseline_regexity_ir"], 101)
        self.assertIsNone(row["final_regexity_ir"])
        self.assertIn("absent; never reconstructed", report["historical_baseline_provenance"])

    def test_matching_source_expected_value_is_positive_parity(self):
        self.observed.update(ours_answer=2, reference_answer=2)
        row = self.collect()["cells"]["cmp_set/0"]
        self.assertEqual(row["family_candidate_status"], "measured-parity-matched")
        self.assertTrue(row["family_candidate_source_expected_parity"])

    def test_engine_disagreement_is_not_hidden_by_source_expectation(self):
        self.observed.update(ours_answer=1, reference_answer=2)
        row = self.collect()["cells"]["cmp_set/0"]
        self.assertEqual(row["family_candidate_status"], "measured-engine-semantic-mismatch")
        self.assertFalse(row["family_candidate_engine_parity"])
        self.assertTrue(row["family_candidate_source_expected_parity"])

    def test_source_recipe_mismatch_fails_without_measured_output(self):
        self.observed["input_sha256"] = "0" * 64
        with self.assertRaisesRegex(ValueError, "native source contract differs"):
            self.collect()
        self.assertFalse(self.output.exists())

    def test_engine_setup_disagreement_fails_without_measured_output(self):
        original = self.profile
        def profile(*args):
            result = original(*args)
            self.observed["reference_answer"] += 1
            return result
        self.guard.profile.side_effect = profile
        with self.assertRaisesRegex(ValueError, "engine setup recipes disagree"):
            self.collect()
        self.assertFalse(self.output.exists())


class CorpusCliTests(CheckoutFixture):
    def cli(self, *extra):
        arguments = [
            "--manifest", str(self.directory / "missing.json"),
            "--output", str(self.directory / "output.json"),
            "--work", str(self.directory / "work"),
            "--target-dir", str(self.directory / "cargo"),
            "--shard-index", "0", *extra,
        ]
        return subprocess.run(
            [sys.executable, str(ROOT / "benches/performance_runs/corpus_batch_measure.py"),
             *arguments], cwd=ROOT, text=True, capture_output=True, check=False,
        )

    def test_cli_candidate_requires_fingerprint(self):
        result = self.cli("--stage", "candidate")
        self.assertEqual(result.returncode, 2)
        self.assertIn("require --expected-source-fingerprint", result.stderr)

    def test_cli_candidate_requires_explicit_full_source_not_default_pin(self):
        for arguments in ((), ("--production-ref", "HEAD"), ("--production-ref", "acc7ef2")):
            with self.subTest(arguments=arguments):
                result = self.cli(
                    "--stage", "candidate", "--expected-source-fingerprint", "b" * 64,
                    *arguments,
                )
                self.assertEqual(result.returncode, 2, result.stderr)
                self.assertIn("production-ref", result.stderr)

    def test_cli_final_requires_approval(self):
        result = self.cli("--stage", "final", "--expected-source-fingerprint", "b" * 64)
        self.assertEqual(result.returncode, 2)
        self.assertIn("requires --approved-combined-source-ref", result.stderr)

    def test_cli_rejects_invalid_partition_and_timeout(self):
        for arguments in (("--partition-count", "0"), ("--timeout-seconds", "0"),
                          ("--shard-index", "9")):
            with self.subTest(arguments=arguments):
                result = self.cli(*arguments)
                self.assertEqual(result.returncode, 2)
                self.assertIn("error:", result.stderr)


if __name__ == "__main__":
    unittest.main()
