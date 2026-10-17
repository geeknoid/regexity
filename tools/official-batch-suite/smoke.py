#!/usr/bin/env python3
"""J1 native parity/compile smoke only: never runs a profiler or reports Ir."""

import argparse
import json
import os
from pathlib import Path
import subprocess
import sys

PACKAGE = Path(__file__).resolve().parent
ROOT = PACKAGE.parents[1]
sys.path.insert(0, str(PACKAGE))
sys.path.insert(0, str(ROOT / "tools"))
from matrix import APPROVED, COHORTS, MODES, inventory
from native_source import environment, production_fingerprint, require_committed_source, save, sha
from run import oracle_records


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--directory", type=Path, required=True)
    parser.add_argument("--target-dir", type=Path)
    args = parser.parse_args()
    directory = args.directory.resolve()
    if not directory.is_relative_to(ROOT / "target") or directory.exists():
        parser.error("smoke requires a fresh directory inside checkout target/")
    target = (args.target_dir or directory / "build").resolve()
    if not target.is_relative_to(ROOT / "target"):
        parser.error("smoke build cache must remain inside checkout target/")
    require_committed_source(APPROVED)
    matrix = inventory()
    directory.mkdir(parents=True)
    env = os.environ.copy()
    env.update(CARGO_BUILD_JOBS="1", CARGO_TARGET_DIR=str(target),
               RUSTC_WRAPPER="", BATCH_SUITE_KIND="literal")
    env.pop("BATCH_NATIVE_SOURCE", None)
    env.pop("BATCH_SIZE", None)
    commands = []

    def command(arguments, current, log):
        require_committed_source(APPROVED)
        commands.append({"arguments": arguments, "environment": environment(current),
                         "log": str(log.relative_to(ROOT))})
        with log.open("w") as stream:
            subprocess.run(arguments, cwd=ROOT, env=current, stdout=stream,
                           stderr=subprocess.STDOUT, check=True)
        require_committed_source(APPROVED)

    build = ["cargo", "build", "--locked", "--manifest-path", str(PACKAGE / "Cargo.toml"), "-j1"]
    command([*build, "--bins", "--bench", "official_batch"], env, directory / "literal-build.log")
    binary = target / "debug/official-batch-oracle"
    generator = target / "debug/official-batch-generator"
    generator_sha = sha(generator.read_bytes())
    records = []
    for group in ["literal", *(f"{cohort}/2/{mode}" for cohort in COHORTS for mode in MODES)]:
        case = directory / group.replace("/", "-")
        case.mkdir()
        current = env.copy()
        if group == "literal":
            contracts = [cell for cell in matrix["cells"] if cell["suite"] == "literal"]
        else:
            cohort, size, mode = group.split("/")
            native = case / "native.rs"
            command([str(generator), "--emit-native", cohort, size, mode, "none", str(native)],
                    env, case / "generator.log")
            current.update(BATCH_SUITE_KIND="batch", BATCH_SIZE=size, BATCH_NATIVE_SOURCE=str(native))
            command([*build, "--bin", "official-batch-oracle", "--bench", "official_batch"],
                    current, case / "build.log")
            contracts = [cell for cell in matrix["cells"] if cell["suite"] == "batch"
                         and cell["cohort"] == cohort and cell["size"] == 2 and cell["mode"] == mode]
        elf = binary.read_bytes()
        if not elf.startswith(b"\x7fELF"):
            raise ValueError("oracle smoke did not compile an actual native ELF")
        log = case / "oracle.log"
        command([str(binary)], current, log)
        answers = oracle_records(log, contracts)
        native_log = case / "compiled-native.rs"
        command([str(binary), "--native-source"], current, native_log)
        oracle_source = case / "compiled-oracle.rs"
        command([str(binary), "--oracle-source"], current, oracle_source)
        if group != "literal" and native.read_bytes() != native_log.read_bytes():
            raise ValueError("compiled original native callbacks differ from actual codegen output")
        records.append({
            "group": group, "contracts": contracts, "oracle": answers,
            "oracle_elf_sha256": sha(elf), "native_source_sha256": sha(native_log.read_bytes()),
            "oracle_log_sha256": sha(log.read_bytes()), "status": "native_parity_compile_smoke_only",
            "native_source": native_log.read_text(), "oracle_source": oracle_source.read_text(),
            "oracle_stdout": log.read_text(),
        })
    proof = {
        "schema": "regexity-official-batch-smoke-v1", "production_ref": APPROVED,
        "production_fingerprint": production_fingerprint(), "inventory": matrix,
        "generator_elf_sha256": generator_sha, "records": records, "commands": commands,
        "measurement": "none: no profiler, no Ir, no runtime performance claim",
        "scope": "size2 native compile/parity across all cohorts and both modes; cold literal assertion only",
        "source_sha256": {str(path.relative_to(ROOT)): sha(path.read_bytes())
                          for path in PACKAGE.rglob("*") if path.is_file()
                          and "__pycache__" not in path.parts},
    }
    for item in commands:
        log = ROOT / item["log"]
        item.update(log_sha256=sha(log.read_bytes()), log_text=log.read_text())
    save(directory / "proof.json", proof)
    print(json.dumps({"groups": len(records), "batch_members": 16, "literal_unpaired": 1,
                      "performance_measurements": 0}))


if __name__ == "__main__":
    main()
