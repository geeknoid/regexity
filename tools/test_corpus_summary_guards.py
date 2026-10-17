"""Portable evidence contracts using tiny synthetic archives, never speed evidence."""

import copy
import io
import json
from pathlib import Path
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "benches/performance_runs"))

import corpus_coverage_summary as summary


def oracle_log(count=1):
    return "".join(
        f"corpus::corpus::{engine}\n"
        "CORPUS_CONTRACT harness=corpus-count-v2 operation=Count\n"
        f"CORPUS_PARITY Count regexity={count} reference={count}\n"
        f"CORPUS_SPANS matched={count}\n"
        "- end of stdout/stderr\n"
        for engine in ("regexity", "reference")
    ).encode()


class PortableFixture(unittest.TestCase):
    def setUp(self):
        target = ROOT / "target"
        target.mkdir(exist_ok=True)
        temporary = tempfile.TemporaryDirectory(prefix="portable-tests-", dir=target)
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.enterContext(patch.object(summary, "ROOT", self.root))
        self.bytes = {
            "crates/regexity/src/lib.rs": b"production",
            "Cargo.toml": b"root manifest",
            "tools/corpus-instructions/build.rs": b"harness",
        }
        self.tracked_sources = set(self.bytes)
        self.bytes.update({
            str(path.relative_to(ROOT)): name.encode()
            for name, path in summary.DRIVERS.items()
        })
        self.enterContext(patch.object(summary, "DRIVERS", {
            name: self.root / path.relative_to(ROOT) for name, path in summary.DRIVERS.items()
        }))
        self.committed = self.enterContext(patch.object(
            summary, "committed", side_effect=lambda reference, relative: self.bytes[str(relative)]
        ))
        self.enterContext(patch.object(
            summary.subprocess, "check_output", side_effect=self.git_tree
        ))
        tools = {
            name: {"path": f"/pinned/{name}", "sha256": summary.sha(name.encode())}
            for name in ("cargo", "rustc", "valgrind", "gungraun-runner", "rustc_driver")
        }
        tools["callgrind"] = {"/pinned/callgrind": summary.sha(b"engine")}
        self.resources = {"tools": copy.deepcopy(tools)}
        self.manifest_path = self.root / "manifest.json"
        self.resources_path = self.root / "resources.json"
        self.manifest = {"inputs": {"tiny": {"kind": "text", "text": "aaa"}}, "cells": []}
        self.write_manifest()
        sources = {name: summary.sha(self.bytes[name]) for name in (
            "crates/regexity/src/lib.rs", "Cargo.toml", "tools/corpus-instructions/build.rs"
        )}
        self.report = {
            "manifest_sha256": summary.sha(self.manifest_path.read_bytes()),
            "tools": {"valgrind": "valgrind-3.26.0", "gungraun_runner": "gungraun-runner 0.19.4",
                      "rustc": "rustc fixture", "cargo": "cargo fixture"},
            "tool_sha256": tools, "source_sha256": sources,
            "production_fingerprint": summary.production_fingerprint(sources),
            "production_ref": "a" * 40, "controller_commit": "b" * 40,
            "driver_sha256": {
                name: summary.sha(self.bytes[str(path.relative_to(self.root))])
                for name, path in summary.DRIVERS.items()
            },
            "measurement": "actual warmed Gungraun library named-region Ir; no subtraction",
            "environment": {"RUSTFLAGS": "-C opt-level=3", "CARGO_BUILD_JOBS": "1"},
            "environment_schema": "regexity-frozen-environment-v2",
            "checkout_root": str(self.root), "builds": {},
            "stage": "baseline", "cells": [], "inputs": self.manifest["inputs"],
        }

    def write_manifest(self):
        summary.save(self.manifest_path, self.manifest)
        summary.save(self.resources_path, self.resources)

    def git_tree(self, arguments, **kwargs):
        self.assertEqual(arguments[:4], ["git", "ls-tree", "-r", "--name-only"])
        prefixes = arguments[arguments.index("--") + 1:]
        return "\n".join(sorted(
            path for path in self.tracked_sources
            if any(path == prefix or path.startswith(prefix + "/") for prefix in prefixes)
        ))

    def scope(self, report=None):
        return summary.verify_report(report or self.report, self.manifest_path, self.resources)

    def cell(self, index=0, ours=7, reference=11, log=None, executable=None):
        cell_id = f"corpus/{index}/tiny/count"
        name = f"measurements/{summary.sha(cell_id.encode())}"
        executable = executable or f"target/batch-{index}/corpus"
        elf = summary.sha(executable.encode())
        attestation = {
            "before": {"sha256": elf, "mode": "0o555"},
            "after": {"sha256": elf, "mode": "0o555"},
        }
        cell = {
            "id": cell_id, "expression_index": index,
            "pattern": f"{chr(97 + index)}+", "pattern_sha256": summary.sha(f"{chr(97 + index)}+".encode()),
            "operation": "count", "dialect": "Rust", "regime": "tiny", "iterations": 1,
            "input_recipe_ref": "tiny", "input_sha256": summary.sha(b"aaa"), "input_bytes": 3,
            "status": "measured", "parity": "matched",
            "measurement_commit": self.report["production_ref"],
            "compile_outcome": {
                "status": "compiled", "index": index, "pattern": f"{chr(97 + index)}+",
                "operation": "Count", "native_compile": {"accepted": True},
                "reference_compile": {"accepted": True},
                "applicability": {"status": "applicable", "correctness_failure": False},
            },
            "build_indexes": [index], "executable_sha256": elf, "measured_executable": executable,
            "executable_attestation": attestation,
            "measured_profile_directory": f"{name}/gungraun",
            "baseline_regexity_ir": ours, "current_regex_ir": reference, "raw_profiles": {},
        }
        payload = {
            f"{name}/haystack.txt": b"aaa",
            f"{name}/driver.log": log if log is not None else oracle_log(),
        }
        cell["parity_evidence"] = list(dict.fromkeys(
            line for line in payload[f"{name}/driver.log"].decode().splitlines()
            if "CORPUS_PARITY Count " in line or "CORPUS_SPANS matched=" in line
        ))
        generated_path = f"batch-{index}/generated.rs"
        generated = f"generated pattern batch {index}".encode()
        payload[generated_path] = generated
        identity = {
            "sources": copy.deepcopy(self.report["source_sha256"]),
            "drivers": copy.deepcopy(self.report["driver_sha256"]),
            "tools": copy.deepcopy(self.report["tool_sha256"]), "indexes": [index],
            "build": [
                "cargo", "bench", "--locked", "--manifest-path",
                str(self.root / "tools/corpus-instructions/Cargo.toml"),
                "--bench", "corpus", "--no-run", "--message-format=json",
            ],
            "environment": dict(self.report["environment"], CORPUS_INDEXES=str(index)),
        }
        build = {
            "identity": identity, "elf_sha256": elf,
            "generated_source": generated_path, "generated_source_sha256": summary.sha(generated),
        }
        self.bind_build(cell, build)
        for selector, (engine, count) in enumerate((("regexity", ours), ("reference", reference))):
            path = f"{name}/gungraun/{engine}/callgrind.out"
            command = f"cmd: {self.root}/{executable} --gungraun-run 00000 {selector:05d} 00000"
            header = f"version: 1\n{command}\nevents: Dr Ir\nsummary: 9 {count}\n".encode()
            data = header + b"fn=fixture\n1 9 7\n"
            payload[path] = data
            cell["raw_profiles"][engine] = {
                "profile": path, "command": command, "Ir": count,
                "sha256": summary.sha(data), "header_sha256": summary.sha(header),
                "executable_attestation": copy.deepcopy(attestation),
            }
        self.attest_invocation(cell, payload)
        self.archive(cell, payload)
        self.manifest["cells"].append(copy.deepcopy(cell))
        self.write_manifest()
        self.report["manifest_sha256"] = summary.sha(self.manifest_path.read_bytes())
        return cell, payload

    def bind_build(self, cell, build):
        build_id = summary.sha(json.dumps({
            key: build[key] for key in ("identity", "elf_sha256", "generated_source_sha256")
        }, sort_keys=True, separators=(",", ":")).encode())
        self.report["builds"][build_id] = build
        cell["build_id"] = build_id

    def archive(self, cell, payload):
        path = self.root / f"{cell['id'].split('/')[1]}-raw.tar.gz"
        with tarfile.open(path, "w:gz") as bundle:
            for name, data in payload.items():
                member = tarfile.TarInfo(name)
                member.size = len(data)
                bundle.addfile(member, io.BytesIO(data))
        cell["durable_raw_archive"] = {
            "path": str(path.relative_to(self.root)), "sha256": summary.sha(path.read_bytes()),
            "elf_sha256": cell["executable_sha256"], "members": list(payload),
            "stage": self.report["stage"],
            "build_id": cell["build_id"],
            "runtime_invocation_sha256": cell["runtime_invocation"]["sha256"],
            "profile_sha256": {
                engine: profile["sha256"] for engine, profile in cell["raw_profiles"].items()
            },
        }

    def attest_invocation(self, cell, payload):
        home = Path(cell["measured_profile_directory"])
        path = str(home.parent / "invocation.json")
        contract_keys = (
            "id", "expression_index", "pattern", "pattern_sha256", "operation", "dialect",
            "regime", "iterations", "input_recipe_ref", "input_sha256", "input_bytes",
        )
        invocation = {
            "schema": "regexity-corpus-invocation-v1",
            "contract": {key: cell[key] for key in contract_keys},
            "stage": self.report["stage"],
            "production_ref": self.report["production_ref"],
            "production_fingerprint": self.report["production_fingerprint"],
            "build_id": cell["build_id"], "elf_sha256": cell["executable_sha256"],
            "command": [
                str(self.root / cell["measured_executable"]),
                "--save-summary=json", "--nocapture", "--home", str(self.root / home),
            ],
            "cwd": str(self.root),
            "environment": dict(
                self.report["environment"],
                CORPUS_INDEXES=",".join(map(str, cell["build_indexes"])),
                CORPUS_CASE=str(cell["expression_index"]),
                CORPUS_HAYSTACK=str(self.root / home.parent / "haystack.txt"),
            ),
            "profiles": {
                engine: {key: profile[key] for key in (
                    "profile", "sha256", "header_sha256", "Ir", "command",
                )}
                for engine, profile in cell["raw_profiles"].items()
            },
            "oracle_log_sha256": summary.sha(payload[str(home.parent / "driver.log")]),
        }
        payload[path] = json.dumps(invocation, sort_keys=True).encode()
        cell["runtime_invocation"] = {"path": path, "sha256": summary.sha(payload[path])}

    def verify(self, cell):
        return summary.verify_cell(cell, self.report, self.manifest)

    def summarize(self, reports):
        paths = []
        for index, report in enumerate(reports):
            path = self.root / f"report-{index}.json"
            summary.save(path, report)
            paths.append(path)
        return summary.summarize(paths, self.manifest_path, self.resources_path)


