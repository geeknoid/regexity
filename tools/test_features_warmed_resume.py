"""Native recovery contracts; synthetic profiles are not performance evidence."""

import argparse
from contextlib import ExitStack
from contextlib import redirect_stdout
import copy
import fcntl
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import sys
import subprocess
import tarfile
import tempfile
import unittest
from unittest.mock import patch


ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "benches/performance_runs"))
SPEC = importlib.util.spec_from_file_location(
    "features_warmed_resume", ROOT / "tools/features-warmed/run.py")
collector = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(collector)
import native_source as native
GENERATOR_SPEC = importlib.util.spec_from_file_location(
    "features_warmed_fixture_generator", ROOT / "tools/features-warmed/generate.py")
generator = importlib.util.module_from_spec(GENERATOR_SPEC)
GENERATOR_SPEC.loader.exec_module(generator)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def pinned_tools():
    resource = ROOT / "benches/performance_runs/sswork_pinned_tools.json"
    return json.loads(resource.read_text())["tools"]


def generate_to(directory):
    directory.mkdir(parents=True, exist_ok=True)
    with patch.object(sys, "argv", ["generate.py", str(directory)]):
        generator.main()


class RegionFixture(unittest.TestCase):
    def setUp(self):
        target = ROOT / "target"
        target.mkdir(exist_ok=True)
        temporary = tempfile.TemporaryDirectory(prefix="native-resume-test-", dir=target)
        self.addCleanup(temporary.cleanup)
        self.directory = Path(temporary.name)
        private = self.directory / "private"
        private.mkdir(mode=0o700)
        self.binary = private / "features_warmed"
        self.binary.write_bytes(b"\x7fELFsynthetic-fixture-not-executed")
        self.binary.chmod(0o555)
        self.generated = self.directory / "generated.rs"
        self.generated.write_bytes(b"// synthetic generated recipe\n")
        self.artifact = {
            "path": str(self.binary), "sha256": sha(self.binary.read_bytes()),
            "cargo_artifact": str(self.directory / "original"),
            "identity": {
                "stage": "candidate", "source_sha256": {"fixture.rs": "a" * 64},
                "generated_source_sha256": {
                    self.relative(self.generated): sha(self.generated.read_bytes())},
            },
            "tools": {"rustc_driver": {"sha256": "b" * 64}},
        }
        (private / "artifact.json").write_text(json.dumps(self.artifact))
        self.log = self.directory / "baseline.case007.log"
        self.log.write_text("baseline case007 completed\n")
        self.profile = self.directory / "baseline.case007.out"
        self.row = {
            "index": 7, "engine": "baseline", "exit_code": 0,
            "log": self.relative(self.log), "log_sha256": sha(self.log.read_bytes()),
            "attestation": {
                "executable_sha256_before": self.artifact["sha256"],
                "executable_sha256_after": self.artifact["sha256"],
                "command": [str(self.binary), "*::baseline::case007"],
                "profiles": [],
            },
        }
        self.set_profile()
        self.archive = self.directory / "raw" / "baseline.case007.tar.gz"
        self.archive.parent.mkdir()
        self.pack()

    def relative(self, path):
        return str(path.relative_to(ROOT))

    def set_profile(self, instructions=19, events="Dr Ir", summary=None, command=None):
        command = command or f"{self.binary} --bench baseline::case007"
        summary = summary if summary is not None else f"999 {instructions}"
        self.profile.write_text(
            f"# callgrind format\ncmd: {command}\nevents: {events}\nsummary: {summary}\n")
        data = self.profile.read_bytes()
        self.row["attestation"]["profiles"] = [{
            "path": self.relative(self.profile), "sha256": sha(data),
            "header_sha256": collector.profile_header_sha256(data),
            "command": f"cmd: {command}",
        }]

    def pack(self, members=None):
        members = members if members is not None else {
            self.relative(path): path.read_bytes() for path in (self.log, self.profile)}
        with tarfile.open(self.archive, "w:gz") as bundle:
            for name, data in members.items():
                member = tarfile.TarInfo(name)
                member.size = len(data)
                bundle.addfile(member, io.BytesIO(data))
        self.row["durable_raw_archive"] = {
            "path": self.relative(self.archive), "sha256": sha(self.archive.read_bytes()),
            "elf_sha256": self.artifact["sha256"],
        }

    def verify(self, restore=False):
        return collector.verify_region(self.row, self.artifact, restore=restore)

    def assert_rejected(self):
        with self.assertRaises((ValueError, RuntimeError, OSError)):
            self.verify(restore=True)


