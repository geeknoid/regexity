"""Selected toolchain byte identities, with small real files and mocked discovery."""

import importlib.util
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "benches/performance_runs"))
SPEC = importlib.util.spec_from_file_location(
    "focused_tool_identity_tests", ROOT / "tools/focused-instructions/run.py"
)
focused = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(focused)

import native_source as native


class SelectedToolIdentityTests(unittest.TestCase):
    def setUp(self):
        (ROOT / "target").mkdir(exist_ok=True)
        temporary = tempfile.TemporaryDirectory(prefix="tool-identity-", dir=ROOT / "target")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.sysroot = self.root / "toolchain"
        self.launchers = {}
        for name in ("cargo", "rustc", "valgrind", "gungraun-runner"):
            self.launchers[name] = self.write(f"launchers/bin/{name}", b"launcher " + name.encode())
        for name in ("cargo", "rustc"):
            self.write(f"toolchain/bin/{name}", b"actual " + name.encode())
        self.driver = self.write("toolchain/lib/librustc_driver-fixture.so", b"actual compiler driver")
        self.engine = self.write("engines/callgrind-amd64-linux", b"actual callgrind engine")
        self.write("engines/vgpreload_core-amd64-linux.so", b"core preload")
        self.write("engines/vgpreload_callgrind-amd64-linux.so", b"callgrind preload")
        self.loaded_driver = self.driver
        self.which = self.enterContext(patch.object(
            native.shutil, "which", side_effect=lambda name, **kwargs: str(self.launchers[name])
        ))
        self.commands = self.enterContext(patch.object(
            native.subprocess, "check_output", side_effect=self.command
        ))
        self.enterContext(patch.dict(focused.os.environ, {
            "VALGRIND_LIB": str(self.engine.parent),
        }, clear=True))

    def write(self, relative, data):
        path = self.root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        return path

    def command(self, arguments, **kwargs):
        if Path(arguments[0]).name == "rustc" and arguments[1:] == ["--print", "sysroot"]:
            return str(self.sysroot)
        if arguments[0] == "ldd":
            return f"librustc_driver-fixture.so => {self.loaded_driver} (0x123)\n"
        if arguments[-1] == "-vV" and Path(arguments[0]).name in ("rustc", "cargo"):
            return f"{Path(arguments[0]).name} fixture version"
        raise AssertionError(f"unexpected external command: {arguments!r}")

    def test_fingerprint_includes_actual_compiler_driver_bytes(self):
        result = focused.tool_fingerprint()
        self.assertEqual(result["rustc_driver"], {
            "path": str(self.driver), "sha256": native.sha(self.driver.read_bytes()),
        })

    def test_driver_mutation_changes_fingerprint_without_launcher_or_version_change(self):
        first = focused.tool_fingerprint()
        self.driver.write_bytes(b"modified actual compiler driver")
        second = focused.tool_fingerprint()
        self.assertNotEqual(first, second)

    def test_delegating_launchers_do_not_replace_actual_toolchain_identity(self):
        result = focused.tool_fingerprint()
        for name in ("cargo", "rustc"):
            with self.subTest(tool=name):
                actual = self.sysroot / "bin" / name
                self.assertEqual(result[name]["sha256"], focused.digest(actual.read_bytes()))
                self.assertEqual(result[name]["path"], str(actual))

    def test_missing_compiler_driver_fails_closed(self):
        self.driver.unlink()
        with self.assertRaises(RuntimeError):
            focused.tool_fingerprint()

    def test_ambiguous_compiler_driver_fails_closed(self):
        self.write("toolchain/lib/librustc_driver-other.so", b"ambiguous driver")
        with self.assertRaises(RuntimeError):
            focused.tool_fingerprint()

    @unittest.skipUnless(sys.platform.startswith("linux"), "Linux loader identity contract")
    def test_loader_override_to_different_driver_fails_closed(self):
        self.loaded_driver = self.write("override/librustc_driver-fixture.so", b"foreign driver")
        with self.assertRaises(RuntimeError):
            focused.tool_fingerprint()

    def test_runner_override_and_actual_engine_bytes_are_fingerprinted(self):
        override = self.write("runner-override", b"runner override")
        with patch.dict(focused.os.environ, {"GUNGRAUN_RUNNER": str(override)}):
            result = focused.tool_fingerprint()
        self.assertEqual(result["runner_override"]["sha256"], focused.digest(override.read_bytes()))
        self.assertEqual(result["callgrind"][str(self.engine)],
                         focused.digest(self.engine.read_bytes()))

    def test_native_supplied_environment_controls_discovery_and_loader_checks(self):
        supplied = {"PATH": "/selected/path", "VALGRIND_LIB": str(self.engine.parent)}
        result = native.tool_fingerprint(supplied)
        self.assertEqual(result["rustc_driver"]["sha256"], native.sha(self.driver.read_bytes()))
        self.assertTrue(all(call.kwargs["path"] == supplied["PATH"]
                            for call in self.which.call_args_list))
        self.assertTrue(all(call.kwargs["env"] is supplied for call in self.commands.call_args_list))


if __name__ == "__main__":
    unittest.main()
