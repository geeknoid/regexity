"""Bounded batch/cache/archive contracts; all counters and executables are synthetic."""

import io
import sys
import tarfile
import unittest
from unittest.mock import patch

import test_native_provenance as provenance
import corpus_batch_measure as corpus

REAL_COMPARISON_INVENTORY = corpus.expression_comparability.inventory


class BatchFixture(unittest.TestCase):
    def setUp(self):
        self.fixture = provenance.CorpusCollectorTests(
            "test_candidate_positive_preserves_baseline_and_attests_both_regions"
        )
        self.fixture.setUp()
        self.addCleanup(self.fixture.doCleanups)
        self.args = self.fixture.args
        self.args.reuse_compiled_batches = True
        self.args.expression_start = None
        self.args.expression_end = None
        self.args.durable_profiles = None
        self.args.commit_checkpoints = False
        self.enterContext(patch.dict(corpus.os.environ, {"RUSTFLAGS": "-C opt-level=3"}))
        self.write_contracts(3)

    def write_contracts(self, count):
        fixture = self.fixture
        fixture.json("expressions.json", [{"expression": f"{chr(97 + index)}+"}
                                          for index in range(count)])
        manifest = corpus.load(fixture.manifest)
        manifest["cells"] = [
            dict(fixture.cell, id=f"corpus_losses/{index}/tiny/count",
                 expression_index=index, pattern=f"{chr(97 + index)}+",
                 pattern_sha256=corpus.sha(f"{chr(97 + index)}+".encode()))
            for index in range(count)
        ]
        corpus.save(fixture.manifest, manifest)
        fixture.json("cargo/out/cases.json", [
            {"index": index, "status": "compiled"} for index in range(count)
        ])

    def collect(self):
        return self.fixture.collect()

    def caches(self):
        return sorted(self.args.target_dir.glob(".corpus-artifacts/*/artifact.json"))

    def builds(self):
        return [call for call in self.fixture.invocations if call[0] == "cargo"]

    def fresh_report(self):
        self.args.output.unlink()
        self.args.resume_from = None


class BoundedBatchTests(BatchFixture):
    def test_range_is_half_open_and_preserves_original_expression_indexes(self):
        self.args.expression_start, self.args.expression_end = 1, 3
        report = self.collect()
        self.assertEqual([cell["expression_index"] for cell in report["cells"]], [1, 2])
        self.assertEqual(report["expression_range"], [1, 3])
        self.assertEqual(report["summary"], {"measured": 2})
        self.assertEqual(corpus.load(self.caches()[0])["identity"]["indexes"], [1, 2])

    def test_explicit_indexes_intersect_range_instead_of_replacing_it(self):
        self.args.expression_start, self.args.expression_end = 1, 3
        self.args.expression_index = [0, 2]
        self.assertEqual([cell["expression_index"] for cell in self.collect()["cells"]], [2])

    def test_empty_range_selection_fails_without_any_build_or_profiles(self):
        self.args.expression_start, self.args.expression_end = 4, 5
        with self.assertRaisesRegex(ValueError, "no native source contracts"):
            self.collect()
        self.assertEqual(self.fixture.invocations, [])

    def test_same_output_resume_rejects_changed_range_even_when_cells_are_unchanged(self):
        self.args.expression_start, self.args.expression_end = 0, 3
        self.collect()
        self.fixture.invocations.clear()
        self.args.expression_end = 4
        with self.assertRaisesRegex(ValueError, "resume expression range"):
            self.collect()
        self.assertEqual(self.fixture.invocations, [])

    def test_invalid_cli_ranges_fail_before_collector(self):
        for extra in (
            ["--expression-start", "-1"],
            ["--expression-end", "0"],
            ["--expression-start", "2", "--expression-end", "2"],
            ["--expression-start", "3", "--expression-end", "2"],
        ):
            arguments = [
                "corpus_batch_measure.py", "--output", str(self.args.output),
                "--manifest", str(self.fixture.manifest),
                "--work", str(self.args.work), "--target-dir", str(self.args.target_dir),
                "--shard-index", "0", *extra,
            ]
            with self.subTest(extra=extra), patch.object(sys, "argv", arguments), patch.object(
                corpus, "collect"
            ) as collect, patch("sys.stderr", new_callable=io.StringIO):
                with self.assertRaises(SystemExit):
                    corpus.main()
                collect.assert_not_called()

    def test_explicit_compile_census_cli_preserves_the_selected_path(self):
        census = self.fixture.directory / "fresh-census.json"
        arguments = [
            "corpus_batch_measure.py", "--output", str(self.args.output),
            "--manifest", str(self.fixture.manifest),
            "--work", str(self.args.work), "--target-dir", str(self.args.target_dir),
            "--shard-index", "0", "--compile-census", str(census),
        ]
        with patch.object(sys, "argv", arguments), patch.object(corpus, "collect") as collect:
            corpus.main()
        self.assertEqual(collect.call_args.args[0].compile_census, census)


