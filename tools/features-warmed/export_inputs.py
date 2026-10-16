#!/usr/bin/env python3
"""Resolve measured source-corpus hashes to deduplicated self-contained recipes."""
import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = Path(__file__).resolve().parent
OUTPUT = ROOT / "benches/performance_runs/features_warmed"
sys.path.insert(0, str(ROOT / "benches/performance_runs"))
from native_region_artifact import build_lock


def sha(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=OUTPUT)
    output = parser.parse_args().output.resolve()
    assert output.is_relative_to(ROOT)
    env = os.environ.copy()
    env.update(RUSTC_WRAPPER="", CARGO_BUILD_JOBS="1")
    env.setdefault("CARGO_TARGET_DIR", str(ROOT / "target/features-build"))
    target = Path(env["CARGO_TARGET_DIR"]).resolve()
    assert target.is_relative_to(ROOT / "target")
    native = output / "materialized-inputs"
    with build_lock(target):
        subprocess.run(
            ["cargo", "run", "--locked", "--release", "--manifest-path",
             str(PACKAGE / "Cargo.toml"), "--bin", "export_inputs", "--", str(native)],
            cwd=ROOT, env=env, check=True,
        )
    inventory = json.loads((output / "inventory.json").read_text())
    results = json.loads((output / "results.json").read_text())
    source = ROOT / "crates/regexity/benches/feature_cases.rs"
    set_patterns = {}
    for match in re.finditer(r"regex_set!\s*\{(\w+),\s*\[(.*?)\]\}", source.read_text(), re.S):
        literals = re.findall(r'r"([^"]*)"|("(?:[^"\\]|\\.)*")', match[2])
        set_patterns[match[1]] = [raw if raw else json.loads(quoted) for raw, quoted in literals]
    assert len(set_patterns) == 3, set_patterns
    recipes = {}
    for cell in inventory:
        data = (native / (cell["corpus"] + ".bin")).read_bytes()
        assert len(data) == cell["input_bytes"], cell["canonical_id"]
        assert sha(data) == cell["input_sha256"], cell["canonical_id"]
        compressed = gzip.compress(data, mtime=0)
        path = output / "inputs" / (sha(data) + ".bin.gz")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(compressed)
        recipes[cell["corpus"]] = {
            "kind": "gzip-file",
            "path": str(path.relative_to(ROOT)),
            "compressed_sha256": sha(compressed),
            "uncompressed_sha256": sha(data),
            "uncompressed_bytes": len(data),
        }
    assert len(recipes) == len({cell["corpus"] for cell in inventory})
    if len(inventory) == 157:
        assert len(recipes) == 20
    for cells in (inventory, results):
        for cell in cells:
            recipe = recipes[cell["corpus"]]
            cell.setdefault("source_input_recipe", cell["input_recipe"])
            cell.setdefault("source_input_recipe_sha256", cell["input_recipe_sha256"])
            cell["input_recipe"] = recipe
            cell["input_recipe_sha256"] = sha(json.dumps(recipe, sort_keys=True).encode())
            if cell["operation"] == "set":
                name = cell["name"]
                ty = ("SetLiteralPoor" if "poor" in name else
                      "SetLiteralDense" if "dense" in name else "SetLiteralRich")
                cell["patterns"] = set_patterns[ty]
                cell["reference_patterns"] = set_patterns[ty]
    for name, cells in (("inventory.json", inventory), ("results.json", results)):
        (output / name).write_text(json.dumps(cells, indent=2) + "\n")
    provenance_path = output / "provenance.json"
    provenance = json.loads(provenance_path.read_text())
    for path, expected in provenance["source_sha256"].items():
        if path.startswith(("crates/regexity/", "crates/regexity_macros/",
                            "crates/regexity_macros_impl/")):
            assert sha((ROOT / path).read_bytes()) == expected, path
    assert sha((ROOT / "crates/regexity/benches/corpus.rs").read_bytes()) == (
        provenance["input_recipe_source_sha256"])
    provenance["input_materialization"] = {
        "unique_corpora": len(recipes),
        "validated_cells": len(inventory),
        "commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "exporter_sha256": sha(Path(__file__).read_bytes()),
        "corpus_exporter_sha256": sha((PACKAGE / "src/bin/export_inputs.rs").read_bytes()),
        "production_source_changed": False,
        "measurement_repeated": False,
    }
    (output / "inputs.json").write_text(json.dumps(recipes, indent=2) + "\n")
    provenance_path.write_text(json.dumps(provenance, indent=2) + "\n")
    print(f"Materialized {len(recipes)} exact source corpora for {len(inventory)} canonical cells")


if __name__ == "__main__":
    main()
