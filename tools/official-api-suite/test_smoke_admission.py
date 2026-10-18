"""Smoke admission contracts; synthetic compiler bytes are not native regex proof."""

from concurrent.futures import ThreadPoolExecutor
from contextlib import ExitStack, contextmanager, redirect_stdout
import fcntl
import importlib.util
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import unittest
from unittest.mock import patch


PACKAGE = Path(__file__).resolve().parent
ROOT = PACKAGE.parents[1]
sys.path.insert(0, str(PACKAGE))
SPEC = importlib.util.spec_from_file_location("smoke_admission_collector", PACKAGE / "run.py")
collector = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(collector)
SPEC = importlib.util.spec_from_file_location("smoke_admission_entrypoint", PACKAGE / "smoke.py")
smoke = importlib.util.module_from_spec(SPEC)
with patch.dict(sys.modules, {"run": collector}):
    SPEC.loader.exec_module(smoke)
snapshot = sys.modules[collector.GeneratedSource.__module__]


class FixtureSource(collector.GeneratedSource):
    def assert_frozen(self):
        # Source/tool pinning is outside this synthetic compiler/lock fixture.
        pass

    def snapshot_generated(self, directory, name):
        return collector.generated_sources(directory, name)


class SmokeAdmissionTests(unittest.TestCase):
    def setUp(self):
        (ROOT / "target").mkdir(exist_ok=True)
        temporary = tempfile.TemporaryDirectory(dir=ROOT / "target")
        self.addCleanup(temporary.cleanup)
        self.directory = Path(temporary.name)
        self.output = self.directory / "smoke"
        self.target_dir = self.directory / "cargo"
        self.target_dir.mkdir()
        self.shared_binary = self.target_dir / "native_parity"
        self.generated = self.target_dir / "generated"
        self.generated.mkdir()
        self.input = {
            "target": "pike_attribution", "index": "0", "input_bytes": 2,
            "input_sha256": collector.sha(b"ab"),
        }
        self.native_log = None
        self.evidence = (ROOT / "benches/performance_runs"
                         / f"official_api_suite_smoke_test_{self.directory.name}.json")
        self.addCleanup(self.evidence.unlink, missing_ok=True)
        self.stdout = io.StringIO()
        self.argv = [
            str(PACKAGE / "smoke.py"), "--case", "pike_attribution:0",
            "--output", str(self.output), "--target-dir", str(self.target_dir),
            "--evidence", str(self.evidence),
        ]
        stack = self.enterContext(ExitStack())
        stack.enter_context(patch.object(smoke, "configure_stage", return_value="fixture"))
        stack.enter_context(patch.object(smoke, "require_committed_source"))
        stack.enter_context(patch.object(smoke, "verify_original_sources"))
        stack.enter_context(patch.object(smoke, "production_fingerprint", return_value="fixture"))
        stack.enter_context(patch.object(smoke, "sources", return_value=[]))
        stack.enter_context(patch.object(smoke, "inventory", return_value={"fixture": True}))
        stack.enter_context(patch.object(smoke, "registry", return_value=[{"selector": "selected"}]))
        stack.enter_context(patch.object(smoke.subprocess, "check_output",
                                        side_effect=self.source_command))
        stack.enter_context(patch.object(smoke.subprocess, "run", side_effect=self.compiler))
        stack.enter_context(patch.object(sys, "argv", self.argv))

    def source_command(self, invocation, **kwargs):
        if invocation[:2] == ["git", "ls-files"]:
            return ""
        if invocation[:3] == ["git", "diff", "HEAD"]:
            return b""
        if invocation == ["rustc", "-vV"]:
            return "synthetic compiler; no native proof"
        raise AssertionError(f"unexpected source command: {invocation}")

    def compiler(self, invocation, **kwargs):
        if invocation[0] == "cargo":
            label = kwargs["env"]["API_SUITE_TARGET"]
            self.shared_binary.write_text(f"synthetic executable {label}\n")
            (self.generated / "original.rs").write_text(f"// callback {label}\n")
            for message in (
                {"reason": "compiler-artifact", "target": {"name": "native_parity"},
                 "executable": str(self.shared_binary)},
                {"reason": "build-script-executed",
                 "package_id": "regexity-official-api-suite fixture",
                 "out_dir": str(self.generated)},
            ):
                kwargs["stdout"].write(json.dumps(message) + "\n")
        else:
            self.assertTrue(Path(invocation[0]).is_file())
            text = self.native_log
            if text is None:
                text = "API_SUITE_PARITY " + json.dumps({"input": self.input}) + "\n"
            kwargs["stdout"].write(text)
        return subprocess.CompletedProcess(invocation, 0)

    def run_smoke(self):
        with redirect_stdout(self.stdout):
            smoke.main()

    def assert_not_admitted(self):
        self.assertNotIn("PASS", self.stdout.getvalue())
        self.assertFalse((self.output / "smoke.json").exists())
        self.assertFalse(self.evidence.exists())

    def new_attempt(self, label):
        self.output = self.directory / label
        self.evidence = self.evidence.with_name(
            f"official_api_suite_smoke_test_{self.directory.name}_{label}.json")
        self.addCleanup(self.evidence.unlink, missing_ok=True)
        self.argv[self.argv.index("--output") + 1] = str(self.output)
        self.argv[self.argv.index("--evidence") + 1] = str(self.evidence)
        self.stdout = io.StringIO()

    def test_selected_input_is_admitted_with_private_same_build_artifacts(self):
        self.run_smoke()
        result = json.loads(self.evidence.read_text())
        self.assertEqual(result, json.loads((self.output / "smoke.json").read_text()))
        self.assertEqual(len(result["cases"]), 1)
        case = result["cases"][0]
        self.assertEqual(case["parity"]["input"], self.input)
        self.assertEqual((case["target"], case["case_index"]), ("pike_attribution", 0))
        binary = ROOT / case["binary"]
        self.assertEqual(case["binary_sha256"], collector.sha(binary.read_bytes()))
        self.assertEqual(binary.stat().st_mode & 0o777, 0o555)
        for relative, expected in case["generated_source_sha256"].items():
            retained = ROOT / relative
            self.assertEqual(expected, collector.sha(retained.read_bytes()))
            self.assertEqual(retained.stat().st_mode & 0o777, 0o444)
        self.assertIn("native parity PASS", self.stdout.getvalue())
        self.assertEqual(result["measurement_status"], "not-run")
        self.assertEqual(result["actual_Ir_rows"], 0)
        self.assertIs(result["global_coverage_complete"], False)

    def test_wrong_target_input_never_prints_pass_or_records_evidence(self):
        self.input["target"] = "cps_bound_attribution"
        with self.assertRaisesRegex(ValueError, "selected original recipe"):
            self.run_smoke()
        self.assert_not_admitted()

    def test_empty_selected_input_certificate_is_valid(self):
        self.input.update(input_bytes=0, input_sha256=collector.sha(b""))
        self.run_smoke()
        case = json.loads(self.evidence.read_text())["cases"][0]
        self.assertEqual(case["parity"]["input"], self.input)
        self.assertIn("native parity PASS", self.stdout.getvalue())

    def test_wrong_index_input_never_prints_pass_or_records_evidence(self):
        self.input["index"] = "1"
        with self.assertRaisesRegex(ValueError, "selected original recipe"):
            self.run_smoke()
        self.assert_not_admitted()

    def test_invalid_input_proof_never_records_evidence(self):
        original = dict(self.input)
        for index, mutation in enumerate((
            {"input_bytes": -1}, {"input_bytes": True}, {"input_sha256": "not-a-digest"},
            {"index": 0}, {"unexpected": "field"},
        )):
            with self.subTest(mutation=mutation):
                self.input = original | mutation
                self.new_attempt(f"invalid-{index}")
                with self.assertRaisesRegex(ValueError, "selected original recipe"):
                    self.run_smoke()
                self.assert_not_admitted()

    def test_missing_or_duplicate_parity_certificate_never_records_evidence(self):
        certificate = "API_SUITE_PARITY " + json.dumps({"input": self.input}) + "\n"
        for index, text in enumerate(("", "ordinary output\n", certificate * 2)):
            with self.subTest(log=text):
                self.native_log = text
                self.new_attempt(f"certificate-{index}")
                with self.assertRaisesRegex(ValueError, "exactly one"):
                    self.run_smoke()
                self.assert_not_admitted()

    def test_compiler_failure_never_records_evidence(self):
        with patch.object(smoke.subprocess, "run",
                          side_effect=subprocess.CalledProcessError(1, ["cargo", "build"])):
            with self.assertRaises(subprocess.CalledProcessError):
                self.run_smoke()
        self.assert_not_admitted()

    def test_target_directory_guard_is_not_bypassed(self):
        self.argv[self.argv.index("--target-dir") + 1] = str(ROOT / "tools")
        with self.assertRaises(SystemExit) as raised:
            self.run_smoke()
        self.assertEqual(raised.exception.code, 2)
        self.assert_not_admitted()

    def test_smoke_and_collector_share_lock_through_private_copy_and_source_capture(self):
        self.assert_shared_snapshot("native_parity")

    def test_smoke_holds_collector_lock_until_generated_source_is_retained(self):
        self.assert_shared_snapshot("original.rs")

    def test_smoke_holds_shared_snapshot_lock_while_compiler_runs(self):
        def compiler_under_lock(invocation, **kwargs):
            if invocation[0] == "cargo":
                with (self.target_dir / ".native-source-snapshot.lock").open("a") as lock:
                    with self.assertRaises(BlockingIOError):
                        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            return self.compiler(invocation, **kwargs)

        with patch.object(smoke.subprocess, "run", side_effect=compiler_under_lock):
            self.run_smoke()

    def assert_shared_snapshot(self, paused_name):
        copy_started = threading.Event()
        release_copy = threading.Event()
        collector_lock_attempted = threading.Event()
        real_copy = smoke.shutil.copyfile
        real_locked = snapshot.locked
        guard = object.__new__(FixtureSource)
        guard.identity = {"fixture": "synthetic compiler only"}
        collector_env = {
            "CARGO_TARGET_DIR": str(self.target_dir),
            "API_SUITE_TARGET": "cps_bound_attribution",
        }

        def paused_copy(source, destination, *args, **kwargs):
            if (Path(destination).name == paused_name
                    and Path(destination).is_relative_to(self.output)):
                copy_started.set()
                if not release_copy.wait(10):
                    raise TimeoutError("test did not release smoke executable copy")
            return real_copy(source, destination, *args, **kwargs)

        @contextmanager
        def observed_collector_lock(path):
            collector_lock_attempted.set()
            with real_locked(path):
                yield

        with patch.object(smoke.shutil, "copyfile", side_effect=paused_copy):
            with ThreadPoolExecutor(max_workers=2) as pool:
                smoke_future = pool.submit(self.run_smoke)
                try:
                    self.assertTrue(copy_started.wait(10), "smoke did not reach executable copy")
                    with (self.target_dir / ".native-source-snapshot.lock").open("a") as lock:
                        try:
                            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                        except BlockingIOError:
                            smoke_held_lock = True
                        else:
                            smoke_held_lock = False
                            fcntl.flock(lock, fcntl.LOCK_UN)
                    with patch.object(snapshot, "locked", side_effect=observed_collector_lock):
                        collector_future = pool.submit(
                            guard.build, ["cargo", "build"], collector_env,
                            self.directory / "collector", "native_parity", {"fixture": "collector"})
                        self.assertTrue(collector_lock_attempted.wait(10))
                        if not smoke_held_lock:
                            # Force the old unlocked smoke to copy the other job's bytes.
                            collector_future.result(timeout=10)
                        release_copy.set()
                        smoke_future.result(timeout=10)
                        collector_binary, artifact = collector_future.result(timeout=10)
                finally:
                    release_copy.set()
        case = json.loads(self.evidence.read_text())["cases"][0]
        self.assertEqual((ROOT / case["binary"]).read_text(),
                         "synthetic executable pike_attribution\n")
        for relative in case["generated_source_sha256"]:
            self.assertEqual((ROOT / relative).read_text(), "// callback pike_attribution\n")
        self.assertEqual(collector_binary.read_text(), "synthetic executable cps_bound_attribution\n")
        guard.verify_binary(artifact, {"fixture": "collector"})
        self.assertTrue(smoke_held_lock, "smoke must use the collector's shared snapshot lock")


if __name__ == "__main__":
    unittest.main()