class CompileCensusSelectionTests(BatchFixture):
    def setUp(self):
        super().setUp()
        self.comparison = corpus.expression_comparability
        self.historical_digest = corpus.sha(self.comparison.ACTUAL.read_bytes())
        self.args.compile_census = self.fixture.directory / "fresh-census.json"
        self.source = self.fixture.write("crates/fixture/src/lib.rs", self.fixture.production)
        expressions = corpus.load(self.fixture.directory / "expressions.json")
        self.census = {
            "corpus": {
                "path": "expressions.json",
                "sha256": corpus.sha((self.fixture.directory / "expressions.json").read_bytes()),
            },
            "sources": [{
                "path": "crates/fixture/src/lib.rs", "sha256": corpus.sha(self.fixture.production),
            }],
            "expressions": [{
                "index": index, "pattern_sha256": corpus.sha(row["expression"].encode()),
                "reference": {"status": "accepted"}, "regexity": {"status": "accepted"},
            } for index, row in enumerate(expressions)],
        }
        corpus.save(self.args.compile_census, self.census)
        self.enterContext(patch.object(self.comparison, "ROOT", self.fixture.directory))
        self.enterContext(patch.object(
            self.comparison, "syntax_inventory", return_value=(expressions, {}),
        ))
        self.enterContext(patch.object(
            self.comparison, "inventory", side_effect=REAL_COMPARISON_INVENTORY,
        ))

    def test_fresh_source_bound_census_is_used_without_rewriting_historical_evidence(self):
        report = self.collect()
        self.assertEqual(report["comparison_census_source"], {
            "path": "fresh-census.json", "sha256": corpus.sha(self.args.compile_census.read_bytes()),
        })
        self.assertEqual(report["summary"], {"measured": 3})
        self.assertEqual(report["driver_sha256"]["fresh-census.json"],
                         report["comparison_census_source"]["sha256"])
        self.assertEqual(corpus.sha(self.comparison.ACTUAL.read_bytes()), self.historical_digest)
        self.assertEqual(corpus.load(self.args.compile_census), self.census)

    def test_missing_explicit_census_does_not_fall_back_to_historical_inventory(self):
        self.args.compile_census.unlink()
        with self.assertRaisesRegex(ValueError, "existing file inside checkout"):
            self.collect()
        self.assertEqual(self.fixture.invocations, [])
        self.assertFalse(self.args.output.exists())

    def test_census_outside_selected_checkout_is_rejected_before_build(self):
        self.args.compile_census = provenance.ROOT / "expressions.json"
        with self.assertRaisesRegex(ValueError, "existing file inside checkout"):
            self.collect()
        self.assertEqual(self.fixture.invocations, [])


    def test_explicit_stale_source_census_is_not_relaxed_by_override(self):
        self.census["sources"][0]["sha256"] = "0" * 64
        corpus.save(self.args.compile_census, self.census)
        with self.assertRaisesRegex(ValueError, "actual compile census source changed"):
            self.collect()
        self.assertEqual(self.fixture.invocations, [])
        self.assertFalse(self.args.output.exists())

    def test_explicit_census_still_requires_exact_expression_source_identity(self):
        self.census["corpus"]["sha256"] = "0" * 64
        corpus.save(self.args.compile_census, self.census)
        with self.assertRaisesRegex(ValueError, "compile census corpus identity differs"):
            self.collect()
        self.assertEqual(self.fixture.invocations, [])