class PortableScopeTests(PortableFixture):
    def test_valid_complete_report_is_accepted(self):
        self.assertTrue(self.scope())

    def test_environment_changes_cannot_share_a_frozen_cohort(self):
        for key in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "VALGRIND_LIB", "GUNGRAUN_RUNNER"):
            with self.subTest(key=key):
                changed = copy.deepcopy(self.report)
                changed["environment"][key] = "different"
                self.assertNotEqual(self.scope(), self.scope(changed))

    def test_complete_source_identity_includes_root_build_inputs(self):
        before = self.scope()
        changed = copy.deepcopy(self.report)
        self.bytes["Cargo.toml"] = b"different build manifest"
        changed["source_sha256"]["Cargo.toml"] = summary.sha(self.bytes["Cargo.toml"])
        self.assertNotEqual(before, self.scope(changed))

    def test_full_tool_identity_includes_runner_override(self):
        changed = copy.deepcopy(self.report)
        changed["tool_sha256"]["runner_override"] = {
            "path": "/override",
            "sha256": changed["tool_sha256"]["gungraun-runner"]["sha256"],
        }
        self.assertNotEqual(self.scope(), self.scope(changed))

    def test_evidence_only_head_changes_preserve_identical_byte_cohort(self):
        changed = copy.deepcopy(self.report)
        changed["controller_commit"] = "c" * 40
        self.assertEqual(self.scope(), self.scope(changed))

    def test_checkout_relocation_normalizes_paths_but_not_build_flags(self):
        self.report["environment"]["CARGO_TARGET_DIR"] = str(self.root / "target/batches")
        changed = copy.deepcopy(self.report)
        changed["checkout_root"] = "/relocated/checkout"
        changed["environment"]["CARGO_TARGET_DIR"] = "/relocated/checkout/target/batches"
        self.assertEqual(self.scope(), self.scope(changed))

    def test_legacy_environment_capture_cannot_be_certified_as_complete(self):
        self.report.pop("environment_schema")
        with self.assertRaises(ValueError):
            self.scope()

    def test_unpinned_runner_override_is_rejected(self):
        self.report["tool_sha256"]["runner_override"] = {
            "path": "/foreign/runner", "sha256": "0" * 64,
        }
        with self.assertRaises(ValueError):
            self.scope()

    def test_compiler_driver_published_pin_mismatch_is_rejected(self):
        self.report["tool_sha256"]["rustc_driver"]["sha256"] = "0" * 64
        with self.assertRaises(ValueError):
            self.scope()

    def test_missing_original_compiler_driver_identity_cannot_be_certified_retroactively(self):
        self.report["tool_sha256"].pop("rustc_driver")
        with self.assertRaises((ValueError, KeyError)):
            self.scope()

    def test_tampered_source_collector_or_pinned_tool_identity_is_rejected(self):
        original = copy.deepcopy(self.report)
        for field, key in (
            ("source_sha256", "Cargo.toml"), ("driver_sha256", "run.py"),
            ("tool_sha256", "rustc"),
        ):
            with self.subTest(field=field):
                changed = copy.deepcopy(original)
                if field == "tool_sha256":
                    changed[field][key]["sha256"] = "0" * 64
                else:
                    changed[field][key] = "0" * 64
                with self.assertRaises(ValueError):
                    self.scope(changed)

    def test_omitted_source_file_is_rejected_even_after_recomputing_production_digest(self):
        self.report["source_sha256"].pop("crates/regexity/src/lib.rs")
        self.report["production_fingerprint"] = summary.production_fingerprint(
            self.report["source_sha256"]
        )
        with self.assertRaisesRegex(ValueError, "source path set"):
            self.scope()

    def test_root_build_inputs_use_production_pin_not_evidence_controller_label(self):
        self.scope()
        self.assertIn(
            (self.report["production_ref"], "Cargo.toml"),
            [call.args for call in self.committed.call_args_list],
        )
        self.assertNotIn(
            (self.report["controller_commit"], "Cargo.toml"),
            [call.args for call in self.committed.call_args_list],
        )

    def test_cumulative_summary_rejects_mixed_rustflags(self):
        changed = copy.deepcopy(self.report)
        changed["environment"]["RUSTFLAGS"] = "-C target-cpu=native"
        with self.assertRaises(ValueError):
            self.summarize([self.report, changed])


