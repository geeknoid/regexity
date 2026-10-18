"""Real lock/file tests with synthetic compiler bytes; not native regex proof."""

from concurrent.futures import ThreadPoolExecutor
import fcntl
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import unittest
from unittest.mock import patch


PACKAGE = Path(__file__).resolve().parent
ROOT = PACKAGE.parents[1]
sys.path.insert(0, str(ROOT / "tools"))
SPEC = importlib.util.spec_from_file_location("collector_build_snapshot", PACKAGE / "build_snapshot.py")
snapshot = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(snapshot)


class FixtureSource(snapshot.GeneratedSource):
    def assert_frozen(self):
        # Only source/tool fingerprinting is out of scope; build/locks/files are real.
        pass

    def snapshot_generated(self, directory, name):
        if self.capture_started is not None:
            self.capture_started.set()
            if not self.release_capture.wait(10):
                raise TimeoutError("test did not release source capture")
        path = directory / "original.rs"
        path.write_bytes(self.shared_source.read_bytes())
        path.chmod(0o444)
        return {str(path.relative_to(ROOT)): snapshot.sha(path.read_bytes())}


class AtomicSnapshotTests(unittest.TestCase):
    def setUp(self):
        (ROOT / "target").mkdir(exist_ok=True)
        temporary = tempfile.TemporaryDirectory(dir=ROOT / "target")
        self.addCleanup(temporary.cleanup)
        self.directory = Path(temporary.name)
        self.target = self.directory / "cargo"
        self.target.mkdir()
        self.shared_source = self.target / "original.rs"
        self.shared_binary = self.target / "native"
        self.env = os.environ | {"CARGO_TARGET_DIR": str(self.target)}

    def guard(self, capture_started=None, release_capture=None):
        guard = object.__new__(FixtureSource)
        guard.identity = {"test": "synthetic-compiler-only"}
        guard.capture_started = capture_started
        guard.release_capture = release_capture
        guard.shared_source = self.shared_source
        return guard

    def compiler(self, invocation, **kwargs):
        label = invocation[0]
        self.shared_source.write_text(f"// source {label}\n")
        self.shared_binary.write_bytes(f"synthetic executable {label}".encode())
        kwargs["stdout"].write(json.dumps({
            "reason": "compiler-artifact", "target": {"name": "native"},
            "executable": str(self.shared_binary),
        }) + "\n")
        return subprocess.CompletedProcess(invocation, 0)

    def build(self, guard, label):
        return guard.build([label], self.env, self.directory / label, "native", {"label": label})

    def test_concurrent_builds_cannot_mix_source_and_private_executable(self):
        capturing = threading.Event()
        release = threading.Event()
        second_entered = threading.Event()
        first = self.guard(capturing, release)
        second = self.guard()

        def second_build():
            second_entered.set()
            return self.build(second, "second")

        with patch.object(snapshot.subprocess, "run", side_effect=self.compiler):
            with ThreadPoolExecutor(max_workers=2) as pool:
                first_future = pool.submit(self.build, first, "first")
                try:
                    self.assertTrue(capturing.wait(10), "first build never reached source capture")
                    with (self.target / ".native-source-snapshot.lock").open("a") as lock:
                        with self.assertRaises(BlockingIOError):
                            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    second_future = pool.submit(second_build)
                    self.assertTrue(second_entered.wait(10))
                    self.assertEqual(self.shared_binary.read_bytes(), b"synthetic executable first")
                finally:
                    release.set()
                first_binary, first_record = first_future.result(timeout=10)
                second_binary, second_record = second_future.result(timeout=10)
        for label, guard, binary, record in [
            ("first", first, first_binary, first_record),
            ("second", second, second_binary, second_record),
        ]:
            self.assertEqual(binary.read_bytes(), f"synthetic executable {label}".encode())
            retained = next(iter(record["generated_source_sha256"]))
            self.assertEqual((ROOT / retained).read_text(), f"// source {label}\n")
            guard.verify_binary(record, {"label": label})
        self.assertEqual(self.shared_source.read_text(), "// source second\n")
        self.assertEqual(first_binary.read_bytes(), b"synthetic executable first")

    def test_mutable_retained_source_is_rejected_even_with_unchanged_bytes(self):
        guard = self.guard()
        with patch.object(snapshot.subprocess, "run", side_effect=self.compiler):
            _, record = self.build(guard, "first")
        path = ROOT / next(iter(record["generated_source_sha256"]))
        path.chmod(0o644)
        with self.assertRaises(ValueError):
            guard.verify_binary(record)

    def test_retained_source_tamper_or_deletion_is_rejected(self):
        guard = self.guard()
        with patch.object(snapshot.subprocess, "run", side_effect=self.compiler):
            _, record = self.build(guard, "first")
        path = ROOT / next(iter(record["generated_source_sha256"]))
        path.chmod(0o644)
        path.write_text("// wrong source\n")
        path.chmod(0o444)
        with self.assertRaises(ValueError):
            guard.verify_binary(record)
        path.unlink()
        with self.assertRaises(ValueError):
            guard.verify_binary(record)


if __name__ == "__main__":
    unittest.main()