class ChildInvocationTests(BatchFixture):
    def test_collector_certificate_records_actual_command_environment_and_child_evidence(self):
        calls = []

        def capture(command, directory, timeout, environment):
            if command[0] != "cargo":
                calls.append((list(command), directory, dict(environment)))
            return self.fixture.invoke(command, directory, timeout, environment)

        with patch.object(corpus, "invoke", side_effect=capture):
            report = self.collect()
        self.assertEqual(len(calls), len(report["cells"]))
        for cell, call in zip(report["cells"], calls, strict=True):
            command, directory, environment = call
            certificate = corpus.load(self.fixture.directory / cell["runtime_invocation"]["path"])
            self.assertEqual(certificate["command"], command)
            self.assertEqual(certificate["environment"], corpus.focused.frozen_environment(environment))
            self.assertEqual(certificate["environment"]["CORPUS_CASE"], str(cell["expression_index"]))
            self.assertEqual(certificate["environment"]["CORPUS_INDEXES"], "0,1,2")
            self.assertEqual(certificate["oracle_log_sha256"],
                             corpus.sha((directory / "driver.log").read_bytes()))
            self.assertEqual(certificate["contract"]["id"], cell["id"])

    def test_collection_rejects_wrong_engine_command_before_recording_measured_counters(self):
        original = self.fixture.invoke

        def substituted(invocation, directory, timeout, environment):
            code = original(invocation, directory, timeout, environment)
            if invocation[0] != "cargo":
                profile = directory / "gungraun/regexity/callgrind.out"
                profile.write_bytes(profile.read_bytes().replace(
                    b"--gungraun-run 00000 00000 00000", b"--gungraun-run 00000 00001 00000",
                ))
            return code

        with patch.object(corpus, "invoke", side_effect=substituted):
            report = self.collect()
        self.assertEqual(report["summary"], {"collection_failure": 3})
        for cell in report["cells"]:
            self.assertIsNone(cell.get("family_candidate_regexity_ir"))
            self.assertNotIn("durable_raw_archive", cell)

    def test_collection_rejects_successful_exit_with_only_one_child_oracle(self):
        original = self.fixture.invoke

        def truncated(invocation, directory, timeout, environment):
            code = original(invocation, directory, timeout, environment)
            if invocation[0] != "cargo":
                log = directory / "driver.log"
                log.write_bytes(log.read_bytes().split(b"corpus::corpus::reference\n")[0])
            return code

        with patch.object(corpus, "invoke", side_effect=truncated):
            report = self.collect()
        self.assertEqual(report["summary"], {"collection_failure": 3})
        for cell in report["cells"]:
            self.assertIsNone(cell.get("family_candidate_regexity_ir"))
            self.assertNotEqual(cell.get("family_candidate_status"), "measured")

    def test_resume_rejects_rehashed_certificate_when_second_child_oracle_is_missing(self):
        report = self.collect()
        cell = report["cells"][0]
        path = self.fixture.directory / cell["runtime_invocation"]["path"]
        certificate = corpus.load(path)
        log = path.parent / "driver.log"
        log.write_bytes(log.read_bytes().split(b"corpus::corpus::reference\n")[0])
        certificate["oracle_log_sha256"] = corpus.sha(log.read_bytes())
        corpus.save(path, certificate)
        cell["runtime_invocation"]["sha256"] = corpus.sha(path.read_bytes())
        corpus.save(self.args.output, report)
        self.fixture.invocations.clear()
        with self.assertRaisesRegex(ValueError, "oracle|child"):
            self.collect()
        self.assertEqual(self.fixture.invocations, [])

