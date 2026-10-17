"""Separate archive scrutiny; no compiler, profiler or native executable is run."""

import gzip
import hashlib
import json
from pathlib import Path, PurePosixPath
import struct
import sys
import tarfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
RUNS = ROOT / "benches/performance_runs"
sys.path.insert(0, str(ROOT / "tools"))

from native_source import instruction_count


def sha(data):
    return hashlib.sha256(data).hexdigest()


def archive(path):
    with tarfile.open(path, "r:gz") as bundle:
        members = bundle.getmembers()
        names = [member.name for member in members]
        if len(names) != len(set(names)):
            raise ValueError("duplicate member")
        for member in members:
            name = PurePosixPath(member.name)
            if (name.is_absolute() or ".." in name.parts
                    or not (member.isfile() or member.isdir())):
                raise ValueError("unsafe member")
        return {member.name: bundle.extractfile(member).read()
                for member in members if member.isfile()}


def load(name):
    return json.loads(gzip.decompress((RUNS / name).read_bytes()))


def independent_ir(raw):
    lines = raw.decode("ascii").splitlines()
    events = [line.split()[1:] for line in lines if line.startswith("events:")]
    values = [line.split()[1:] for line in lines if line.startswith("summary:")]
    if len(events) != 1 or len(values) != 1:
        raise ValueError("ambiguous raw counters")
    if len(set(events[0])) != len(events[0]) or events[0].count("Ir") != 1:
        raise ValueError("ambiguous Ir column")
    column = events[0].index("Ir")
    if not column < len(values[0]) <= len(events[0]):
        raise ValueError("missing Ir counter")
    if any(not value.isascii() or not value.isdecimal() for value in values[0]):
        raise ValueError("noninteger counter")
    result = int(values[0][column])
    if result <= 0:
        raise ValueError("nonpositive Ir")
    return result


def elf_load_segments(data):
    # Validate retained x86-64 executable structure, not just four magic bytes.
    if len(data) < 64 or data[:7] != b"\x7fELF\x02\x01\x01":
        raise ValueError("not a complete little-endian ELF64 header")
    header = struct.unpack_from("<HHIQQQIHHHHHH", data, 16)
    kind, machine, version, entry, offset = header[:5]
    ehsize, phsize, phcount = header[7:10]
    if (kind not in (2, 3) or machine != 62 or version != 1
            or ehsize != 64 or phsize != 56 or phcount == 0
            or offset < ehsize or offset + phcount * phsize > len(data)):
        raise ValueError("invalid native executable header")
    segments = []
    for index in range(phcount):
        kind, flags, start, address, _, size, memory, _ = struct.unpack_from(
            "<IIQQQQQQ", data, offset + index * phsize)
        if kind == 1:
            if size > memory or start + size > len(data):
                raise ValueError("invalid load segment")
            segments.append((flags, address, size))
    if not any(flags & 1 and address <= entry < address + size
               for flags, address, size in segments):
        raise ValueError("entry is not inside executable file-backed code")
    return segments


def function(source, name):
    start = source.index("fn " + name + "(")
    opening = source.index("{", start)
    depth = 1
    end = opening + 1
    while depth:
        depth += (source[end] == "{") - (source[end] == "}")
        end += 1
    return source[start:end]


class IndependentNativeArchiveAuditTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.stress = load("sswork_stress_00_29_measurements.json.gz")
        cls.stress_summary = json.loads((RUNS / "sswork_stress_00_29.json").read_bytes())
        cls.stress_files = archive(RUNS / "sswork_stress_00_29_raw.tar.gz")
        cls.sources = archive(RUNS / "sswork_hal_candidate_original_stress_source_v2.tar.gz")
        cls.dfa = load("sswork_hal_fe1f_expression1.json.gz")
        cls.dfa_files = archive(RUNS / "sswork_hal_fe1f_expression1_measured_artifacts.tar.gz")

    def test_all_retained_stress_source_bytes_match_every_recorded_source_map(self):
        self.assertEqual(len(self.stress), 30)
        for record in self.stress:
            for path, expected in record["source_identity"]["source_sha256"].items():
                with self.subTest(case=record["parity"]["index"], source=path):
                    self.assertEqual(sha(self.sources[path]), expected)
        self.assertEqual(len(self.stress[0]["source_identity"]["source_sha256"]), 215)

    def test_every_retained_binary_has_real_executable_elf_structure(self):
        binaries = []
        for record in self.stress:
            binaries.extend([record["artifact"], record["oracle"]["artifact"]])
        self.assertEqual(len(binaries), 60)
        for artifact in binaries:
            with self.subTest(path=artifact["path"]):
                raw = self.stress_files[artifact["path"]]
                self.assertEqual(sha(raw), artifact["sha256"])
                self.assertTrue(elf_load_segments(raw))
        paths = {cell["measured_executable"] for cell in self.dfa["cells"]}
        self.assertEqual(len(paths), 1)
        for path in paths:
            self.assertTrue(elf_load_segments(self.dfa_files[path]))

    def test_magic_only_and_truncated_elf_are_not_native_executable_proof(self):
        for raw in (b"", b"\x7fELF", b"\x7fELF synthetic-test-only", b"\x7fELF" + b"\0" * 64):
            with self.subTest(raw=raw):
                with self.assertRaises(ValueError):
                    elf_load_segments(raw)
        real = self.stress_files[self.stress[0]["artifact"]["path"]]
        with self.assertRaises(ValueError):
            elf_load_segments(real[:64])

    def test_all_86_raw_ir_columns_independently_equal_matrix_values(self):
        seen = 0
        for record, row in zip(self.stress, self.stress_summary["rows"], strict=True):
            for engine in ("regexity", "reference"):
                profile = record["profiles"][engine]
                raw = self.stress_files[profile["profile"]]
                with self.subTest(case=row["case_index"], engine=engine):
                    self.assertEqual(sha(raw), profile["profile_sha256"])
                    self.assertEqual(independent_ir(raw), profile["Ir"])
                    self.assertEqual(independent_ir(raw), row[engine + "_Ir"])
                    self.assertEqual(instruction_count(raw, profile["profile"]), independent_ir(raw))
                seen += 1
        for cell in self.dfa["cells"]:
            for engine in ("regexity", "reference"):
                profile = cell["family_candidate_raw_profiles"][engine]
                raw = self.dfa_files[profile["profile"]]
                with self.subTest(regime=cell["regime"], engine=engine):
                    self.assertEqual(sha(raw), profile["sha256"])
                    self.assertEqual(independent_ir(raw), profile["Ir"])
                    self.assertEqual(independent_ir(raw), cell["family_candidate_" + engine + "_ir"])
                    self.assertEqual(instruction_count(raw, profile["profile"]), independent_ir(raw))
                seen += 1
        self.assertEqual(seen, 86)

    def test_raw_ir_parser_rejects_proxies_ambiguity_and_nonpositive_counters(self):
        self.assertEqual(independent_ir(b"events: Dr Ir Dw\nsummary: 900 17\n"), 17)
        for raw in (
            b"wallclock: 17\n", b"events: Ir\nsummary: 0\n",
            b"events: Ir\nsummary: -1\n", b"events: Ir\nsummary: 1.5\n",
            b"events: Ir Ir\nsummary: 17 17\n",
            b"events: Dr Ir\nsummary: 17\n",
            b"events: Ir\nsummary: 17\nsummary: 18\n",
        ):
            with self.subTest(raw=raw):
                with self.assertRaises(ValueError):
                    independent_ir(raw)
                with self.assertRaises(ValueError):
                    instruction_count(raw, "independent-negative-fixture")

    def test_complete_archive_counts_have_no_extra_unaccounted_profiles(self):
        self.assertEqual(len(self.stress_files), 478)
        profiles = {profile["profile"] for record in self.stress
                    for profile in record["profiles"].values()}
        self.assertEqual(len(profiles), 60)
        self.assertEqual(profiles, {path for path in self.stress_files if path.endswith(".out")})
        oracles = {record["oracle"]["log"] for record in self.stress}
        self.assertEqual(len(oracles), 30)
        self.assertEqual(oracles, {path for path in self.stress_files if path.endswith("/oracle.log")})
        self.assertEqual(len(self.dfa_files), 121)
        profiles = {profile["profile"] for cell in self.dfa["cells"]
                    for profile in cell["family_candidate_raw_profiles"].values()}
        self.assertEqual(len(profiles), 26)
        self.assertEqual(profiles, {path for path in self.dfa_files if path.endswith(".out")})
        logs = {str(Path(cell["measured_profile_directory"]).parent / "driver.log")
                for cell in self.dfa["cells"]}
        self.assertEqual(len(logs), 13)
        all_logs = {path for path in self.dfa_files if path.endswith("/driver.log")}
        self.assertEqual(all_logs - logs, {"target/hal-fe1f-expression1/batch-000000/driver.log"})
        build_log = self.dfa_files[next(iter(all_logs - logs))].decode()
        self.assertIn('"reason":"compiler-artifact"', build_log)
        self.assertNotIn("CORPUS_PARITY Count ", build_log)
        for path in logs:
            raw = self.dfa_files[path].decode()
            self.assertEqual(raw.count("CORPUS_PARITY Count "), 2)
            self.assertEqual(raw.count("CORPUS_SPANS matched="), 2)

    def test_retained_original_setup_does_not_add_selected_full_reductions(self):
        original = self.sources["crates/regexity/benches/stress_gungraun.rs"].decode()
        self.assertEqual(sha(original.encode()),
                         "8f93c7d2078262e2cf9b726a69880e45144a0948fc5bcc35a006c2b703805866")
        adapter = self.sources["tools/stress-warmed/src/lib.rs"].decode()
        for name, setup in (("original_regexity", "setup_regexity(index)"),
                            ("original_literal_regexity", "setup_literal_set()")):
            body = function(adapter, name)
            self.assertEqual(body.count(setup), 1)
            for prohibited in ("bench_regexity(", "regexity_literal_set(", "native_parity(",
                               ".find_iter(", ".count(", "input.run", "ALT"):
                self.assertNotIn(prohibited, body)
        self.assertIn("regex.find_iter(case.haystack).count()", function(original, "setup_reference"))
        self.assertIn("regex.find_iter(haystack).count()", function(original, "setup_literal_reference"))
        for name in ("setup_regexity", "setup_literal_set"):
            body = function(original, name)
            self.assertIn("regex::Regex::new(", body)
            self.assertNotIn("(input.run)", body)
            self.assertNotIn("case.regexity(", body)
        self.assertIn("bench_regexity(ours)", function(adapter, "native_parity"))
        build = self.sources["tools/stress-warmed/build.rs"].decode()
        self.assertIn("item.into_token_stream().to_string()", build)
        self.assertNotIn("ALT", build)
        self.assertNotIn("visit_expr", build)

    def test_historical_losses_and_full_canonical_denominator_remain_explicit(self):
        stress_pairs = [(row["regexity_Ir"], row["reference_Ir"])
                        for row in self.stress_summary["rows"]]
        self.assertEqual(sum(a < b for a, b in stress_pairs), 29)
        self.assertEqual([index for index, (a, b) in enumerate(stress_pairs) if a >= b], [3])
        self.assertEqual(stress_pairs[3], (676478, 648497))
        dfa_pairs = [(cell["family_candidate_regexity_ir"], cell["family_candidate_reference_ir"])
                     for cell in self.dfa["cells"]]
        self.assertEqual(sum(a < b for a, b in dfa_pairs), 12)
        self.assertEqual([(cell["regime"], pair) for cell, pair in
                          zip(self.dfa["cells"], dfa_pairs, strict=True) if pair[0] >= pair[1]],
                         [("pattern-text", (29829, 4683))])
        contracts = load("sswork_all_expression_contracts.json.gz")
        self.assertEqual(contracts["expression_count"], 16728)
        self.assertEqual(len(contracts["regimes"]), 13)
        self.assertEqual(len(contracts["cells"]), 16728 * 13)
        self.assertEqual(contracts["declared_cells"], 217464)
        self.assertIsNone(self.dfa["whole_corpus_final_candidate_ir"])
        self.assertFalse(self.stress_summary["global_coverage_complete"])
        for cell in self.dfa["cells"]:
            self.assertEqual(cell["comparison_measurement_scope"]["qualification"],
                             "Recorded source/input only; not current-checkout certification")


if __name__ == "__main__":
    unittest.main()