class RetainedRegionTests(RegionFixture):
    def test_valid_region_reopens_real_archive_receipt_log_and_profile(self):
        self.assertEqual(self.verify(), [19])

    def test_ir_is_selected_by_event_name_not_first_counter(self):
        self.set_profile(events="Dr Dw Ir", summary="999 888 23")
        self.pack()
        self.assertEqual(self.verify(), [23])

    def test_zero_and_negative_ir_are_rejected_even_when_rehashed(self):
        for value in (0, -1):
            with self.subTest(instructions=value):
                self.set_profile(instructions=value)
                self.pack()
                self.assert_rejected()

    def test_profile_without_ir_is_rejected(self):
        self.set_profile(events="Dr Dw", summary="10 20")
        self.pack()
        self.assert_rejected()

    def test_changed_raw_archive_is_rejected(self):
        self.archive.write_bytes(b"not the retained archive")
        self.assert_rejected()

    def test_missing_archive_file_is_rejected(self):
        self.archive.unlink()
        self.assert_rejected()

    def test_missing_archive_receipt_is_not_a_durable_completed_region(self):
        del self.row["durable_raw_archive"]
        self.assert_rejected()

    def test_archive_cannot_be_rebound_to_another_stage_elf(self):
        self.row["durable_raw_archive"]["elf_sha256"] = "c" * 64
        self.assert_rejected()

    def test_changed_profile_is_not_overwritten_by_restore(self):
        self.profile.write_bytes(b"changed retained profile")
        self.assert_rejected()
        self.assertEqual(self.profile.read_bytes(), b"changed retained profile")

    def test_changed_log_is_not_overwritten_by_restore(self):
        self.log.write_bytes(b"changed retained log")
        self.assert_rejected()
        self.assertEqual(self.log.read_bytes(), b"changed retained log")

    def test_missing_raw_files_restore_only_from_verified_archive(self):
        expected_log, expected_profile = self.log.read_bytes(), self.profile.read_bytes()
        self.log.unlink()
        self.profile.unlink()
        self.assertEqual(self.verify(restore=True), [19])
        self.assertEqual(self.log.read_bytes(), expected_log)
        self.assertEqual(self.profile.read_bytes(), expected_profile)

    def test_missing_raw_files_without_restore_are_not_admitted(self):
        self.profile.unlink()
        with self.assertRaises(FileNotFoundError):
            self.verify()

    def test_archive_missing_required_member_is_rejected(self):
        self.pack({self.relative(self.log): self.log.read_bytes()})
        self.assert_rejected()

    def test_archive_with_extra_member_is_rejected(self):
        self.pack({
            self.relative(self.log): self.log.read_bytes(),
            self.relative(self.profile): self.profile.read_bytes(),
            self.relative(self.directory / "unexpected"): b"unbound raw evidence",
        })
        self.assert_rejected()

    def test_rehashed_archive_with_changed_member_bytes_is_rejected(self):
        self.pack({
            self.relative(self.log): self.log.read_bytes(),
            self.relative(self.profile): b"counter substitution",
        })
        self.assert_rejected()

    def test_success_without_raw_profile_is_rejected(self):
        self.row["attestation"]["profiles"] = []
        self.pack({self.relative(self.log): self.log.read_bytes()})
        self.assert_rejected()

    def test_duplicate_success_profiles_are_rejected(self):
        self.row["attestation"]["profiles"] *= 2
        self.assert_rejected()

    def test_foreign_elf_in_profile_command_is_rejected_even_when_rehashed(self):
        self.set_profile(command="/foreign/features_warmed --bench baseline::case007")
        self.pack()
        self.assert_rejected()

    def test_before_and_after_elf_attestations_must_match(self):
        for field in ("executable_sha256_before", "executable_sha256_after"):
            with self.subTest(field=field):
                original = self.row["attestation"][field]
                self.row["attestation"][field] = "d" * 64
                self.assert_rejected()
                self.row["attestation"][field] = original

    def test_changed_immutable_elf_is_rejected(self):
        self.binary.chmod(0o755)
        self.binary.write_bytes(b"replacement")
        self.binary.chmod(0o555)
        self.assert_rejected()

    def test_writable_elf_is_rejected_without_content_change(self):
        self.binary.chmod(0o755)
        self.assert_rejected()

    def test_changed_source_driver_or_environment_receipt_is_rejected(self):
        for field, value in (
            ("identity", {"stage": "final", "environment": {"RUSTFLAGS": "changed"}}),
            ("tools", {"rustc_driver": {"sha256": "e" * 64}}),
        ):
            with self.subTest(field=field):
                altered = copy.deepcopy(self.artifact)
                altered[field] = value
                with self.assertRaises(RuntimeError):
                    collector.verify_region(self.row, altered, restore=True)

    def test_region_engine_case_and_exact_invocation_cannot_be_rebound(self):
        for field, value in (
            ("engine", "cold"), ("engine", "reference"), ("index", 8),
            ("index", -1), ("index", 157), ("index", True),
        ):
            with self.subTest(field=field, value=value):
                altered = copy.deepcopy(self.row)
                altered[field] = value
                with self.assertRaises(ValueError):
                    collector.verify_region(altered, self.artifact, restore=True)

    def test_wildcard_case_filter_cannot_certify_one_exact_region(self):
        self.row["attestation"]["command"][1] = "*::baseline::*"
        self.assert_rejected()

    def test_rehashed_oracle_archive_does_not_hide_changed_physical_oracle_log(self):
        oracle = self.directory / "oracle.log"
        oracle.write_bytes(b"original operation-specific certificate")
        self.row["oracle_logs"] = {self.relative(oracle): sha(oracle.read_bytes())}
        self.pack({
            self.relative(self.log): self.log.read_bytes(),
            self.relative(self.profile): self.profile.read_bytes(),
            self.relative(oracle): oracle.read_bytes(),
        })
        oracle.write_bytes(b"altered operation-specific certificate")
        self.assert_rejected()
        self.assertEqual(oracle.read_bytes(), b"altered operation-specific certificate")

    def test_archive_symlink_cannot_replace_required_raw_member(self):
        with tarfile.open(self.archive, "w:gz") as bundle:
            member = tarfile.TarInfo(self.relative(self.profile))
            member.type = tarfile.SYMTYPE
            member.linkname = self.relative(self.log)
            bundle.addfile(member)
            data = self.log.read_bytes()
            member = tarfile.TarInfo(self.relative(self.log))
            member.size = len(data)
            bundle.addfile(member, io.BytesIO(data))
        self.row["durable_raw_archive"]["sha256"] = sha(self.archive.read_bytes())
        self.assert_rejected()

    def test_retained_profile_header_hash_is_independently_checked(self):
        self.row["attestation"]["profiles"][0]["header_sha256"] = "0" * 64
        self.assert_rejected()

    def test_retained_profile_command_cannot_be_changed_in_metadata_only(self):
        self.row["attestation"]["profiles"][0]["command"] += " --other-case"
        self.assert_rejected()

    def test_changed_generated_recipe_rejects_otherwise_valid_region(self):
        self.generated.write_bytes(b"// substituted generated recipe\n")
        self.assert_rejected()