class BatchCacheTests(BatchFixture):
    def test_evidence_head_and_production_ref_labels_do_not_invalidate_identical_source_cache(self):
        first = self.collect()
        first_binary = first["cells"][0]["measured_executable"]
        self.fresh_report()
        self.fixture.reference = "c" * 40
        self.args.production_ref = self.fixture.reference
        second = self.collect()
        self.assertEqual(second["cells"][0]["measured_executable"], first_binary)
        self.assertEqual(second["production_ref"], self.fixture.reference)
        self.assertEqual(len(self.builds()), 1)
        self.assertEqual(len(self.caches()), 1)
        self.assertNotEqual(first["cells"][0]["measured_profile_directory"],
                            second["cells"][0]["measured_profile_directory"])

    def test_cache_is_private_and_contains_readonly_elf_and_metadata(self):
        self.collect()
        path = self.caches()[0]
        self.assertEqual(path.parent.stat().st_mode & 0o777, 0o700)
        self.assertEqual(path.stat().st_mode & 0o777, 0o444)
        self.assertEqual((path.parent / "corpus").stat().st_mode & 0o777, 0o555)
        record = corpus.load(path)
        self.assertEqual(record["sha256"], corpus.sha((path.parent / "corpus").read_bytes()))
        self.assertEqual(record["identity"]["indexes"], [0, 1, 2])
        self.assertNotIn("controller_commit", record["identity"])
        self.assertNotIn("production_ref", record["identity"])

    def test_new_source_identity_builds_a_distinct_cache_instead_of_reusing_old_elf(self):
        self.collect()
        self.fresh_report()
        self.fixture.source_hashes["tools/corpus-instructions/build.rs"] = "d" * 64
        self.collect()
        self.assertEqual((len(self.builds()), len(self.caches())), (2, 2))

    def test_changed_production_bytes_cannot_reuse_previously_compiled_source(self):
        first = self.collect()
        self.fresh_report()
        self.fixture.production = b"changed synthetic production"
        self.fixture.source_hashes = {
            "crates/fixture/src/lib.rs": corpus.sha(self.fixture.production)
        }
        self.args.expected_source_fingerprint = corpus.production_fingerprint(
            self.fixture.source_hashes
        )
        with patch.object(corpus.subprocess, "check_output",
                          return_value=self.fixture.production):
            second = self.collect()
        self.assertNotEqual(first["production_fingerprint"], second["production_fingerprint"])
        self.assertNotEqual(first["cells"][0]["measured_executable"],
                            second["cells"][0]["measured_executable"])
        self.assertEqual((len(self.builds()), len(self.caches())), (2, 2))

    def test_new_tool_identity_builds_a_distinct_cache(self):
        self.collect()
        self.fresh_report()
        with patch.object(corpus.focused, "tool_fingerprint",
                          return_value={"synthetic-tool": {"sha256": "e" * 64}}):
            self.collect()
        self.assertEqual((len(self.builds()), len(self.caches())), (2, 2))

    def test_new_compile_environment_builds_a_distinct_cache(self):
        self.collect()
        self.fresh_report()
        with patch.dict(corpus.os.environ, {"RUSTFLAGS": "-C opt-level=0"}):
            self.collect()
        self.assertEqual((len(self.builds()), len(self.caches())), (2, 2))

    def test_new_expression_indexes_build_a_distinct_cache(self):
        self.collect()
        self.fresh_report()
        self.args.expression_index = [1]
        report = self.collect()
        self.assertEqual([cell["expression_index"] for cell in report["cells"]], [1])
        self.assertEqual((len(self.builds()), len(self.caches())), (2, 2))

    def test_tampered_cache_identity_is_rejected_without_build_or_measurement(self):
        self.collect()
        self.fresh_report()
        self.fixture.invocations.clear()
        path = self.caches()[0]
        record = corpus.load(path)
        record["identity"]["indexes"] = [99]
        corpus.save(path, record)
        with self.assertRaisesRegex(ValueError, "source/tool/environment/recipe"):
            self.collect()
        self.assertEqual(self.fixture.invocations, [])

    def test_tampered_cache_elf_is_rejected_before_measurement(self):
        self.collect()
        self.fresh_report()
        self.fixture.invocations.clear()
        binary = self.caches()[0].parent / "corpus"
        binary.chmod(0o755)
        binary.write_bytes(b"\x7fELF changed")
        binary.chmod(0o555)
        with self.assertRaisesRegex(ValueError, "private native executable identity"):
            self.collect()
        self.assertEqual(self.fixture.invocations, [])

    def test_cache_elf_permissions_and_private_directory_remain_guarded_on_reuse(self):
        self.collect()
        binary = self.caches()[0].parent / "corpus"
        for mode, parent_mode in ((0o755, 0o700), (0o555, 0o755)):
            with self.subTest(mode=mode, parent_mode=parent_mode):
                self.fresh_report()
                self.fixture.invocations.clear()
                binary.chmod(mode)
                binary.parent.chmod(parent_mode)
                with self.assertRaisesRegex(ValueError, "private native executable identity"):
                    self.collect()
                self.assertEqual(self.fixture.invocations, [])

    def test_cache_symlink_elf_is_rejected_even_when_target_has_identical_bytes(self):
        self.collect()
        self.fresh_report()
        self.fixture.invocations.clear()
        binary = self.caches()[0].parent / "corpus"
        other = self.fixture.write("other-elf", binary.read_bytes())
        other.chmod(0o555)
        binary.unlink()
        binary.symlink_to(other)
        with self.assertRaisesRegex(ValueError, "private native executable identity"):
            self.collect()
        self.assertEqual(self.fixture.invocations, [])

    def test_tampered_generated_batch_source_is_rejected_before_any_measurement(self):
        self.collect()
        self.fresh_report()
        self.fixture.invocations.clear()
        generated = self.caches()[0].parent / "generated.rs"
        generated.write_bytes(b"tampered generated source")
        with self.assertRaisesRegex(ValueError, "generated batch source"):
            self.collect()
        self.assertEqual(self.fixture.invocations, [])

    def test_tools_changing_during_reuse_are_not_admitted_as_measurement(self):
        self.collect()
        self.fresh_report()
        self.fixture.invocations.clear()
        tool_identity = {"synthetic-tool": {"sha256": "b" * 64}}
        with patch.object(corpus.focused, "tool_fingerprint",
                          side_effect=[tool_identity, tool_identity, {"changed": True}]):
            with self.assertRaisesRegex(RuntimeError, "measurement tools changed"):
                self.collect()
        self.assertEqual(self.fixture.invocations, [])


