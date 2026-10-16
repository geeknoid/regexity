"""Collect original batch runtime members without changing their compilation cohort."""

import importlib.util
import json
import os
from pathlib import Path
import re
import subprocess
import sys

from family_replay import ROOT, materialize, sha
from canonical_inventory import LITERALS, decode_rust
from source_axis_inventory import batch_pattern

sys.path.insert(0, str(ROOT / "tools"))
from native_source import FrozenSource, digest


PACKAGE = ROOT / "tools/batch-instructions"
AXES = ROOT / "benches/performance_runs/source_axes.json"
SOURCE = ROOT / "crates/regexity/benches/batch_economics.rs"
SPEC = importlib.util.spec_from_file_location("original_batch", PACKAGE / "run.py")
ORIGINAL = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(ORIGINAL)
COLLECTORS = {}
FIELDS = (
    "family", "grain", "operation", "regime", "pattern", "cohort", "size", "mode",
    "member", "source", "input_bytes", "input_sha256", "pattern_sha256",
    "native_recipe_sha256",
)


class BatchCollector:
    def __init__(self, args, reference, work, target_dir):
        self.work = Path(work).resolve()
        target_dir = Path(target_dir).resolve()
        if not all(path.is_relative_to(ROOT / "target") for path in (self.work, target_dir)):
            raise ValueError("batch work and build targets must remain root-local under target")
        self.env = os.environ.copy()
        self.env.update(
            PATH=str(ROOT / "target/tools/installed/bin") + os.pathsep + self.env["PATH"],
            RUSTC_WRAPPER="", CARGO_BUILD_JOBS="1", REGEXITY_MUTANTS="1",
            CARGO_TARGET_DIR=str(target_dir),
        )
        self.guard = FrozenSource(args, reference, PACKAGE, self.env, extra=(
            Path(__file__), AXES, SOURCE,
            ROOT / "benches/performance_runs/source_axis_inventory.py",
            ROOT / "benches/performance_runs/canonical_inventory.py",
        ))
        self.contracts = {
            (row["cohort"], row["size"], row["mode"], row["member"]): row
            for row in json.loads(AXES.read_text())["cells"]
            if row["family"] == "batch_economics"
            and row["grain"] == "native_runtime_source_cell"
        }
        if len(self.contracts) != 1144:
            raise ValueError("original batch inventory must contain exactly 1144 runtime members")
        self.groups = {}

    def validate(self, cell):
        key = tuple(cell[field] for field in ("cohort", "size", "mode", "member"))
        contract = self.contracts[key]
        if cell["id"] != "source/" + contract["id"]:
            raise ValueError("canonical batch ID differs from original source member")
        for field in FIELDS:
            if cell.get(field) != contract.get(field):
                raise ValueError(f"original batch contract differs: {cell['id']}/{field}")
        if (contract["source"]["path"] != str(SOURCE.relative_to(ROOT))
                or batch_pattern(key[0], key[3]) != cell["pattern"]):
            raise ValueError("current batch generator pattern differs from original inventory")
        data = materialize(contract["input_recipe"])
        if (data != ORIGINAL.HAYSTACK.encode() or len(data) != cell["input_bytes"]
                or sha(data) != cell["input_sha256"]):
            raise ValueError("original batch runtime input differs")
        if cell.get("input_recipe") is not None and materialize(cell["input_recipe"]) != data:
            raise ValueError("canonical batch input differs from original source recipe")
        if any(cell.get(field) for field in (
                "force_backend", "force_operation", "flags", "macro_flags",
                "native_contract", "source_contract", "source_options")):
            raise ValueError("original batch runtime does not declare extra matcher options")
        if cell.get("iterations", 1) != 1 or cell.get("dialect", "Rust") != "Rust":
            raise ValueError("batch runtime must retain its original single Rust Count call")
        return key, contract

    def build_group(self, key):
        group = key[:3]
        if group in self.groups:
            return self.groups[group]
        cohort, size, mode = group
        directory = self.work / cohort / str(size) / mode
        directory.mkdir(parents=True, exist_ok=True)
        native = directory / "native.rs"
        env = self.env.copy()
        env["BATCH_NATIVE_SOURCE"] = str(native)
        generator, generator_record = self.guard.build(
            ["cargo", "build", "--locked", "--release", "--manifest-path",
             str(PACKAGE / "Cargo.toml"), "--bin", "batch-generator"],
            env, directory, "batch-generator", {"group": "/".join(map(str, group))},
        )
        self.guard.verify_binary(generator_record)
        subprocess.run(
            [str(generator), "--emit-native", cohort, str(size), mode, "none", str(native)],
            cwd=ROOT, env=env, check=True, stdout=subprocess.DEVNULL,
        )
        self.guard.verify_binary(generator_record)
        self.guard.assert_frozen()
        generated_sha = sha(native.read_bytes())
        generated_text = native.read_text()
        patterns = []
        for match in re.finditer(r"reference: regex::Regex::new\(", generated_text):
            literal = LITERALS.match(generated_text, match.end())
            if literal is None or literal["cooked"] is None:
                raise ValueError("generated native batch reference lacks an exact Rust pattern")
            patterns.append(decode_rust(literal["cooked"]))
        expected_patterns = [
            self.contracts[cohort, size, mode, member]["pattern"] for member in range(size)
        ]
        if patterns != expected_patterns:
            raise ValueError("generated batch cohort patterns differ from original contracts")
        recipe = {
            "group": "/".join(map(str, group)), "generated_source_sha256": generated_sha,
            "contracts": [self.contracts[cohort, size, mode, member] for member in range(size)],
        }
        binary, record = self.guard.build(
            ["cargo", "bench", "--locked", "--no-run", "--manifest-path",
             str(PACKAGE / "Cargo.toml"), "--bench", "native"],
            env, directory, "native", recipe,
        )
        result = {
            "binary": binary, "record": record, "generator": generator_record,
            "native": native, "generated_sha": generated_sha, "env": env,
            "directory": directory, "recipe": recipe,
        }
        self.groups[group] = result
        return result

    def collect(self, cell):
        self.guard.assert_frozen()
        key, contract = self.validate(cell)
        group = self.build_group(key)
        member = key[-1]
        directory = group["directory"] / f"member-{member}"
        directory.mkdir(mode=0o700)
        home = directory / "profiles"
        logs, commands = [], []
        for engine in ("regexity", "reference"):
            log = directory / f"{engine}.log"
            commands.append(self.guard.profile(
                group["binary"], group["record"], group["env"], home, log,
                f"*::{engine}_{member}",
            ))
            self.guard.verify_profiles(ORIGINAL.profiles(home), group["record"])
            logs.append(log.read_text())
        if sha(group["native"].read_bytes()) != group["generated_sha"]:
            raise RuntimeError("generated batch cohort changed during measurement")
        profiles = ORIGINAL.profiles(home)
        self.guard.verify_profiles(profiles, group["record"])
        if set(profiles) != {("regexity", member), ("reference", member)}:
            raise RuntimeError("original batch pair has missing or foreign named profiles")
        answers = re.findall(r"PARITY member=(\d+) answer=(\d+)", "\n".join(logs))
        if (not answers or any(int(index) != member for index, _ in answers)
                or len({answer for _, answer in answers}) != 1):
            raise RuntimeError("original batch pair lacks consistent setup oracle parity")
        raw = {engine: profiles[engine, member] for engine in ("regexity", "reference")}
        ours, other = raw["regexity"]["Ir"], raw["reference"]["Ir"]
        self.guard.verify_binary(group["record"], group["recipe"])
        self.guard.assert_frozen()
        return {
            "id": cell["id"], "status": "measured", "final_status": "measured",
            "final_regexity_ir": ours, "final_reference_ir": other,
            "final_current_regex_ir": other, "current_regex_ir": other,
            "parity": "matched", "final_parity": "matched",
            "final_parity_evidence": {
                "method": "original batch setup asserts both Count answers then warms both",
                "member": member, "answer": int(answers[0][1]), "log_sha256": digest(logs),
            },
            "final_profiles": raw, "final_raw_profiles": raw,
            "final_executable": group["record"], "final_invocation": commands,
            "source_identity": self.guard.identity,
            "native_contract_proof": {
                "original_contract": contract,
                "original_contract_sha256": digest(contract),
                "current_generator_source_sha256": sha(SOURCE.read_bytes()),
                "source_equivalence": "original cohort patterns checked against source parser and emitted native references",
                "generator": group["generator"],
                "generated_source_sha256": group["generated_sha"],
                "cohort_contracts_sha256": digest(group["recipe"]["contracts"]),
                "setup_outside_region": True, "mutation": "none", "iterations": 1,
                "compile_mode": key[2], "cohort_size": key[1],
                "input_sha256": cell["input_sha256"],
                "executable_mode": "0o555", "private_directory_mode": "0o700",
            },
        }


def collect_batch(cell, *, args, reference, work, target_dir):
    """Return a guarded original native pair; errors remain explicit to the caller."""
    if cell.get("family") != "batch_economics" or cell.get("grain") != "native_runtime_source_cell":
        raise ValueError("batch collector accepts only original batch runtime members")
    key = (str(Path(work).resolve()), str(Path(target_dir).resolve()), reference,
           args.stage, args.expected_source_fingerprint)
    if key not in COLLECTORS:
        COLLECTORS[key] = BatchCollector(args, reference, work, target_dir)
    return COLLECTORS[key].collect(cell)