class PortablePairTests(PortableFixture):
    def test_valid_positive_pair_reads_ir_column(self):
        cell, unused = self.cell()
        self.assertEqual(self.verify(cell), (7, 11))

    def rewrite_raw_profile(self, cell, payload, events, counters):
        profile = cell["raw_profiles"]["regexity"]
        header = (
            f"version: 1\n{profile['command']}\nevents: {events}\nsummary: {counters}\n"
        ).encode()
        data = header + b"fn=fixture\n1 9 7\n"
        profile["sha256"] = summary.sha(data)
        profile["header_sha256"] = summary.sha(header)
        payload[profile["profile"]] = data
        self.attest_invocation(cell, payload)
        self.archive(cell, payload)

    def test_explicit_ir_column_allows_omitted_non_ir_trailing_counters(self):
        cell, payload = self.cell()
        self.rewrite_raw_profile(cell, payload, "Dr Ir Dw Ge", "9 7")
        self.assertEqual(self.verify(cell), (7, 11))

    def test_omitted_ir_or_duplicate_events_are_not_measurements(self):
        for index, (events, counters) in enumerate((
            ("Dr Ir Dw", "9"), ("Dr Dr Ir", "9 9 7"),
            ("Dr Ir", "9 7 8"), ("Dr Ir Dw", "9 7 nope"),
        )):
            with self.subTest(events=events, counters=counters):
                cell, payload = self.cell(index=index)
                self.rewrite_raw_profile(cell, payload, events, counters)
                with self.assertRaises(ValueError):
                    self.verify(cell)

    def test_zero_regexity_ir_is_not_a_strict_win(self):
        cell, unused = self.cell(ours=0)
        with self.assertRaises(ValueError):
            self.verify(cell)

    def test_zero_reference_ir_is_not_a_measured_pair(self):
        cell, unused = self.cell(reference=0)
        with self.assertRaises(ValueError):
            self.verify(cell)

    def test_two_zero_counters_are_not_measurements(self):
        cell, unused = self.cell(ours=0, reference=0)
        with self.assertRaises(ValueError):
            self.verify(cell)

    def test_negative_and_noninteger_counters_are_rejected(self):
        for index, count in enumerate((-1, 0.5, "seven", True)):
            with self.subTest(count=count):
                cell, unused = self.cell(index=index, ours=count)
                with self.assertRaises((ValueError, TypeError)):
                    self.verify(cell)

    def test_missing_or_conflicting_count_span_certificates_are_rejected(self):
        for index, log in enumerate((
            b"", b"CORPUS_PARITY Count regexity=1 reference=2\nCORPUS_SPANS matched=1\n",
            b"CORPUS_PARITY Count regexity=1 reference=1\n",
            b"CORPUS_PARITY Count regexity=1 reference=1\nCORPUS_SPANS matched=2\n",
            b"CORPUS_PARITY Count regexity=1 reference=1\nCORPUS_SPANS matched=1\n"
            b"CORPUS_PARITY Count regexity=2 reference=2\nCORPUS_SPANS matched=2\n",
        )):
            with self.subTest(log=log):
                cell, unused = self.cell(index=index, log=log)
                with self.assertRaises(ValueError):
                    self.verify(cell)

    def test_input_bytes_and_declared_identity_are_independently_rechecked(self):
        cell, payload = self.cell()
        payload[str(Path(cell["measured_profile_directory"]).parent / "haystack.txt")] = b"bbb"
        self.archive(cell, payload)
        with self.assertRaises(ValueError):
            self.verify(cell)
        cell["input_sha256"] = summary.sha(b"bbb")
        with self.assertRaises(ValueError):
            self.verify(cell)

    def test_profile_body_tamper_is_rejected_even_with_rehashed_archive(self):
        cell, payload = self.cell()
        path = cell["raw_profiles"]["regexity"]["profile"]
        payload[path] += b"2 8 9\n"
        self.archive(cell, payload)
        with self.assertRaises(ValueError):
            self.verify(cell)

    def test_generated_batch_source_tamper_is_rejected_even_with_rehashed_archive(self):
        cell, payload = self.cell()
        generated = self.report["builds"][cell["build_id"]]["generated_source"]
        payload[generated] = b"modified generated routing source"
        self.archive(cell, payload)
        with self.assertRaises(ValueError):
            self.verify(cell)

    def test_build_identity_tamper_is_rejected_before_cell_admission(self):
        cell, unused = self.cell()
        build = self.report["builds"][cell["build_id"]]
        build["identity"]["environment"]["RUSTFLAGS"] = "-C opt-level=0"
        with self.assertRaises(ValueError):
            self.scope()

    def test_rehashed_build_with_undeclared_command_is_rejected(self):
        cell, unused = self.cell()
        build = self.report["builds"].pop(cell["build_id"])
        build["identity"]["build"] = ["cargo", "build", "--release"]
        self.bind_build(cell, build)
        with self.assertRaisesRegex(ValueError, "build command"):
            self.scope()

    def test_missing_original_build_identity_cannot_be_reconstructed_as_certified(self):
        cell, unused = self.cell()
        self.report["cells"] = [cell]
        self.report["builds"] = {}
        with self.assertRaises(ValueError):
            self.scope()

    def test_elf_attestation_tamper_is_rejected(self):
        cell, unused = self.cell()
        cell["executable_attestation"]["after"]["sha256"] = "0" * 64
        with self.assertRaises(ValueError):
            self.verify(cell)

    def test_missing_archive_fails_closed(self):
        cell, unused = self.cell()
        (self.root / cell["durable_raw_archive"]["path"]).unlink()
        with self.assertRaises((ValueError, OSError)):
            self.verify(cell)

    def test_wrong_stage_archive_cannot_certify_candidate_pair(self):
        cell, unused = self.cell()
        self.report["stage"] = "candidate"
        cell["family_candidate_raw_profiles"] = copy.deepcopy(cell["raw_profiles"])
        cell["family_candidate_regexity_ir"] = cell["baseline_regexity_ir"]
        cell["family_candidate_reference_ir"] = cell["current_regex_ir"]
        with self.assertRaises(ValueError):
            self.verify(cell)

    def test_duplicate_receipts_count_once_and_conflicts_fail_closed(self):
        cell, unused = self.cell()
        first = dict(copy.deepcopy(self.report), cells=[cell])
        result = self.summarize([first, first])
        self.assertEqual((result["warm_measured"], result["wins"], result["without_measured_pair"]),
                         (1, 1, 0))
        changed = copy.deepcopy(first)
        changed["cells"][0]["status"] = "semantic_failure"
        with self.assertRaises(ValueError):
            self.summarize([first, changed])

    def test_distinct_declared_pattern_batches_may_use_different_attested_elfs(self):
        first, unused = self.cell(index=0)
        second, unused = self.cell(index=1)
        self.assertNotEqual(first["executable_sha256"], second["executable_sha256"])
        report = dict(self.report, cells=[first, second])
        result = self.summarize([report])
        self.assertEqual((result["warm_measured"], result["wins"]), (2, 2))
        second["build_indexes"] = [0]
        with self.assertRaises(ValueError):
            self.summarize([report])

    def test_same_declared_batch_cannot_publish_conflicting_elfs_with_equal_counters(self):
        first, unused = self.cell(index=0)
        original = self.root / first["durable_raw_archive"]["path"]
        retained = original.with_name("first-raw.tar.gz")
        original.rename(retained)
        first["durable_raw_archive"]["path"] = retained.name
        second, unused = self.cell(index=0, executable="target/other-batch/corpus")
        report = dict(self.report, cells=[first, second])
        with self.assertRaisesRegex(ValueError, "batch.*conflicting"):
            self.summarize([report])

    def test_multiple_patterns_in_one_exact_batch_share_elf_and_generated_source(self):
        first, first_payload = self.cell(index=0, executable="target/shared-batch/corpus")
        second, second_payload = self.cell(index=1, executable="target/shared-batch/corpus")
        build = copy.deepcopy(self.report["builds"][first["build_id"]])
        old_generated = self.report["builds"][second["build_id"]]["generated_source"]
        second_payload.pop(old_generated)
        second_payload[build["generated_source"]] = first_payload[build["generated_source"]]
        build["identity"]["indexes"] = [0, 1]
        build["identity"]["environment"]["CORPUS_INDEXES"] = "0,1"
        self.report["builds"] = {}
        for cell, payload in ((first, first_payload), (second, second_payload)):
            cell["build_indexes"] = [0, 1]
            self.bind_build(cell, build)
            self.attest_invocation(cell, payload)
            self.archive(cell, payload)
        report = dict(self.report, cells=[first, second])
        result = self.summarize([report])
        self.assertEqual((result["warm_measured"], result["wins"]), (2, 2))


if __name__ == "__main__":
    unittest.main()