class DurableArchiveTests(BatchFixture):
    def setUp(self):
        super().setUp()
        self.args.durable_profiles = self.fixture.directory / "durable"

    def test_archive_contains_exact_raw_pair_haystack_and_parity_log(self):
        report = self.collect()
        for cell in report["cells"]:
            record = cell["durable_raw_archive"]
            path = self.fixture.directory / record["path"]
            self.assertEqual(record["sha256"], corpus.sha(path.read_bytes()))
            self.assertEqual(record["elf_sha256"], cell["executable_sha256"])
            self.assertEqual(len(record["members"]), 6)
            self.assertEqual(record["runtime_invocation_sha256"],
                             cell["runtime_invocation"]["sha256"])
            with tarfile.open(path, "r:gz") as archive:
                self.assertEqual(set(archive.getnames()), set(record["members"]))
                for member in archive:
                    self.assertTrue(member.isfile())
                    self.assertEqual(archive.extractfile(member).read(),
                                     (self.fixture.directory / member.name).read_bytes())

    def transition_from_archived_baseline(self, stage):
        self.args.stage = "baseline"
        self.fixture.reference = corpus.PIN
        self.args.production_ref = corpus.PIN
        manifest = corpus.load(self.fixture.manifest)
        for cell in manifest["cells"]:
            cell.update(status="unmeasured", parity="not_run")
        corpus.save(self.fixture.manifest, manifest)
        baseline = self.collect()
        corpus.save(self.fixture.manifest, baseline)
        self.fresh_report()
        self.args.stage = stage
        self.args.durable_profiles = self.fixture.directory / f"{stage}-durable"
        if stage == "final":
            self.args.approved_combined_source_ref = corpus.PIN
        result = self.collect()
        for old, new in zip(baseline["cells"], result["cells"], strict=True):
            self.assertEqual(new["status"], "measured")
            self.assertEqual(new["baseline_durable_raw_archive"], old["durable_raw_archive"])
            archive = new["durable_raw_archive"]
            self.assertNotEqual(archive["path"], old["durable_raw_archive"]["path"])
            self.assertTrue((self.fixture.directory / archive["path"]).is_file())
            prefix = "family_candidate_" if stage == "candidate" else "final_"
            self.assertTrue(set(value["profile"] for value in new[prefix + "raw_profiles"].values())
                            .issubset(archive["members"]))
            self.assertTrue(set(value["profile"] for value in old["raw_profiles"].values())
                            .isdisjoint(archive["members"]))

    def test_archived_baseline_transitions_to_fresh_candidate_archive(self):
        self.transition_from_archived_baseline("candidate")

    def test_archived_baseline_transitions_to_fresh_final_archive(self):
        self.transition_from_archived_baseline("final")

    def test_repeated_resume_is_idempotent_without_rearchiving_or_profiling(self):
        first = self.collect()
        hashes = [cell["durable_raw_archive"]["sha256"] for cell in first["cells"]]
        self.fixture.invocations.clear()
        with patch.object(corpus.tarfile, "open") as archive:
            second = self.collect()
            archive.assert_not_called()
        self.assertEqual(self.fixture.invocations, [])
        self.assertEqual([cell["durable_raw_archive"]["sha256"] for cell in second["cells"]], hashes)

    def test_archive_tamper_is_rejected_before_resume_checkpoint_or_measurement(self):
        first = self.collect()
        archive = self.fixture.directory / first["cells"][0]["durable_raw_archive"]["path"]
        archive.write_bytes(archive.read_bytes() + b"changed")
        self.fixture.invocations.clear()
        with self.assertRaisesRegex(ValueError, "durable raw archive.*changed"):
            self.collect()
        self.assertEqual(self.fixture.invocations, [])

    def test_missing_archive_fails_closed_without_reconstruction_or_measurement(self):
        first = self.collect()
        archive = self.fixture.directory / first["cells"][0]["durable_raw_archive"]["path"]
        archive.unlink()
        self.fixture.invocations.clear()
        with self.assertRaises(FileNotFoundError):
            self.collect()
        self.assertEqual(self.fixture.invocations, [])
        self.assertFalse(archive.exists())

    def test_raw_tamper_is_rejected_even_when_durable_archive_is_unchanged(self):
        report = self.collect()
        raw = report["cells"][0]["family_candidate_raw_profiles"]["reference"]
        profile = self.fixture.directory / raw["profile"]
        profile.write_bytes(profile.read_bytes() + b"fn=tampered\n")
        self.fixture.invocations.clear()
        with self.assertRaisesRegex(ValueError, "profile"):
            self.collect()
        self.assertEqual(self.fixture.invocations, [])

    def test_checkpoint_commits_only_after_cell_archive_and_report_are_durable(self):
        self.args.commit_checkpoints = True
        import coverage_ledger

        checkpoints = []

        def checkpoint(message):
            report = corpus.load(self.args.output)
            measured = [cell for cell in report["cells"] if cell["status"] == "measured"]
            checkpoints.append(len(measured))
            for cell in measured:
                record = cell["durable_raw_archive"]
                archive = self.fixture.directory / record["path"]
                self.assertEqual(record["sha256"], corpus.sha(archive.read_bytes()))
                self.assertEqual(cell["parity"], "matched")

        with patch.object(coverage_ledger, "commit", side_effect=checkpoint):
            self.collect()
        self.assertEqual(set(checkpoints), {0, 1, 2, 3})
        self.assertEqual(checkpoints, sorted(checkpoints))

    def test_checkpoint_commits_without_durable_raw_are_rejected_before_build(self):
        self.args.durable_profiles = None
        self.args.commit_checkpoints = True
        with self.assertRaisesRegex(ValueError, "require durable raw"):
            self.collect()
        self.assertEqual(self.fixture.invocations, [])

    def test_durable_profiles_cannot_be_in_ignored_target_directory(self):
        self.args.durable_profiles = self.fixture.directory / "target/durable"
        with self.assertRaisesRegex(ValueError, "tracked-capable"):
            self.collect()
        self.assertEqual(self.fixture.invocations, [])

    def test_oracle_failure_is_checkpointed_without_raw_archive_or_winning_counters(self):
        original = self.fixture.invoke

        def failure(invocation, directory, timeout, env):
            if invocation[0] == "cargo":
                return original(invocation, directory, timeout, env)
            self.fixture.invocations.append(invocation)
            (directory / "driver.log").write_text("assertion failed: oracle Count differs")
            return 1

        with patch.object(corpus, "invoke", side_effect=failure):
            report = self.collect()
        self.assertEqual(report["summary"], {"semantic_failure": 3})
        for cell in report["cells"]:
            self.assertNotIn("durable_raw_archive", cell)
            self.assertIsNone(cell.get("family_candidate_regexity_ir"))
            self.assertEqual(cell["family_candidate_status"], "semantic_failure")
        self.assertEqual(list(self.args.durable_profiles.glob("*.tar.gz")), [])


if __name__ == "__main__":
    unittest.main()
