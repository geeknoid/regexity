"""Resume admission tests using real evidence files, not native execution proof."""

from contextlib import ExitStack
import copy
import importlib.util
import json
from pathlib import Path
from types import SimpleNamespace
import tempfile
import unittest
from unittest.mock import Mock, patch


PACKAGE = Path(__file__).resolve().parent
ROOT = PACKAGE.parents[1]
SPEC = importlib.util.spec_from_file_location("api_admission_collector", PACKAGE / "run.py")
collector = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(collector)


class ResumeAdmissionTests(unittest.TestCase):
    def setUp(self):
        (ROOT / "target").mkdir(exist_ok=True)
        temporary = tempfile.TemporaryDirectory(dir=ROOT / "target")
        self.addCleanup(temporary.cleanup)
        self.output = Path(temporary.name)
        self.args = SimpleNamespace(
            target="pike_attribution", case_index=0, output=self.output,
            target_dir=self.output / "cargo", production_ref="fixture",
            resume=True, parity_only=False,
        )
        self.row = {
            "selector": "fixture", "engines": ["ours", "regex"],
            "target": self.args.target, "case_index": 0,
        }
        self.input = {
            "target": self.args.target, "index": "0", "input_bytes": 2,
            "input_sha256": collector.sha(b"ab"),
        }
        parity = {"input": self.input}
        parity_log = self.output / "parity.log"
        parity_log.write_text("API_SUITE_PARITY " + json.dumps(parity) + "\n")
        self.result = {
            "schema": "regexity-original-api-suite-v1",
            "source_identity": {}, "recipe": dict(
                self.row, temperature="original-cold-no-matcher-warmup",
                parity="separate native process; never in measured setup"),
            "status": "measured", "profiles": {}, "parity": parity,
            "parity_artifact": {}, "parity_log_sha256": collector.sha(parity_log.read_bytes()),
            "parity_generated_source_sha256": self.generated("parity-artifact"),
            "global_coverage_complete": False, "inventory": {"fixture": True},
        }
        self.result["parity_artifact"]["generated_source_sha256"] = dict(
            self.result["parity_generated_source_sha256"])
        for engine in self.row["engines"]:
            artifact = {"path": str((self.output / engine / "native").relative_to(ROOT))}
            self.result["profiles"][engine] = {
                "engine": engine, "Ir": 1, "artifact": artifact,
                "source_identity": {},
                "generated_source_sha256": self.generated(f"artifact-{engine}"),
                "invocation": [
                    str(ROOT / artifact["path"]), "*::native", "--nocapture",
                    "--home", str(self.output / engine),
                ],
            }
            self.log(engine).write_text("API_SUITE_INPUT " + json.dumps(self.input) + "\n")
            arm = self.result["profiles"][engine]
            artifact["generated_source_sha256"] = dict(arm["generated_source_sha256"])
            arm.update(
                log=str(self.log(engine).relative_to(ROOT)),
                log_sha256=collector.sha(self.log(engine).read_bytes()), input=dict(self.input),
            )
        stack = self.enterContext(ExitStack())
        stack.enter_context(patch.object(collector, "verify_original_sources"))
        stack.enter_context(patch.object(collector, "sources", return_value=[]))
        stack.enter_context(patch.object(collector, "registry", return_value=[self.row]))
        stack.enter_context(patch.object(collector, "census_for", return_value={"fixture": True}))
        self.guard = Mock()
        stack.enter_context(patch.object(collector, "ApiSource", return_value=self.guard))

    def generated(self, name):
        path = self.output / name / "generated" / "original.rs"
        path.parent.mkdir(parents=True)
        path.write_text("// retained callback fixture\n")
        return {str(path.relative_to(ROOT)): collector.sha(path.read_bytes())}

    def log(self, engine):
        return self.output / f"{engine}.log"

    def resume(self):
        (self.output / "measurement.json").write_text(json.dumps(self.result))
        return collector.collect(self.args)

    def test_intact_measured_logs_are_admitted(self):
        self.assertEqual(self.resume(), self.result)

    def test_deleting_either_measured_log_is_rejected(self):
        for engine in self.row["engines"]:
            with self.subTest(engine=engine):
                path = self.log(engine)
                original = path.read_bytes()
                path.unlink()
                with self.assertRaises((ValueError, FileNotFoundError)):
                    self.resume()
                path.write_bytes(original)

    def test_missing_or_duplicate_measured_certificate_is_rejected(self):
        for content in ("ordinary benchmark output\n", ""):
            for engine in self.row["engines"]:
                with self.subTest(engine=engine, content=content):
                    path = self.log(engine)
                    original = path.read_bytes()
                    path.write_text(content)
                    self.result["profiles"][engine]["log_sha256"] = collector.sha(path.read_bytes())
                    with self.assertRaises(ValueError):
                        self.resume()
                    path.write_bytes(original)
                    self.result["profiles"][engine]["log_sha256"] = collector.sha(original)
        self.log("ours").write_bytes(self.log("ours").read_bytes() * 2)
        self.result["profiles"]["ours"]["log_sha256"] = collector.sha(self.log("ours").read_bytes())
        with self.assertRaises(ValueError):
            self.resume()

    def test_measured_input_selector_length_and_digest_must_match_parity(self):
        mutations = {
            "target": "cps_bound_attribution", "index": "1",
            "input_bytes": 8, "input_sha256": collector.sha(b"abcdefgh"),
        }
        for engine in self.row["engines"]:
            for key, value in mutations.items():
                with self.subTest(engine=engine, field=key):
                    observed = dict(self.input, **{key: value})
                    self.log(engine).write_text("API_SUITE_INPUT " + json.dumps(observed) + "\n")
                    self.result["profiles"][engine]["log_sha256"] = collector.sha(self.log(engine).read_bytes())
                    with self.assertRaises(ValueError):
                        self.resume()
                    self.log(engine).write_text("API_SUITE_INPUT " + json.dumps(self.input) + "\n")
                    self.result["profiles"][engine]["log_sha256"] = collector.sha(self.log(engine).read_bytes())

    def test_same_certificate_but_changed_measured_output_is_rejected(self):
        with self.log("ours").open("a") as stream:
            stream.write("changed benchmark output\n")
        with self.assertRaises(ValueError):
            self.resume()

    def test_substituted_source_manifest_cannot_rebind_an_existing_executable(self):
        arm = self.result["profiles"]["ours"]
        relative = next(iter(arm["generated_source_sha256"]))
        path = ROOT / relative
        path.write_text("// substituted callback and fresh hash\n")
        arm["generated_source_sha256"][relative] = collector.sha(path.read_bytes())
        with self.assertRaises(ValueError):
            self.resume()

    def test_retained_callback_source_tampering_is_rejected(self):
        relative = next(iter(self.result["profiles"]["ours"]["generated_source_sha256"]))
        (ROOT / relative).write_text("// different callback\n")
        with self.assertRaises(ValueError):
            self.resume()

    def test_missing_native_arm_is_not_complete_measurement(self):
        del self.result["profiles"]["regex"]
        with self.assertRaises(ValueError):
            self.resume()

    def test_parity_only_record_cannot_resume_as_measured(self):
        self.result["status"] = "native-parity-only"
        with self.assertRaises(ValueError):
            self.resume()

    def test_parity_log_tampering_is_rejected(self):
        altered = copy.deepcopy(self.result["parity"])
        altered["input"]["input_sha256"] = collector.sha(b"wrong")
        (self.output / "parity.log").write_text("API_SUITE_PARITY " + json.dumps(altered) + "\n")
        with self.assertRaises(ValueError):
            self.resume()


if __name__ == "__main__":
    unittest.main()