class CheckpointTests(RegionFixture):
    def setUp(self):
        super().setUp()
        self.output = self.directory / "report"
        self.output.mkdir()

    def test_checkpoint_retains_exact_operation_inventory_and_region(self):
        inventory = [
            {"index": index, "operation": operation, "canonical_id": f"features/{operation}"}
            for index, operation in enumerate(("count", "captures", "set", "push_count"))]
        metadata = {"inventory": inventory, "selection_complete": False}
        collector.checkpoint(self.output, metadata, [self.row], False)
        retained = json.loads((self.output / "provenance.json").read_text())
        self.assertEqual(retained["inventory"], inventory)
        self.assertFalse(retained["selection_complete"])
        self.assertEqual(retained["regions"], [self.row])
        self.assertEqual(
            json.loads((self.output / "checkpoint.json").read_text()), [self.row])

    def test_checkpoint_writes_reports_before_requesting_git_commit(self):
        events = []

        def git_run(invocation, **kwargs):
            self.assertTrue((self.output / "checkpoint.json").is_file())
            self.assertTrue((self.output / "provenance.json").is_file())
            events.append(invocation)

        staged = self.relative(self.output / "provenance.json")
        with patch.object(collector.subprocess, "run", side_effect=git_run):
            with patch.object(collector.subprocess, "check_output", return_value=staged):
                collector.checkpoint(self.output, {}, [self.row], True)
        self.assertEqual([event[1] for event in events], ["add", "commit"])
        self.assertIn("inventory.stdout", " ".join(events[0]))
        self.assertIn("baseline.case007.tar.gz", " ".join(events[0]))
        self.assertIn("Co-authored-by: Copilot", " ".join(events[1]))

    def test_unrelated_staged_paths_prevent_checkpoint_commit(self):
        with patch.object(collector.subprocess, "run") as run:
            with patch.object(collector.subprocess, "check_output", return_value="Cargo.toml\n"):
                with self.assertRaisesRegex(ValueError, "unrelated staged"):
                    collector.checkpoint(self.output, {}, [self.row], True)
        self.assertEqual(run.call_count, 1)
        self.assertEqual(run.call_args.args[0][1], "add")

    def test_disabled_commit_does_not_touch_git_index(self):
        with patch.object(collector.subprocess, "run") as run:
            collector.checkpoint(self.output, {}, [self.row], False)
        run.assert_not_called()

    def test_native_cache_build_lock_blocks_competing_snapshot(self):
        target = self.directory / "shared-target"
        with collector.build_lock(target):
            with (target / ".native-region-build.lock").open("a") as competing:
                with self.assertRaises(BlockingIOError):
                    fcntl.flock(competing, fcntl.LOCK_EX | fcntl.LOCK_NB)
        with (target / ".native-region-build.lock").open("a") as competing:
            fcntl.flock(competing, fcntl.LOCK_EX | fcntl.LOCK_NB)

    def test_native_cache_build_lock_is_released_after_interruption(self):
        target = self.directory / "shared-target"
        with self.assertRaises(KeyboardInterrupt):
            with collector.build_lock(target):
                raise KeyboardInterrupt("synthetic build interruption")
        with (target / ".native-region-build.lock").open("a") as competing:
            fcntl.flock(competing, fcntl.LOCK_EX | fcntl.LOCK_NB)


class ResumeAdmissionTests(RegionFixture):
    def setUp(self):
        super().setUp()
        self.output = self.directory / "resume-report"
        self.output.mkdir()
        self.profile_root = self.directory / "profiles"
        self.identity = {
            "stage": "candidate", "production_ref": "a" * 40,
            "production_fingerprint": "b" * 64,
            "source_sha256": {"source.rs": "c" * 64, "generated.rs": "d" * 64},
            "tools": {
                "rustc": {"toolchain_executable_sha256": "e" * 64},
                "rustc_driver": {"sha256": "f" * 64},
            },
            "environment": {"RUSTFLAGS": "-C opt-level=3"},
        }
        self.guard = native.FrozenSource.__new__(native.FrozenSource)
        self.guard.identity = copy.deepcopy(self.identity)
        self.guard.reference = "a" * 40
        self.guard.args = argparse.Namespace(expected_source_fingerprint="b" * 64)
        self.previous = {
            "native_source_identity": copy.deepcopy(self.identity),
            "selected_case_indices": [7], "profile_root": str(self.profile_root),
            "inventory_stdout_sha256": sha(b"retained inventory stdout"),
            "inventory_stderr_sha256": sha(b"retained inventory stderr"),
            "inventory_sha256": sha(b"[]"),
            "inventory_generated_source_sha256": {
                self.relative(self.generated): sha(self.generated.read_bytes())},
        }
        for name, data in (
            ("inventory.stdout", b"retained inventory stdout"),
            ("inventory.stderr", b"retained inventory stderr"),
            ("inventory.json", b"[]"), ("inventory.raw.json", b"[]"),
        ):
            (self.output / name).write_bytes(data)

    def invoke(self):
        (self.output / "provenance.json").write_text(json.dumps(self.previous))
        arguments = [
            "run.py", "--resume", "--case-index", "7", "--output", str(self.output),
            "--profiles", str(self.profile_root), "--target-dir", str(self.directory / "build"),
        ]
        with ExitStack() as stack:
            stack.enter_context(patch.object(sys, "argv", arguments))
            stack.enter_context(patch.object(collector, "configure_stage", return_value="a" * 40))
            stack.enter_context(patch.object(collector, "FrozenSource", return_value=self.guard))
            # Stub the external identity scan, not resume/assert_frozen admission.
            stack.enter_context(patch.object(self.guard, "current", return_value=self.identity))
            stack.enter_context(patch.object(native, "require_committed_source"))
            stack.enter_context(patch.object(
                collector.focused, "tool_fingerprint", return_value=pinned_tools()))
            process = stack.enter_context(patch.object(collector.subprocess, "run"))
            with self.assertRaises((ValueError, RuntimeError)):
                collector.main()
            process.assert_not_called()

    def test_changed_source_is_rejected_before_any_tool_launch(self):
        self.previous["native_source_identity"]["source_sha256"]["source.rs"] = "0" * 64
        self.invoke()

    def test_changed_generated_source_is_rejected_before_any_tool_launch(self):
        self.previous["native_source_identity"]["source_sha256"]["generated.rs"] = "0" * 64
        self.invoke()

    def test_changed_actual_compiler_driver_is_rejected_before_any_tool_launch(self):
        self.previous["native_source_identity"]["tools"]["rustc_driver"]["sha256"] = "0" * 64
        self.invoke()

    def test_changed_actual_compiler_executable_is_rejected_before_any_tool_launch(self):
        self.previous["native_source_identity"]["tools"]["rustc"]["toolchain_executable_sha256"] = "0" * 64
        self.invoke()

    def test_changed_environment_is_rejected_before_any_tool_launch(self):
        self.previous["native_source_identity"]["environment"]["RUSTFLAGS"] = "changed"
        self.invoke()

    def test_changed_stage_is_rejected_before_any_tool_launch(self):
        self.previous["native_source_identity"]["stage"] = "final"
        self.invoke()

    def test_changed_selection_is_rejected_before_any_tool_launch(self):
        self.previous["selected_case_indices"] = [8]
        self.invoke()

    def test_changed_profile_root_is_rejected_before_any_tool_launch(self):
        self.previous["profile_root"] = str(self.directory / "other-profiles")
        self.invoke()

    def test_changed_inventory_stdout_is_rejected_before_any_tool_launch(self):
        (self.output / "inventory.stdout").write_bytes(b"altered")
        self.invoke()

    def test_changed_inventory_stderr_is_rejected_before_any_tool_launch(self):
        (self.output / "inventory.stderr").write_bytes(b"altered")
        self.invoke()

    def test_changed_inventory_input_is_rejected_before_any_tool_launch(self):
        for name in ("inventory.json", "inventory.raw.json"):
            (self.output / name).write_text('[{"input_sha256":"changed"}]')
        self.invoke()


class NativeCertificateTests(RegionFixture):
    def setUp(self):
        super().setUp()
        self.cell = {
            "index": 7, "operation": "captures", "input_sha256": sha(b"abc"),
            "baseline_answer": 2, "reference_answer": 2,
            "reference_status": "parity", "expected": 2,
        }
        observable = {"operation": "captures", "groups": [[0, 3], [1, 2]]}
        signature = sha(json.dumps(
            observable, sort_keys=True, separators=(",", ":")).encode())
        self.certificate = {
            "schema": "regexity-native-parity-v1", "scope": "warm-search",
            **self.cell,
            "baseline_signature_sha256": signature,
            "reference_signature_sha256": signature,
            "timed_pair_applicability": "applicable",
        }
        self.cell["parity_certificate"] = {
            **self.certificate,
            "baseline_observable": copy.deepcopy(observable),
            "reference_observable": copy.deepcopy(observable),
        }

    def record(self, certificate=None, path=None):
        if certificate is None:
            self.cell["parity_certificate"].update(self.certificate)
        certificate = self.certificate if certificate is None else certificate
        path = self.log if path is None else path
        path.write_text("NATIVE_PARITY " + json.dumps(certificate) + "\n")
        return certificate

    def verify_certificate(self):
        return collector.verify_native_parity(self.row, self.cell)

    def test_matching_exact_operation_certificate_is_read_from_physical_log(self):
        self.record()
        self.assertEqual(self.verify_certificate(), [self.certificate])

    def test_count_certificate_is_not_a_proxy_for_other_native_operations(self):
        for operation in ("captures", "captures_read", "set", "push_count", "replace", "split"):
            with self.subTest(operation=operation):
                self.cell["operation"] = operation
                self.certificate["operation"] = "count"
                self.record()
                with self.assertRaises(ValueError):
                    self.verify_certificate()

    def test_every_operation_identity_is_preserved(self):
        for operation in ("count", "find_iter", "captures", "captures_by_name",
                          "captures_read", "replace", "replace_template", "split",
                          "set", "push_count", "io_count"):
            with self.subTest(operation=operation):
                self.cell["operation"] = operation
                self.certificate["operation"] = operation
                self.record()
                self.assertEqual(self.verify_certificate()[0]["operation"], operation)

    def test_cold_constructor_certificate_cannot_certify_warm_search(self):
        self.certificate["scope"] = "cold-constructor"
        self.record()
        with self.assertRaisesRegex(ValueError, "contract differs"):
            self.verify_certificate()

    def test_missing_certificate_does_not_pass_on_matching_scalar_answers(self):
        with self.assertRaisesRegex(ValueError, "lacks.*certificate"):
            self.verify_certificate()

    def test_wrong_case_or_input_hash_or_answer_is_rejected(self):
        for field, value in (
            ("index", 8), ("input_sha256", sha(b"different input")),
            ("baseline_answer", 3), ("reference_answer", 3),
            ("schema", "unrecognized-schema"),
        ):
            with self.subTest(field=field):
                altered = copy.deepcopy(self.certificate)
                altered[field] = value
                self.record(altered)
                with self.assertRaises(ValueError):
                    self.verify_certificate()

    def test_scalar_count_agreement_cannot_hide_different_observable_signatures(self):
        self.certificate["reference_signature_sha256"] = sha(b"different capture groups")
        self.record()
        with self.assertRaisesRegex(ValueError, "observations differ"):
            self.verify_certificate()

    def test_missing_or_malformed_signature_is_rejected(self):
        for value in (None, "", "g" * 64, "A" * 64, "a" * 63):
            with self.subTest(signature=value):
                self.certificate["baseline_signature_sha256"] = value
                self.record()
                with self.assertRaisesRegex(ValueError, "operation signature"):
                    self.verify_certificate()

    def test_source_expected_answer_mismatch_is_rejected(self):
        self.cell["expected"] = 3
        self.certificate["expected"] = 3
        self.record()
        with self.assertRaisesRegex(ValueError, "expected answer"):
            self.verify_certificate()

    def test_compile_and_semantic_failures_are_not_successful_parity(self):
        for status in ("compile-failure", "semantic-mismatch"):
            with self.subTest(status=status):
                self.cell["reference_status"] = status
                self.certificate["reference_status"] = status
                self.record()
                with self.assertRaisesRegex(ValueError, "compilation or semantics failed"):
                    self.verify_certificate()

    def test_explicit_unsupported_semantics_retains_native_certificate_without_pair(self):
        self.cell.update(reference_status="unsupported-semantic", reference_answer=None)
        self.certificate.update(reference_status="unsupported-semantic", reference_answer=None,
                                reference_signature_sha256=None)
        self.record()
        retained = self.verify_certificate()[0]
        self.assertEqual(retained["reference_status"], "unsupported-semantic")
        self.assertIsNone(retained["reference_signature_sha256"])

    def test_certificate_in_retained_oracle_log_is_accepted(self):
        oracle = self.directory / "oracle.log"
        self.record(path=oracle)
        self.row["oracle_logs"] = {self.relative(oracle): sha(oracle.read_bytes())}
        self.assertEqual(self.verify_certificate(), [self.certificate])

    def test_one_correct_certificate_does_not_hide_another_wrong_case(self):
        self.record()
        oracle = self.directory / "oracle.log"
        self.record({**self.certificate, "index": 8}, path=oracle)
        self.row["oracle_logs"] = {self.relative(oracle): sha(oracle.read_bytes())}
        with self.assertRaisesRegex(ValueError, "contract differs"):
            self.verify_certificate()

    def test_changed_observable_payload_cannot_keep_its_old_signature(self):
        self.record()
        self.cell["parity_certificate"]["baseline_observable"]["groups"].reverse()
        with self.assertRaisesRegex(ValueError, "observable signature"):
            self.verify_certificate()

    def test_stream_output_parity_cannot_be_claimed_as_timed_pair(self):
        self.certificate["timed_pair_applicability"] = "not-applicable"
        self.record()
        with self.assertRaisesRegex(ValueError, "semantic intersection"):
            self.verify_certificate()

    def test_top_level_reference_answer_must_match_retained_certificate(self):
        self.record()
        self.cell["reference_answer"] = 3
        with self.assertRaises(ValueError):
            self.verify_certificate()


class CollectorLifecycleTests(RegionFixture):
    def setUp(self):
        super().setUp()
        self.output = self.directory / "collection"
        self.profiles = self.directory / "profiles"
        self.target = self.directory / "build"
        self.generated_directory = self.target / "release/build/fixture/out"
        self.inventory_binary = self.directory / "inventory"
        self.tools = pinned_tools()
        self.guard = native.FrozenSource.__new__(native.FrozenSource)
        self.guard.reference = "a" * 40
        self.guard.args = argparse.Namespace(expected_source_fingerprint="b" * 64)
        self.guard.identity = {
            "stage": "baseline", "production_fingerprint": "b" * 64,
            "tools": self.tools,
        }
        canonical = json.loads(
            (ROOT / "crates/regexity/benches/instruction_baseline.json").read_text())
        canonical_id = next(key for key in canonical["counts"] if key.startswith("features/"))
        observable = {"operation": "captures", "groups": [[0, 3], [1, 2]]}
        signature = sha(json.dumps(observable, sort_keys=True, separators=(",", ":")).encode())
        self.certificate = {
            "schema": "regexity-native-parity-v1", "scope": "warm-search",
            "index": 7, "operation": "captures", "input_sha256": sha(b"abc"),
            "baseline_answer": 2, "reference_answer": 2, "expected": 2,
            "reference_status": "parity", "baseline_signature_sha256": signature,
            "reference_signature_sha256": signature, "timed_pair_applicability": "applicable",
        }
        self.cell = {
            "index": 7, "canonical_id": canonical_id, "operation": "captures",
            "input_sha256": sha(b"abc"), "input_bytes": 3, "corpus": "fixture",
            "flags": "", "reps": 1, "expected": 2, "baseline_answer": 2,
            "reference_answer": 2, "baseline_status": "parity", "reference_status": "parity",
            "input_recipe": {"kind": "text", "text": "abc"},
            "parity_certificate": {
                **self.certificate, "baseline_observable": observable,
                "reference_observable": observable,
            },
        }
        self.build_count = 0
        self.executions = []
        self.commit_count = 0
        self.interrupt_second = False
        self.zero_ir = False
        self.export_failure = False
        self.source_hashes = collector.sources()

    def external_run(self, invocation, **kwargs):
        if invocation[:2] == ["git", "commit"]:
            self.commit_count += 1
        elif invocation[:2] == ["git", "add"]:
            pass
        elif invocation[0] == str(self.inventory_binary):
            kwargs["stdout"].write(json.dumps([self.cell]))
            kwargs["stderr"].write("retained inventory diagnostics\n")
        elif invocation[:2] == ["cargo", "build"]:
            if not self.generated_directory.exists():
                generate_to(self.generated_directory)
            kwargs["stderr"].write("retained synthetic inventory build diagnostics\n")
            return subprocess.CompletedProcess(invocation, 0, stdout="\n".join((
                json.dumps({
                    "reason": "build-script-executed",
                    "package_id": "path+file:///fixture#regexity-features-warmed@0.0.0",
                    "out_dir": str(self.generated_directory),
                }),
                json.dumps({
                    "reason": "compiler-artifact", "target": {"name": "inventory"},
                    "executable": str(self.inventory_binary),
                }),
            )))
        elif invocation[:2] == ["cargo", "bench"]:
            self.build_count += 1
            return subprocess.CompletedProcess(invocation, 0, stdout="\n".join((
                json.dumps({
                    "reason": "build-script-executed",
                    "package_id": "path+file:///fixture#regexity-features-warmed@0.0.0",
                    "out_dir": str(self.generated_directory),
                }),
                json.dumps({
                    "reason": "compiler-artifact", "target": {"name": "features_warmed"},
                    "executable": str(self.binary),
                }),
            )))
        elif invocation[0] == sys.executable and invocation[1].endswith("/generate.py"):
            generate_to(Path(invocation[2]))
        elif invocation[0] == sys.executable:
            if self.export_failure:
                raise subprocess.CalledProcessError(7, invocation)
            exported = json.loads((self.output / "inventory.json").read_text())
            exported[0]["input_recipe"] = {"kind": "exported-fixture"}
            (self.output / "inventory.json").write_text(json.dumps(exported))
        else:
            if self.executions:
                retained = json.loads((self.output / "provenance.json").read_text())
                self.assertEqual(len(retained["regions"]), 1)
                region = retained["regions"][0]
                archive = ROOT / region["durable_raw_archive"]["path"]
                self.assertTrue(archive.is_file())
                self.assertEqual(sha(archive.read_bytes()), region["durable_raw_archive"]["sha256"])
                self.assertGreaterEqual(self.commit_count, 2)
                if self.interrupt_second:
                    raise KeyboardInterrupt("synthetic interruption before second long tool")
            self.executions.append(list(invocation))
            kwargs["stdout"].write("NATIVE_PARITY " + json.dumps(self.certificate) + "\n")
            home = Path(invocation[invocation.index("--home") + 1])
            home.mkdir(parents=True)
            instructions = 0 if self.zero_ir else 19
            (home / "callgrind.out").write_text(
                f"cmd: {invocation[0]} --bench\nevents: Ir\nsummary: {instructions}\n")
        return subprocess.CompletedProcess(invocation, 0)

    def external_output(self, invocation, **kwargs):
        if invocation[:2] == ["git", "ls-files"]:
            return ""
        if invocation[:2] == ["valgrind", "--version"]:
            return "valgrind-3.26.0\n"
        if invocation[:2] == ["gungraun-runner", "--version"]:
            return "gungraun-runner 0.19.4\n"
        if invocation[:3] == ["git", "diff", "--cached"]:
            return self.relative(self.output / "provenance.json") + "\n"
        raise AssertionError(f"unexpected external query: {invocation}")

    def external_command(self, invocation):
        if invocation[:2] == ["git", "ls-files"]:
            return "\n".join(self.source_hashes)
        if invocation[:2] == ["git", "diff"]:
            return ""
        return "synthetic-command-identity"

    def invoke(self, *extra):
        arguments = [
            "run.py", "--case-index", "7", "--output", str(self.output),
            "--profiles", str(self.profiles), "--target-dir", str(self.target),
            "--commit-checkpoints", *extra,
        ]
        with ExitStack() as stack:
            stack.enter_context(patch.object(sys, "argv", arguments))
            stack.enter_context(patch.object(collector, "configure_stage", return_value="a" * 40))
            stack.enter_context(patch.object(collector, "FrozenSource", return_value=self.guard))
            stack.enter_context(patch.object(
                self.guard, "current", return_value=copy.deepcopy(self.guard.identity)))
            stack.enter_context(patch.object(native, "require_committed_source"))
            stack.enter_context(patch.object(collector, "command", side_effect=self.external_command))
            stack.enter_context(patch.object(
                collector.focused, "tool_fingerprint", return_value=self.tools))
            stack.enter_context(patch.object(
                collector.subprocess, "run", side_effect=self.external_run))
            stack.enter_context(patch.object(
                collector.subprocess, "check_output", side_effect=self.external_output))
            stack.enter_context(redirect_stdout(io.StringIO()))
            collector.main()

    def test_each_completed_region_is_archived_and_committed_before_next_tool(self):
        self.interrupt_second = True
        with self.assertRaises(KeyboardInterrupt):
            self.invoke()
        retained = json.loads((self.output / "provenance.json").read_text())
        self.assertEqual(len(retained["regions"]), 1)
        self.assertFalse(retained["campaign_complete"])
        self.assertFalse((self.output / "measurements.json").exists())

    def test_positive_subset_preserves_operation_and_cannot_claim_full_or_cold_completion(self):
        self.invoke()
        provenance = json.loads((self.output / "provenance.json").read_text())
        results = json.loads((self.output / "measurements.json").read_text())
        self.assertFalse(provenance["selection_complete"])
        self.assertFalse(provenance["campaign_complete"])
        self.assertEqual(provenance["totals"]["cold_cells_measured"], 0)
        self.assertEqual(provenance["totals"]["paired_positive_ir"], 1)
        self.assertEqual(results["cells"][0]["operation"], "captures")
        self.assertEqual(len(provenance["regions"]), 2)
        self.assertIn("parity_certificate", results["cells"][0])

    def test_zero_ir_failure_keeps_raw_archive_and_failure_checkpoint(self):
        self.zero_ir = True
        with self.assertRaisesRegex(ValueError, "strictly positive"):
            self.invoke()
        provenance = json.loads((self.output / "provenance.json").read_text())
        region = provenance["regions"][0]
        self.assertIn("validation_error", region)
        self.assertTrue((ROOT / region["durable_raw_archive"]["path"]).is_file())
        self.assertFalse(provenance["campaign_complete"])
        self.assertFalse((self.output / "measurements.json").exists())

    def test_export_failure_does_not_publish_completed_measurements(self):
        self.export_failure = True
        with self.assertRaises(subprocess.CalledProcessError):
            self.invoke()
        provenance = json.loads((self.output / "provenance.json").read_text())
        self.assertEqual(len(provenance["regions"]), 2)
        self.assertFalse(provenance["campaign_complete"])
        self.assertFalse((self.output / "measurements.json").exists())

    def test_reuse_compiled_rechecks_real_elf_and_skips_only_cargo_build(self):
        self.invoke()
        self.assertEqual(self.build_count, 1)
        self.output = self.directory / "second-collection"
        self.profiles = self.directory / "second-profiles"
        self.executions.clear()
        self.invoke("--reuse-compiled")
        self.assertEqual(self.build_count, 1)
        self.assertEqual(len(self.executions), 2)

    def test_reuse_compiled_rejects_tampered_cached_elf_before_execution(self):
        self.invoke()
        provenance = json.loads((self.output / "provenance.json").read_text())
        binary = Path(provenance["artifact"]["path"])
        binary.chmod(0o755)
        binary.write_bytes(b"cache substitution")
        binary.chmod(0o555)
        self.output = self.directory / "second-collection"
        self.profiles = self.directory / "second-profiles"
        self.executions.clear()
        with self.assertRaisesRegex(RuntimeError, "executable changed"):
            self.invoke("--reuse-compiled")
        self.assertEqual(self.build_count, 1)
        self.assertEqual(self.executions, [])

    def test_resume_revalidates_completed_regions_without_repeating_tools(self):
        self.invoke()
        self.executions.clear()
        self.invoke("--resume")
        self.assertEqual(self.executions, [])
        self.assertEqual(self.build_count, 1)

    def test_resume_restores_missing_profiles_and_logs_from_durable_archive(self):
        self.invoke()
        provenance = json.loads((self.output / "provenance.json").read_text())
        raw_paths = []
        for region in provenance["regions"]:
            raw_paths.append(ROOT / region["log"])
            raw_paths.extend(ROOT / row["path"] for row in region["attestation"]["profiles"])
        for path in raw_paths:
            path.unlink()
        self.executions.clear()
        self.invoke("--resume")
        self.assertEqual(self.executions, [])
        self.assertTrue(all(path.is_file() for path in raw_paths))

    def test_resume_rejects_duplicate_completed_regions(self):
        self.invoke()
        path = self.output / "provenance.json"
        provenance = json.loads(path.read_text())
        provenance["regions"].append(copy.deepcopy(provenance["regions"][0]))
        path.write_text(json.dumps(provenance))
        self.executions.clear()
        with self.assertRaisesRegex(ValueError, "duplicate native region"):
            self.invoke("--resume")
        self.assertEqual(self.executions, [])

    def test_resume_rejects_foreign_case_even_with_other_valid_receipts(self):
        self.invoke()
        path = self.output / "provenance.json"
        provenance = json.loads(path.read_text())
        provenance["regions"][0]["index"] = 8
        path.write_text(json.dumps(provenance))
        self.executions.clear()
        with self.assertRaisesRegex(ValueError, "outside the selected"):
            self.invoke("--resume")
        self.assertEqual(self.executions, [])

    def test_reused_elf_still_must_prove_exact_semantic_case_list(self):
        self.invoke()
        self.output = self.directory / "second-collection"
        self.profiles = self.directory / "second-profiles"
        self.executions.clear()
        self.certificate["index"] = 8
        with self.assertRaisesRegex(ValueError, "contract differs"):
            self.invoke("--reuse-compiled")
        self.assertEqual(self.build_count, 1)
        provenance = json.loads((self.output / "provenance.json").read_text())
        self.assertIn("validation_error", provenance["regions"][0])
        self.assertFalse((self.output / "measurements.json").exists())

    def test_reuse_compiled_rejects_consistently_rewritten_cache_identity(self):
        self.invoke()
        provenance = json.loads((self.output / "provenance.json").read_text())
        original = provenance["artifact"]
        sidecar = Path(original["path"]).parent / "artifact.json"
        receipt = sidecar.parent.parent / "receipt.json"
        for field in ("source", "environment", "driver", "tools"):
            with self.subTest(field=field):
                altered = copy.deepcopy(original)
                if field == "source":
                    altered["identity"]["source_sha256"]["build.rs"] = "0" * 64
                elif field == "environment":
                    altered["identity"]["environment"]["RUSTFLAGS"] = "-C opt-level=0"
                elif field == "driver":
                    altered["identity"]["native_source_identity"]["tools"] = {
                        "rustc_driver": {"sha256": "0" * 64}}
                else:
                    altered["tools"] = {"rustc_driver": {"sha256": "0" * 64}}
                sidecar.chmod(0o644)
                sidecar.write_text(json.dumps(altered))
                sidecar.chmod(0o444)
                receipt.write_text(json.dumps(altered))
                self.output = self.directory / f"rejected-{field}-collection"
                self.profiles = self.directory / f"rejected-{field}-profiles"
                self.executions.clear()
                with self.assertRaisesRegex(ValueError, "source/tool/environment identity differs"):
                    self.invoke("--reuse-compiled")
                self.assertEqual(self.executions, [])
                self.assertEqual(self.build_count, 1)

    def test_reuse_compiled_rejects_tampered_generated_recipe_before_execution(self):
        self.invoke()
        generated = self.generated_directory / "benches.rs"
        generated.write_bytes(generated.read_bytes() + b"\n// changed case selection\n")
        self.output = self.directory / "second-collection"
        self.profiles = self.directory / "second-profiles"
        self.executions.clear()
        with self.assertRaisesRegex(ValueError, "deterministic generation|generated source"):
            self.invoke("--reuse-compiled")
        self.assertEqual(self.executions, [])
        self.assertEqual(self.build_count, 1)

    def test_resume_rejects_changed_generated_recipe_before_any_region(self):
        self.invoke()
        generated = self.generated_directory / "metadata.rs"
        generated.write_bytes(b"// substituted operation metadata\n")
        self.executions.clear()
        with self.assertRaisesRegex(ValueError, "generated source"):
            self.invoke("--resume")
        self.assertEqual(self.executions, [])


class NativeToolPinTests(unittest.TestCase):
    def test_exact_published_tool_resources_are_accepted(self):
        collector.verify_tool_pins(pinned_tools())

    def test_changed_actual_driver_compiler_or_profiler_is_rejected(self):
        for name in ("cargo", "rustc", "rustc_driver", "valgrind", "gungraun-runner"):
            with self.subTest(tool=name):
                tools = pinned_tools()
                tools[name]["sha256"] = "0" * 64
                with self.assertRaisesRegex(ValueError, "pinned resource"):
                    collector.verify_tool_pins(tools)

    def test_changed_callgrind_engine_or_preload_is_rejected(self):
        tools = pinned_tools()
        for path in tools["callgrind"]:
            with self.subTest(engine=Path(path).name):
                altered = copy.deepcopy(tools)
                altered["callgrind"][path] = "0" * 64
                with self.assertRaisesRegex(ValueError, "engine/preload"):
                    collector.verify_tool_pins(altered)

    def test_different_runner_override_is_rejected(self):
        tools = pinned_tools()
        tools["runner_override"] = {"sha256": "0" * 64}
        with self.assertRaisesRegex(ValueError, "runner override"):
            collector.verify_tool_pins(tools)

    def test_missing_pinned_engine_cannot_pass_on_other_matching_tools(self):
        tools = pinned_tools()
        tools["callgrind"].pop(next(iter(tools["callgrind"])))
        with self.assertRaisesRegex(ValueError, "engine/preload"):
            collector.verify_tool_pins(tools)


class GeneratedSourceTests(RegionFixture):
    def test_nonempty_retained_generated_source_map_is_required(self):
        with self.assertRaisesRegex(ValueError, "lacks retained generated-source"):
            collector.verify_generated_sources({})

    def test_missing_generated_source_is_rejected(self):
        records = {self.relative(self.generated): sha(self.generated.read_bytes())}
        self.generated.unlink()
        with self.assertRaises(FileNotFoundError):
            collector.verify_generated_sources(records)

    def test_generated_source_outside_target_is_rejected_before_reading(self):
        with self.assertRaisesRegex(ValueError, "escaped"):
            collector.verify_generated_sources({"Cargo.toml": "0" * 64})

    def test_missing_or_ambiguous_build_script_directory_is_rejected(self):
        messages = [{
            "reason": "build-script-executed",
            "package_id": "regexity-features-warmed",
            "out_dir": str(self.directory / suffix),
        } for suffix in ("first", "second")]
        for records in ([], messages):
            with self.subTest(records=records):
                with self.assertRaisesRegex(ValueError, "unique generated recipe directory"):
                    collector.generated_sources(records, self.directory, {})

    def test_build_script_output_cannot_escape_selected_target(self):
        messages = [{
            "reason": "build-script-executed",
            "package_id": "regexity-features-warmed",
            "out_dir": str(ROOT / "tools"),
        }]
        with self.assertRaisesRegex(ValueError, "escapes the target"):
            collector.generated_sources(messages, self.directory, {})


if __name__ == "__main__":
    unittest.main()
