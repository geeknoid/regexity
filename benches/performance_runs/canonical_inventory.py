#!/usr/bin/env python3
"""Inventory existing contracts without inventing pattern/input cross products.

Baseline engine records, historical operation cells, and subsequently declared
extensions have distinct grains. Native contracts remain native: a compiler,
forced backend, set, bytes, replacement, or streaming benchmark is not replaced
by a generic four-operation Rust matcher.
"""

import argparse
from collections import Counter, defaultdict
import gzip
from functools import lru_cache
import json
from pathlib import Path
import re
import subprocess
import tomllib

from family_replay import ROOT, load, materialize, save, sha


HERE = Path(__file__).resolve().parent
BENCHES = ROOT / "crates/regexity/benches"
PIN = "1f46101dcaaa9fbea8a93d346768ffc6838b0c8c"
STRUCTURAL_OWNER = "01a142e2-a835-74ea-84cf-e04ef1bc7b93"
PATCHES = "01a142d8-b5ad-7274-a3a5-409d217b6666"
P12_OWNERS = (
    "01a142d7-3cbc-762e-8da8-353fbd58af03",
    "01a142d7-8768-72c5-952a-5ad602882959",
    "01a142d7-cc25-733e-b4cf-20fdfae88343",
)
SUITE_OWNERS = {
    "sherlock": "01a142cf-54da-7596-91c1-ecd3417ca39d",
    "stress_gungraun": "01a142cf-9d23-775c-86b2-f058b7049de2",
    "regime_matrix": "01a142cf-e395-71c9-8531-01ecaa4b66b8",
    "performance": "01a142cf-e395-71c9-8531-01ecaa4b66b8",
    "features": "01a142d8-606d-72e3-8b76-f45df8c167a4",
    "count_family_attribution": "01a142d8-16ba-7083-8dde-ca01e199ecf2",
    "pike_count_attribution": "01a142e0-7aad-716c-ae3f-3b7128615f7b",
    "pike_attribution": "01a142e0-7aad-716c-ae3f-3b7128615f7b",
    "pike_geometric": "01a142e0-7aad-716c-ae3f-3b7128615f7b",
    "cps_bound_geometric": "01a142e0-c7a2-703f-bb93-857a0d3e78e3",
}
# Historical family names are preserved instead of being merged by guesswork.
FAMILY_OWNERS = {
    "structural": STRUCTURAL_OWNER,
    "literal": "01a1433a-94a4-7503-a1b3-ca6d4754a64b",
    "literal_count": "01a1433a-94a4-7503-a1b3-ca6d4754a64b",
    "literal_operation_extension": "01a1433a-94a4-7503-a1b3-ca6d4754a64b",
    "word_set": "01a1433a-94a4-7503-a1b3-ca6d4754a64b",
    "few_unicode": "01a1433a-94a4-7503-a1b3-ca6d4754a64b",
    "delivered_few_literals": "01a1433a-94a4-7503-a1b3-ca6d4754a64b",
    "anchors": "01a1430d-3bf9-75b1-9d2b-dec368de87be",
    "anchors_heldout": "01a1430d-3bf9-75b1-9d2b-dec368de87be",
    "bounded": "01a142c4-965b-700a-87b9-f4616d8bb88c",
    "captures": "01a14374-6bff-7442-aa82-841178ff7f77",
    "delimiter": "01a142f6-84e9-75e2-8297-b7ad28485d39",
    "unicode": "01a1430f-734f-7630-a1ca-6a07484adec7",
    "unicode_first_ops": "01a1430f-734f-7630-a1ca-6a07484adec7",
    "delivered_unicode": "01a1430f-734f-7630-a1ca-6a07484adec7",
    "delivered_onepass": "01a142f6-84e9-75e2-8297-b7ad28485d39",
    "delivered_p20": "01a142fe-5948-74aa-a844-77112e9d6485",
    "delivered_fixed_segments": STRUCTURAL_OWNER,
}
LITERALS = re.compile(
    r'//[^\n]*|/\*.*?\*/|(?:br|r)(?P<hashes>#{0,255})"(?P<raw>.*?)"(?P=hashes)'
    r'|(?P<cooked>b?"(?:\\.|[^"\\])*")', re.DOTALL
)


def decode_rust(token):
    """Decode a Rust UTF-8 string literal, not Python's different escape syntax."""
    text = token[1:-1]
    result = []
    at = 0
    simple = {"n": "\n", "r": "\r", "t": "\t", "0": "\0",
              "\\": "\\", '"': '"', "'": "'"}
    while at < len(text):
        if text[at] != "\\":
            result.append(text[at])
            at += 1
            continue
        at += 1
        escape = text[at]
        at += 1
        if escape in simple:
            result.append(simple[escape])
        elif escape == "x":
            result.append(chr(int(text[at:at + 2], 16)))
            at += 2
        elif escape == "u" and text[at] == "{":
            end = text.index("}", at)
            result.append(chr(int(text[at + 1:end].replace("_", ""), 16)))
            at = end + 1
        elif escape == "\n":
            while at < len(text) and text[at].isspace():
                at += 1
        else:
            raise ValueError(f"unsupported Rust string escape: {escape!r}")
    return "".join(result)


def source_catalog():
    sources = {}
    memberships = defaultdict(list)
    directories = (BENCHES, ROOT / "crates/regexity_bench_corpus",
                   ROOT / "tools/expression-bench")
    for directory in directories:
        for path in sorted(directory.rglob("*")):
            if (not path.is_file() or path.suffix not in (".rs", ".sh", ".py", ".tsv")
                    or any(part in ("target", "__pycache__") for part in path.parts)):
                continue
            relative = str(path.relative_to(ROOT))
            data = path.read_bytes()
            sources[relative] = {"sha256": sha(data), "bytes": len(data)}
            if path.suffix != ".rs":
                continue
            text = data.decode("utf-8")
            for match in LITERALS.finditer(text):
                if match["raw"] is not None:
                    value = match["raw"]
                elif match["cooked"] and not match["cooked"].startswith("b"):
                    value = decode_rust(match["cooked"])
                else:
                    continue
                memberships[sha(value.encode())].append({
                    "path": relative, "line": text.count("\n", 0, match.start()) + 1,
                    "kind": "exact_source_literal_not_inferred_runtime_case",
                })
    return sources, memberships


def measurements():
    return {
        "baseline_regexity_ir": None, "current_regex_ir": None,
        "final_regexity_ir": None, "parity": "not_run",
        "status": "unmeasured",
    }


def target_catalog(sources, baseline):
    package = tomllib.loads((ROOT / "crates/regexity/Cargo.toml").read_text())
    suites = {key.partition("/")[0] for key in baseline["counts"]}
    axes = {"memory": "peak_live_heap_bytes", "compile_time": "generated_code_size",
            "batch_economics": "downstream_build_and_generated_code_size",
            "command_gungraun": "measurement_adapter_not_independent_cases"}
    return [{
        "name": target["name"], "required_features": target.get("required-features", []),
        "source": "crates/regexity/benches/" + target["name"] + ".rs",
        "source_sha256": sources["crates/regexity/benches/" + target["name"] + ".rs"]["sha256"],
        "axis": axes.get(target["name"], "native_matching_or_compilation_contract"),
        "has_direct_baseline_suite": target["name"] in suites,
        "inventory_status": ("finite_source_axes_export" if target["name"] in
                             ("memory", "compile_time", "batch_economics")
                             else "adapter_only" if target["name"] == "command_gungraun"
                             else "specialist_source_manifest"),
    } for target in package["bench"]]


def native_records(baseline, sources):
    cells = []
    p12_pairs = sorted({key.rsplit("/", 1)[0] for key in baseline["counts"]
                        if key.startswith("p12_family_attribution/")})
    pair_indices = {key: index for index, key in enumerate(p12_pairs)}
    for key, ir in baseline["counts"].items():
        suite, _, case = key.partition("/")
        descriptor = baseline["descriptors"][key]
        source_paths = [path for path in sources if Path(path).stem == suite]
        if suite == "features":
            source_paths.append("crates/regexity/benches/feature_cases.rs")
        elif suite == "sherlock":
            source_paths.append("crates/regexity/benches/suite.rs")
        recipe = {
            "kind": "native_benchmark_contract", "suite": suite, "key": key,
            "descriptor": descriptor,
            "sources": {path: sources[path] for path in sorted(set(source_paths))},
            "driver": "crates/regexity/benches/instruction_baseline.py",
            "warning": "Original source contract; never substitute generic operations or subtraction.",
        }
        compiler = suite == "codegen" or case.startswith("codegen/")
        cell = {
            "id": "baseline/" + key, "coverage": "canonical_existing",
            "grain": "native_engine_record", "family": suite,
            "source": "crates/regexity/benches/instruction_baseline.json",
            "native_key": key, "native_descriptor": descriptor,
            "operation": "compilation" if compiler else "native_source_contract",
            "regime": case, "pattern": None, "pattern_sha256": None,
            "input_recipe": None, "input_sha256": None,
            "native_recipe": recipe,
            "native_recipe_sha256": sha(json.dumps(recipe, sort_keys=True).encode()),
            "historical_ir": ir,
            "historical_tool": baseline["environments"][suite],
            "measurement_owner": SUITE_OWNERS.get(suite, PATCHES),
            "resolution_status": "awaiting_native_source_case_manifest",
            **measurements(),
        }
        if suite == "p12_family_attribution":
            pair_id = key.rsplit("/", 1)[0]
            pair_index = pair_indices[pair_id]
            cell.update(canonical_pair_id=pair_id, canonical_pair_index=pair_index,
                        canonical_shard=pair_index % 3,
                        measurement_owner=P12_OWNERS[pair_index % 3])
        cells.append(cell)
    return cells


def current_p12_records():
    """Register current source jobs separately from the historical baseline registry."""
    import p12_replay
    bindings = {str(path.relative_to(ROOT)): sha(path.read_bytes()) for path in
                (p12_replay.SOURCE, p12_replay.CORE_RECIPE, p12_replay.MISS_RECIPE)}
    return [
        dict(cell, family="p12_family_attribution",
             coverage="canonical_existing_source_contract", grain="native_engine_record",
             source=str(p12_replay.SOURCE.relative_to(ROOT)),
             source_recipe_sha256=bindings, iterations=1, status="unmeasured",
             measurement_owner=None, ownership_status="needs_explicit_claim")
        for shard in range(3) for cell in p12_replay.inventory(shard)
    ]


def register_current_p12(cells):
    by_id = {cell["id"]: cell for cell in cells}
    for current in current_p12_records():
        previous = by_id.get(current["id"])
        if previous is None:
            cells.append(current)
            continue
        for field in ("native_key", "native_contract", "native_descriptor", "operation",
                      "variant", "input_sha256", "input_bytes", "source_recipe_sha256"):
            if previous.get(field) != current[field]:
                raise ValueError(f"registered current P12 contract differs: {current['id']}: {field}")


def register_current_operation_calibrations(cells):
    """Extend the retained operation suite with its current calibration regions."""
    suite = "operation_attribution_gungraun"
    existing = [cell for cell in cells if cell["family"] == suite]
    if not existing:
        return
    source = ROOT / f"crates/regexity/benches/{suite}.rs"
    registration = re.search(r"benchmarks\s*=\s*(.*?)\s*\);", source.read_text(), re.S)
    if registration is None:
        raise ValueError("operation attribution benchmark registration is missing")
    names = [name.strip() for name in registration[1].split(",") if name.strip()]
    if len(set(names)) != len(names) or any(
            not re.fullmatch(r"[a-z][a-z0-9_]*", name) for name in names):
        raise ValueError("ambiguous operation attribution benchmark registration")
    retained = {cell["native_key"].split("/")[-2] for cell in existing}
    if not retained <= set(names):
        raise ValueError("retained operation attribution region is absent from current source")
    binding = {str(source.relative_to(ROOT)): sha(source.read_bytes())}
    for name in names:
        if name in retained:
            continue
        match = re.fullmatch(r"(dfa|onepass)_(class_)?([1-9])_is_match", name)
        if match is None:
            raise ValueError(f"unmapped current operation attribution region: {name}")
        groups = int(match[3])
        pattern = r"\A" + ("([a-z])" * groups if match[2]
                            else "".join(f"({letter})" for letter in "abcdefgh"[:groups]))
        data = "abcdefghi"[:groups].encode()
        backend = "Dfa" if match[1] == "dfa" else "OnePass"
        key = f"{suite}/{suite}::operation_attribution::{name}/{name}/-"
        recipe = {
            "kind": "native_benchmark_contract", "suite": suite, "key": key,
            "sources": binding, "pattern": pattern, "force_backend": backend,
            "operation": "is_match", "iterations": 1024,
            "input_recipe": {"kind": "text", "text": data.decode()},
            "reduction": "sum of bool converted to usize",
            "reference": "independent same-operation regex arm remains unmeasured",
        }
        cells.append({
            "id": f"source-current/{suite}/{name}", "family": suite,
            "coverage": "canonical_existing_source_contract", "grain": "native_engine_record",
            "source": str(source.relative_to(ROOT)), "source_recipe_sha256": binding,
            "native_key": key, "native_recipe": recipe,
            "native_recipe_sha256": sha(json.dumps(recipe, sort_keys=True).encode()),
            "operation": "is_match", "regime": name, "dialect": "Rust",
            "pattern": pattern, "pattern_sha256": sha(pattern.encode()),
            "force_backend": backend, "iterations": 1024,
            "input_recipe": recipe["input_recipe"],
            "input_sha256": sha(data), "input_bytes": len(data),
            "reference_status": "unmeasured_independent_reference",
            "resolution_status": "current_source_registration",
            **measurements(),
        })


def heldout_records(report, patterns, membership):
    cells = []
    for original in report["cells"]:
        cell = dict(original)
        pattern_hash = sha(cell["pattern"].encode())
        patterns.setdefault(pattern_hash, cell["pattern"])
        membership[pattern_hash].append({"kind": "historical_operation_cell", "id": cell["id"]})
        recipe = report["inputs"][cell["input_recipe_ref"]]
        data = materialize(recipe)
        if sha(data) != cell["input_sha256"] or len(data) != cell["input_bytes"]:
            raise ValueError(f"heldout input integrity mismatch: {cell['id']}")
        cell.update(
            id="heldout/" + cell["id"], coverage="canonical_existing",
            grain="operation_cell", pattern_sha256=pattern_hash,
            input_recipe_sha256=sha(json.dumps(recipe, sort_keys=True).encode()),
            historical_regexity_ir=cell.pop("baseline_regexity_ir"),
            historical_parity=cell.pop("baseline_parity"),
            historical_status=cell.pop("baseline_status"),
            historical_evidence=cell.pop("baseline_evidence"),
            measurement_owner=FAMILY_OWNERS.get(cell["family"]),
            ownership_status="claimed" if cell["family"] in FAMILY_OWNERS else "needs_explicit_claim",
            resolution_status="exact_pattern_and_input_recipe",
            **measurements(),
        )
        cells.append(cell)
    return cells


def load_reports(paths, specifications):
    reports = [(str(path.resolve().relative_to(ROOT)), path.read_bytes()) for path in paths]
    for spec in specifications:
        ref, path = spec.split(":", 1)
        commit = subprocess.check_output(["git", "rev-parse", ref], cwd=ROOT, text=True).strip()
        origin = commit + ":" + path
        reports.append((origin, subprocess.check_output(["git", "show", origin], cwd=ROOT)))
    return reports


@lru_cache(maxsize=None)
def source_hash(reference, path):
    return sha(subprocess.check_output(["git", "show", reference + ":" + path], cwd=ROOT))


def pinned_source_hash(path):
    return source_hash(PIN, path)


def normalize_staged_report(report, approved_combined_source_ref=None):
    stage = report.get("stage", report.get("comparison_stage"))
    if stage not in ("candidate", "final"):
        return None
    if report.get("schema") == "regexity-p12-native-v2":
        from p12_replay import validate_current_report
        validate_current_report(report)
    context = (report.get("native_source_identity") or report.get("source_identity")
               or report.get("identity"))
    corpus = ("corpus_batch_measure.py" in report.get("driver_sha256", {})
              and report.get("schema") == "regexity-cell-results-v1")
    if corpus:
        context = {key: report.get(key) for key in (
            "stage", "production_ref", "production_fingerprint", "expected_source_fingerprint",
            "approved_combined_source_ref", "source_sha256", "tools", "driver_sha256",
            "environment", "collection_options", "resource_partitions", "collection",
            "manifest_sha256", "measurement", "scope", "expression_index_filter",
            "partition_index", "partition_count", "shard_index", "shard_count",
            "ownership", "source_unchanged")}
    elif context is None and report.get("provenance", {}).get("frozen_production_ref"):
        context = report["provenance"]
    if context is None:
        return None
    if context.get("stage", context.get("comparison_stage", stage)) != stage:
        raise ValueError("staged native report and frozen collection stage differ")
    if report.get("schema") not in (
            "regexity-cell-results-v1", "regexity-native-pike-count-v1",
            "regexity-native-existing-pike-v1", "regexity-p12-native-v1", "regexity-p12-native-v2",
            "regexity-native-batch-stages-v2", "regexity-native-inventory-gap-stages-v2"):
        raise ValueError("unknown staged native evidence protocol")
    measurement = report.get("measurement", report.get("provenance", {}).get("measurement"))
    if not isinstance(measurement, str) or not measurement:
        raise ValueError("staged native evidence lacks its measurement definition")
    reference = context.get("production_ref", context.get("frozen_production_ref"))
    fingerprint = context.get("production_fingerprint", context.get("source_fingerprint_sha256"))
    expected = context.get("expected_source_fingerprint",
                           context.get("expected_source_fingerprint_sha256"))
    if not isinstance(reference, str) or not re.fullmatch(r"[0-9a-f]{40}", reference):
        raise ValueError("staged native evidence lacks a full committed production pin")
    if not fingerprint or fingerprint != expected:
        raise ValueError("staged native expected production fingerprint differs")
    if stage == "final" and (
            approved_combined_source_ref != reference
            or context.get("approved_combined_source_ref") != reference):
        raise ValueError("final evidence requires explicit matching operator approval on import")
    from pike_native import PRODUCTION
    source_map = context["source_sha256"]
    production = {name: value for name, value in source_map.items()
                  if any(name == path or name.startswith(path + "/") for path in PRODUCTION)}
    expected_paths = set(subprocess.check_output(
        ["git", "ls-tree", "-r", "--name-only", reference, "--", *PRODUCTION],
        cwd=ROOT, text=True).splitlines())
    if corpus:
        expected_paths = {path for path in expected_paths if path.startswith("crates/")}
        actual_paths = {path for path in production if path.startswith("crates/")}
    else:
        actual_paths = set(production)
    if actual_paths != expected_paths:
        raise ValueError("staged native production source path set differs from its pin")
    for name, value in production.items():
        if source_hash(reference, name) != value:
            raise ValueError(f"staged native source differs from its pin: {name}")
    hashed = ({name: value for name, value in production.items() if name.startswith("crates/")}
              if corpus else production)
    if sha(json.dumps(hashed, sort_keys=True, separators=(",", ":")).encode()) != fingerprint:
        raise ValueError("staged native production map differs from its recorded fingerprint")
    rows = report["cells"]
    rows = list(rows.values()) if isinstance(rows, dict) else rows
    normalized = []
    context_hash = sha(json.dumps(context, sort_keys=True).encode())
    prefix = "family_candidate" if stage == "candidate" else "final"
    for original in rows:
        row = dict(original)
        ours = row.get(prefix + "_regexity_ir", row.get("family_candidate_ir")
                       if stage == "candidate" else None)
        other = row.get(prefix + "_reference_ir", row.get(prefix + "_current_regex_ir",
                       row.get("current_regex_ir") if ours is not None else None))
        records = row.get(prefix + "_raw_profiles", row.get(prefix + "_profiles",
                          row.get("engine_profiles", row.get("native_profiles"))))
        if records is None:
            evidence = row.get("evidence", {})
            records = ({"regexity": evidence, "reference": row.get("reference_evidence", {})}
                       if any(key in evidence for key in ("sha256", "profile_sha256")) else evidence)
        executable = row.get(prefix + "_executable", row.get("executable_record", {}))
        binary = (row.get(prefix + "_executable_sha256") or row.get("executable_sha256")
                  or executable.get("sha256")
                  or context.get("binary_sha256"))
        provenance = dict(row.get(prefix + "_provenance") or row.get("provenance") or {})
        provenance.update(
            measurement=measurement, production_ref=reference,
            production_fingerprint=fingerprint,
            source_identity_sha256=context_hash,
        )
        if binary:
            provenance["executables"] = {"native": binary}
        hashes = {engine: value.get("sha256", value.get("profile_sha256"))
                  for engine, value in records.items() if isinstance(value, dict)
                  and value.get("sha256", value.get("profile_sha256"))}
        if hashes:
            provenance["profile_sha256"] = hashes
        if (ours is not None and other is not None
                and len(provenance.get("profile_sha256", {})) < 2):
            raise ValueError(f"staged native comparison lacks both engine profiles: {row['id']}")
        for engine, value in records.items():
            metric = other if engine in ("reference", "current_regex") else ours
            if (metric is not None and isinstance(value, dict) and value.get("Ir") is not None
                    and metric != value["Ir"]):
                raise ValueError(f"staged native scalar/profile instructions differ: {row['id']}")
        row.update({prefix + "_regexity_ir": ours, prefix + "_reference_ir": other,
                    "provenance": provenance,
                    "status": row.get(prefix + "_status", row.get("status")),
                    "parity": row.get(prefix + "_parity", row.get("parity"))})
        normalized.append(row)
    return dict(report, stage=stage, cells=normalized, validated_source_identity={
        key: value for key, value in context.items() if key not in ("cells", "inputs")})


def normalize_family_report(report, approved_combined_source_ref=None):
    staged = normalize_staged_report(report, approved_combined_source_ref)
    if staged is not None:
        return staged
    report.pop("validated_source_identity", None)
    schema = report.get("schema")
    batch = schema == 1 and report.get("suite") == "batch_economics"
    native_cells = schema == "regexity-cell-results-v1" and report.get("baseline_ref")
    family_staged = (schema == "regexity-cell-results-v1"
                     and report.get("baseline_source_sha256") and report.get("stage") == "final")
    if schema not in ("regexity-sherlock-results-v1", "regexity-native-count-family-v1",
                      "regexity-exact-suite-cells-v1", "regexity-dfa-capture-evidence-v1",
                      "regexity-source-model-v1") and not (batch or native_cells or family_staged):
        return report
    shared = report.get("provenance", {})
    pin = (report.get("baseline_matcher_commit") or report.get("baseline_commit")
           or report.get("baseline_production_pin") or shared.get("baseline_matcher_commit")
           or shared.get("baseline_commit") or report.get("baseline_ref")
           or report.get("baseline_source"))
    if pin != PIN:
        raise ValueError(f"family baseline pin differs: {schema}")
    rows = report["cells"]
    if isinstance(rows, dict):
        rows = list(rows.values())
    source_incomplete = (
        native_cells and rows
        and all(row.get("source_contract") == "cps-bound" for row in rows)
        and not any(path.startswith("crates/regexity/src/")
                    for path in report.get("source_sha256", {}))
    )
    if schema == "regexity-sherlock-results-v1":
        if report.get("production_sources_equal_baseline") is not True:
            raise ValueError("Sherlock baseline production certification missing")
    else:
        if schema == "regexity-dfa-capture-evidence-v1":
            source_sets = report["source_sets"]
            fingerprints = {row["baseline_provenance"]["source_sha256"] for row in rows}
            production_maps = [source_sets[key]["source_sha256"] for key in fingerprints]
        elif native_cells and report.get("source_reports"):
            headers = report["source_reports"].values()
            if any(header["baseline_ref"] != PIN for header in headers):
                raise ValueError("native source report baseline differs")
            production_maps = [header["source_sha256"] for header in headers]
        elif family_staged:
            production_maps = [report["baseline_source_sha256"]]
        else:
            production_maps = [report["source_sha256"] if batch or native_cells
                               else shared["source_sha256"]]
        for production in production_maps:
            paths = [path for path in production if "/src/" in path
                     and path.startswith(("crates/regexity/", "crates/regexity_macros/",
                                          "crates/regexity_macros_impl/"))
                     and path.endswith(".rs")]
            if not paths:
                if source_incomplete:
                    continue
                raise ValueError("family production source fingerprints missing")
            for path in paths:
                if pinned_source_hash(path) != production[path]:
                    raise ValueError(f"family baseline source differs: {path}")
    for row in rows:
        if family_staged:
            row["coverage"] = {
                "original": "canonical_existing",
                "operation_extension": "declared_extension",
                "new_semantic_heldout": "semantic_contract_extension",
            }[row["membership"]]
            row["family_candidate_measurement"] = {
                "regexity_ir": row.pop("final_regexity_ir"),
                "reference_ir": row["current_regex_ir"],
                "provenance": row["provenance"],
                "parity": row.get("parity"), "status": row["status"],
            }
            row.update(
                provenance=row["baseline_provenance"],
                current_regex_ir=row["baseline_current_regex_ir"],
                status=row["baseline_status"], parity=row["baseline_parity"],
                parity_evidence=row.get("baseline_setup_evidence"),
            )
        elif schema == "regexity-dfa-capture-evidence-v1":
            row["coverage"] = ("canonical_existing" if row["family"] == "captures"
                               else "semantic_contract_extension")
            row["measurement_owner"] = FAMILY_OWNERS["captures"]
            row["family_candidate_measurement"] = {
                "regexity_ir": row.pop("final_regexity_ir"),
                "reference_ir": row["current_regex_ir"],
                "provenance": row["candidate_provenance"],
                "parity": row.get("parity"),
                "status": row.get("candidate_status", row["status"]),
            }
            row["provenance"] = row["baseline_provenance"]
        elif native_cells:
            if (report.get("source_reports") and not row.get("evidence_report")
                    and any(row.get(key) is not None for key in
                            ("baseline_regexity_ir", "current_regex_ir"))):
                raise ValueError(f"measured native source header missing: {row['id']}")
            header = (report["source_reports"][row["evidence_report"]]
                      if report.get("source_reports") and row.get("evidence_report")
                      else report)
            row["provenance"] = row.get("baseline_provenance") or row.get("provenance") or dict(
                header.get("tools", {}), measurement=header["measurement"],
                source_sha256=(sha(json.dumps(header["source_sha256"], sort_keys=True).encode())
                               if header.get("source_sha256") else None),
                executables={"native": row["executable_sha256"]}
                if row.get("executable_sha256") else {},
                profile_sha256={engine: value["sha256"]
                                for engine, value in row.get("raw_profiles", {}).items()},
            )
        elif batch:
            row["id"] = row["key"]
            row["operation"] = row["operation"].lower()
            profiles = {"regexity": row["baseline_regexity"]["profile_sha256"],
                        "reference": row["current_regex"]["profile_sha256"]}
            row["provenance"] = dict(
                report["tools"], measurement=report["measurement"], profile_sha256=profiles,
                source_sha256=sha(json.dumps(report["source_sha256"], sort_keys=True).encode()),
                engine_versions=report["engine_versions"],
            )
        elif schema == "regexity-source-model-v1":
            row["provenance"] = dict(
                shared, profile_sha256={
                    engine: value["profile_sha256"]
                    for engine, value in row["profiles"].items()},
                executables={},
            )
        elif schema != "regexity-sherlock-results-v1":
            profiles = (row.get("profiles", {}) if schema == "regexity-exact-suite-cells-v1"
                        else {"regexity": row.get("regexity_profile", {}),
                              "reference": row.get("reference_profile", {})})
            row["provenance"] = {
                key: value for key, value in shared.items()
                if key in ("matcher_commit", "rustc", "cargo", "valgrind", "gungraun_runner",
                           "lock_sha256", "engine_versions", "measurement")
            }
            row["provenance"].update(
                measurement=report["measurement"],
                source_sha256=sha(json.dumps(shared["source_sha256"], sort_keys=True).encode()),
                profile_sha256={key: value["sha256"] for key, value in profiles.items()
                                if value.get("sha256")},
                executables={"native": shared["executable_sha256"]}
                if shared.get("executable_sha256") else {},
            )
        if row.get("operation") == "compilation":
            row["compiler_baseline_ir"] = row.pop("baseline_regexity_ir", None)
            row["compiler_reference_ir"] = row.pop("current_regex_ir", None)
        elif (source_incomplete or not row["provenance"].get("executables")) and (
                any(row.get(key) is not None for key in
                    ("baseline_regexity_ir", "current_regex_ir"))):
            row["reported_named_region_counters"] = {
                key: row.pop(key) for key in ("baseline_regexity_ir", "current_regex_ir")
                if row.get(key) is not None}
            row["provenance_status"] = ("missing_production_source_map" if source_incomplete
                                        else "missing_executable_fingerprint")
            row["status"] = "measured_provenance_incomplete"
        row["baseline_production_identical_to_pin"] = not source_incomplete
    return dict(report, stage="baseline", baseline_matcher_commit=PIN, cells=rows)


def normalize_report(report, approved_combined_source_ref=None):
    """Adapt only known native evidence schemas, retaining their exact contracts."""
    staged = normalize_staged_report(report, approved_combined_source_ref)
    if staged is not None:
        return staged
    schema = report.get("schema")
    if schema == "regexity-p12-native-v2":
        from p12_replay import validate_current_report
        validate_current_report(report)
    p12 = schema in ("regexity-p12-native-v1", "regexity-p12-native-v2")
    if not p12 and schema not in ("regexity-native-pike-count-v1",
                      "regexity-native-existing-pike-v1", "regexity-native-residual-v1"):
        return normalize_family_report(report, approved_combined_source_ref)
    pin = (report.get("baseline_matcher_commit") or report.get("required_baseline_matcher")
           or report.get("required_baseline"))
    if pin != PIN:
        raise ValueError(f"native report baseline differs: {schema}")
    shared = dict(report.get("provenance", {}))
    shared["measurement"] = report["measurement"]
    if p12 or schema == "regexity-native-residual-v1":
        unchanged = (report.get("production_source_unchanged")
                     if p12
                     else shared.get("production_baseline_unchanged"))
        if unchanged is not True:
            raise ValueError("native production fingerprint changed during collection")
        production = report.get("production_source_sha256", shared.get("production_source_sha256"))
        paths = [path for path in production if "/src/" in path
                 or path in ("crates/regexity/Cargo.toml", "crates/regexity_macros/Cargo.toml",
                             "crates/regexity_macros_impl/Cargo.toml")]
        if not paths:
            raise ValueError("native production source fingerprint is empty")
        for path in paths:
            if pinned_source_hash(path) != production[path]:
                raise ValueError(f"native production differs from baseline: {path}")
        shared["production_source_sha256"] = sha(json.dumps(production, sort_keys=True).encode())
        if p12:
            shared.update(tool=report["tool"], engine_versions=report["engine_versions"],
                          harness_source_sha256=report["harness_source_sha256"])
    elif shared.get("production_diff_sha256") != sha(b""):
        raise ValueError("Pike production differs from required baseline")
    rows = report["cells"]
    if isinstance(rows, dict):
        rows = list(rows.values())
    for row in rows:
        if row.get("status") == "transferred_to_specialist":
            continue
        provenance = dict(shared)
        if p12:
            profiles = {"regexity": row.get("profile_sha256"),
                        "reference": row.get("reference_profile_sha256")}
            binary = row.get("executable_sha256")
        elif schema == "regexity-native-pike-count-v1":
            profiles = {
                "regexity": (row.get("evidence") or {}).get("profile_sha256"),
                "reference": (row.get("reference_evidence") or {}).get("profile_sha256"),
            }
            binary = shared.get("binary_sha256")
        elif schema == "regexity-native-existing-pike-v1":
            profiles = {engine: value["sha256"]
                        for engine, value in row.get("evidence", {}).items()}
            binary = shared.get("binary_sha256")
        else:
            profiles = {engine: value["sha256"]
                        for engine, value in row.get("native_profiles", {}).items()}
            binary = shared.get("executable_sha256")
            if row.get("native_iterations") is not None:
                row["iterations"] = row["native_iterations"]
        provenance.update(profile_sha256={key: value for key, value in profiles.items() if value},
                          executables={"native": binary} if binary else {})
        row["provenance"] = provenance
        row["baseline_production_identical_to_pin"] = True
    return dict(report, stage="baseline", baseline_matcher_commit=PIN,
                cells=[row for row in rows if row.get("status") != "transferred_to_specialist"])


def merge_results(cells, reports, approved_combined_source_ref=None, source_contexts=None,
                  selected_rows=None):
    by_id = {cell["id"]: cell for cell in cells}
    by_native = {cell["native_key"]: cell for cell in cells if cell.get("native_key")}
    sources = {}
    for origin, raw in reports:
        report = normalize_report(json.loads(
            gzip.decompress(raw) if raw.startswith(b"\x1f\x8b") else raw),
            approved_combined_source_ref)
        stage = report["stage"]
        if stage not in ("baseline", "candidate", "final"):
            raise ValueError(f"unknown measurement stage in {origin}: {stage}")
        if stage == "final" and not report.get("validated_source_identity"):
            raise ValueError("unguarded final reports cannot populate combined-final counters")
        sources[origin] = sha(raw)
        if source_contexts is not None and report.get("validated_source_identity") is not None:
            source_contexts[origin] = report["validated_source_identity"]
        for row in report["cells"]:
            if selected_rows is not None and selected_rows.get(row["id"]) != origin:
                continue
            targets = {}
            for candidate in (row["id"], "source/" + row["id"], "heldout/" + row["id"]):
                if candidate in by_id:
                    targets[candidate] = by_id[candidate]
            keys = row.get("baseline_keys", list(row.get("native_keys", {}).values()))
            if row.get("native_key") in by_native:
                keys = [*keys, row["native_key"]]
            for key in keys:
                if key not in by_native:
                    raise ValueError(f"result names an unknown native key: {key}")
                targets[by_native[key]["id"]] = by_native[key]
            if not targets:
                raise ValueError(f"result has no canonical contract: {origin}: {row['id']}")
            metric = "family_candidate_regexity_ir" if stage == "candidate" else f"{stage}_regexity_ir"
            comparator = ("current_regex_ir" if stage == "baseline" else
                          "family_candidate_reference_ir" if stage == "candidate" else "final_reference_ir")
            values = {name: row[name] for name in (metric, comparator)
                      if row.get(name) is not None}
            provenance = row.get("provenance", report.get("provenance", {}))
            if provenance and row.get("profile_sha256"):
                provenance = dict(provenance, profile_sha256=row["profile_sha256"])
            if values:
                for name, value in values.items():
                    if not isinstance(value, int) or isinstance(value, bool) or value < 0:
                        raise ValueError(f"invalid named-region counter: {row['id']}: {name}")
                description = provenance.get("measurement", "").lower()
                if "gungraun" not in description or "no subtraction" not in description:
                    raise ValueError(f"named-region provenance missing: {row['id']}")
                if not provenance.get("profile_sha256") or not provenance.get("executables"):
                    raise ValueError(f"raw profile/executable hashes missing: {row['id']}")
                if stage == "baseline" and not (
                        row.get("baseline_production_identical_to_pin") is True
                        and report.get("baseline_matcher_commit") == PIN):
                    raise ValueError(f"baseline production pin certification missing: {row['id']}")
            for cell in targets.values():
                for name in ("pattern", "patterns", "input_sha256", "input_bytes",
                             "operation", "iterations", "native_iterations", "flags", "dialect",
                             "native_contract", "variant", "force_backend", "force_operation",
                             "source_contract"):
                    if row.get(name) is not None and cell.get(name) is not None:
                        if row[name] != cell[name]:
                            raise ValueError(f"measurement contract differs: {cell['id']}: {name}")
                if values and ((row.get("pattern") is None and not row.get("patterns"))
                               or not row.get("input_sha256")):
                    raise ValueError(f"measured contract lacks exact pattern/input: {row['id']}")
                if stage == "candidate":
                    cell.setdefault("family_candidate_measurements", {})[origin] = {
                        "regexity_ir": row.get(metric), "reference_ir": row.get(comparator),
                        "provenance": provenance, "status": row.get("status"),
                        "parity": row.get("parity"),
                        "compile_outcome": row.get("family_candidate_compile_outcome"),
                        "actual_backend_variant": row.get("actual_backend_variant"),
                        "diagnostic_kind": row.get("diagnostic_kind"),
                        "executable_sha256": row.get("family_candidate_executable_sha256"),
                        "build_indexes": row.get("family_candidate_build_indexes"),
                        "executable_attestation": row.get("executable_attestation"),
                        "profiles": row.get("family_candidate_raw_profiles",
                                            row.get("family_candidate_profiles")),
                       "measurement_commit": row.get("family_candidate_measurement_commit"),
                       "collection_options": row.get("measurement_collection_options"),
                       "parity_evidence": row.get("family_candidate_parity_evidence",
                                                 row.get("parity_evidence")),
                    }
                    continue
                evidence = {
                    "source": origin, "source_sha256": sources[origin], "row_id": row["id"],
                    "status": row.get("status"), "provenance": provenance,
                    "parity": row.get("parity"), "parity_evidence": row.get("parity_evidence"),
                    "raw_evidence": row.get("raw_evidence"),
                    "baseline_production_identical_to_pin":
                        row.get("baseline_production_identical_to_pin"),
                    "reported_named_region_counters": row.get("reported_named_region_counters"),
                    "provenance_status": row.get("provenance_status"),
                    "compiler_baseline_ir": row.get("compiler_baseline_ir"),
                    "compiler_reference_ir": row.get("compiler_reference_ir"),
                }
                previous = cell.setdefault("measurement_evidence", {}).get(stage)
                if (previous is not None and previous.get("status") in (
                        "unmeasured", "resource_timeout", "collection_failure", "compile_failure",
                        "tool_failure")
                        and cell.get(metric) is None and cell.get("current_regex_ir") is None):
                    attempt = dict(previous)
                    attempt["outcome"] = {
                        name: cell[name] for name in ("reason", "watchdog", "diagnostic_tail")
                        if name in cell}
                    cell.setdefault("measurement_attempts", {}).setdefault(stage, []).append(attempt)
                    if values:
                        for name in ("reason", "watchdog", "diagnostic_tail"):
                            cell.pop(name, None)
                    previous = None
                if previous is not None and (
                        {key: value for key, value in previous.items() if value is not None}
                        != {key: value for key, value in evidence.items() if value is not None}):
                    comparable = lambda item: {
                        key: value for key, value in item.items()
                        if value is not None and key not in ("source", "source_sha256")}
                    if comparable(previous) != comparable(evidence):
                        raise ValueError(f"conflicting {stage} evidence: {cell['id']}")
                    alias = {key: evidence[key] for key in ("source", "source_sha256", "row_id")}
                    aliases = cell.setdefault("measurement_report_aliases", {}).setdefault(stage, [])
                    if alias not in aliases:
                        aliases.append(alias)
                    evidence = previous
                cell["measurement_evidence"][stage] = evidence
                if row.get("family_candidate_measurement") is not None:
                    cell.setdefault("family_candidate_measurements", {})[origin] = (
                        row["family_candidate_measurement"])
                for name, value in values.items():
                    if cell.get(name) not in (None, value):
                        raise ValueError(f"conflicting fresh counter: {cell['id']}: {name}")
                    cell[name] = value
                if stage == "baseline":
                    cell.update(status=row.get("status", "unmeasured"),
                                parity=row.get("parity", "not_run"))
                else:
                    cell.update(final_status=row.get("status", "unmeasured"),
                                final_parity=row.get("parity", "not_run"))
    return sources


def comparable_identity(cell):
    evidence = cell["measurement_evidence"]["baseline"]
    contract = {key: cell.get(key) for key in (
        "pattern", "patterns", "input_sha256", "operation", "iterations", "dialect",
        "flags", "bytes", "force_backend", "force_operation", "actual_backend_variant",
        "native_contract", "source_options", "source_contract",
    )}
    contract.update(source=evidence["source"], provenance=evidence["provenance"])
    return sha(json.dumps(contract, sort_keys=True).encode())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=HERE / "canonical_registry.json.gz")
    parser.add_argument("--expressions-output", type=Path, default=HERE / "expression_registry.json.gz")
    parser.add_argument("--seed", type=Path,
                        help="self-contained existing registry; preserves all source contracts")
    parser.add_argument("--manifest", type=Path, action="append", default=[],
                        help="additional exact native-source manifest; never a synthetic cross product")
    parser.add_argument("--git-manifest", action="append", default=[],
                        help="read an already-fetched REF:PATH manifest, without source copies")
    parser.add_argument("--results", type=Path, action="append", default=[],
                        help="join actual named-region results to existing exact contracts")
    parser.add_argument("--git-results", action="append", default=[])
    parser.add_argument("--approved-combined-source-ref",
                        help="explicit full frozen production pin required to ingest combined-final evidence")
    args = parser.parse_args()
    for path in (args.output, args.expressions_output, *args.manifest, *args.results,
                 *([args.seed] if args.seed else [])):
        if not path.resolve().is_relative_to(ROOT):
            parser.error("all paths must be inside repository")
    baseline = json.loads((BENCHES / "instruction_baseline.json").read_text())
    heldouts = json.loads((HERE / "heldouts.json").read_text())
    corpus = json.loads((ROOT / "expressions.json").read_text())
    sources, literal_membership = source_catalog()
    patterns = {}
    membership = defaultdict(list)
    cells = native_records(baseline, sources)
    cells.extend(heldout_records(heldouts, patterns, membership))
    inputs = dict(heldouts["inputs"])
    extra_sources = {}
    semantic_contracts = {}
    source_coverage = {}
    source_contexts = {}
    ownership_conflicts = []
    if args.seed:
        seed = load(args.seed)
        if seed["required_baseline_matcher"] != PIN:
            raise ValueError("seed baseline pin differs")
        cells = seed["cells"]
        inputs = seed["inputs"]
        extra_sources = dict(seed.get("additional_source_manifests", {}))
        semantic_contracts = dict(seed.get("semantic_only_contracts", {}))
        source_coverage = dict(seed.get("source_coverage_boundaries", {}))
        source_contexts = dict(seed.get("measurement_source_contexts", {}))
        ownership_conflicts = list(seed.get("ownership_conflicts", []))
        for cell in cells:
            if cell.get("family") in FAMILY_OWNERS:
                cell["measurement_owner"] = FAMILY_OWNERS[cell["family"]]
            if cell.get("pattern") is not None:
                digest = sha(cell["pattern"].encode())
                patterns.setdefault(digest, cell["pattern"])
                membership[digest].append({"kind": "seed_source_contract", "id": cell["id"]})
    register_current_p12(cells)
    register_current_operation_calibrations(cells)
    manifests = load_reports(args.manifest, args.git_manifest)
    native_by_key = {cell["native_key"]: cell for cell in cells if "native_key" in cell}
    existing_by_id = {cell["id"]: cell for cell in cells}
    for origin, raw in manifests:
        report = json.loads(gzip.decompress(raw) if raw.startswith(b"\x1f\x8b") else raw)
        if isinstance(report, list):
            report = {"cells": [{
                "id": row["canonical_id"], "family": "features",
                "grain": "native_engine_record", "coverage": "canonical_existing", **row,
            } for row in report]}
        report = normalize_report(report, args.approved_combined_source_ref)
        extra_sources[origin] = sha(raw)
        if "semantic_only" in report:
            semantic_contracts[origin] = report["semantic_only"]
        if "coverage" in report:
            source_coverage[origin] = report["coverage"]
            for snapshot_origin, coverage in report["coverage"].items():
                if not isinstance(coverage, dict):
                    continue
                for section, aliases in coverage.get("native_memberships", {}).items():
                    for alias in aliases:
                        target = next((
                            existing_by_id[prefix + alias["id"]]
                            for prefix in ("", "source/", "heldout/", "baseline/")
                            if prefix + alias["id"] in existing_by_id), None)
                        if target is None:
                            target = native_by_key.get(alias.get("native_key") or alias["id"])
                        if target is None:
                            raise ValueError(f"native snapshot has no canonical alias: {alias['id']}")
                        for field in ("pattern", "input_sha256", "operation", "iterations"):
                            if (alias.get(field) is not None
                                    and target.get(field) not in (None, "native_source_contract")
                                    and alias[field] != target[field]):
                                raise ValueError(
                                    f"native snapshot contract differs: {alias['id']}: {field}")
                        target.setdefault("family_snapshot_measurements", {})[
                            snapshot_origin + "#" + section] = {"candidate": alias["candidate"]}
        records = (list(report["cells"].values()) if isinstance(report["cells"], dict)
                   else list(report["cells"]))
        for row in report.get("static_costs", []):
            records.append(dict(
                row, grain="non_matching_metric_cell", operation="compilation",
                coverage="canonical_existing_source_contract",
                status="not_applicable_matching_ir", metric="generated_source_bytes",
                source_static_status=row["status"],
            ))
        if isinstance(report.get("coverage"), dict):
            for excluded in report["coverage"].get("excluded", []):
                records.append(dict(
                    excluded, id="source/sherlock/source-exclusion/" + excluded["name"],
                    family="sherlock", grain="blocked_source_contract",
                    coverage="canonical_source_exclusion", operation="native_source_contract",
                    pattern=None, input_recipe=None,
                    resolution_status="blocked_exact_source_pattern_unavailable",
                ))
        for key, recipe in report.get("inputs", {}).items():
            if isinstance(recipe, dict) and "input_recipe" in recipe:
                recipe = recipe["input_recipe"]
            if key in inputs and inputs[key] != recipe:
                if materialize(inputs[key]) != materialize(recipe):
                    raise ValueError(f"conflicting input recipe: {key}")
            inputs[key] = recipe
        for original in records:
            if original.get("status") == "transferred_to_specialist":
                continue
            cell = dict(original)
            if cell["id"] in native_by_key:
                cell.setdefault("native_key", cell["id"])
                cell.setdefault("grain", "native_engine_record")
            if cell.get("native_handler"):
                cell.setdefault("family", cell["id"].split("/", 1)[0])
                cell.setdefault("operation", "native_model/" + cell["model"])
                cell.setdefault("grain", "native_operation_cell")
                cell.setdefault("coverage", "canonical_existing_source_contract")
                cell.setdefault("measurement_owner", cell["owner"])
                exported = cell.get("input")
                if exported and exported.get("verified_against_native_source_input") is True:
                    cell["source_input_recipe"] = cell.get("input_recipe")
                    if "file" in exported:
                        recipe = {"kind": "file", "path": exported["file"],
                                  "sha256": exported["source_sha256"]}
                        if exported.get("utf8_lossy"):
                            recipe = {"kind": "utf8_lossy", "value": recipe}
                        if exported.get("line_start") is not None or exported.get("line_end") is not None:
                            recipe = {"kind": "lines", "value": recipe,
                                      "start": exported.get("line_start"),
                                      "end": exported.get("line_end")}
                    elif "repeat" in exported:
                        recipe = {"kind": "repeat", "count": exported["repeat"]["count"],
                                  "value": {"kind": "text", "text": exported["repeat"]["text"]}}
                    elif "text" in exported:
                        recipe = {"kind": "text", "text": exported["text"]}
                    else:
                        raise ValueError(f"unknown native exported input: {cell['id']}")
                    cell["input_recipe"] = recipe
            if cell.get("provenance") is not None:
                cell["reported_provenance_sha256"] = sha(
                    json.dumps(cell.pop("provenance"), sort_keys=True).encode())
            reported = {name: cell[name] for name in (
                "baseline_regexity_ir", "current_regex_ir", "final_regexity_ir")
                if cell.get(name) is not None}
            if reported:
                cell["unverified_reported_counters"] = reported
                cell.update(measurements())
            current_p12 = (cell.get("native_key") or "").startswith("p12-current/")
            if not current_p12 and not cell["id"].startswith(("source/", "baseline/", "heldout/")):
                cell["id"] = (("heldout/" if "heldout/" + cell["id"] in existing_by_id
                               else "source/") + cell["id"])
            contract = cell.get("coverage_class", cell.get("contract"))
            cell.setdefault("coverage", {
                "original": "canonical_existing",
                "existing_benchmark": "canonical_existing",
                "public_operation_extension": "declared_extension",
                "existing_semantic_extension": "semantic_contract_extension",
                "not_in_original_literal_set_contract": "unsupported_extension",
            }.get(contract, "source_manifest_requires_contract_classification"))
            cell.setdefault("grain", "operation_cell")
            family = cell.get("family")
            suite = cell.get("source_family", {
                "stress": "stress_gungraun", "regime": "regime_matrix"}.get(family, family))
            if cell.get("measurement_owner") is None:
                cell["measurement_owner"] = (SUITE_OWNERS.get(suite)
                                             or FAMILY_OWNERS.get(family))
            if suite == "batch_economics" and cell.get("operation") == "count":
                cell["measurement_owner"] = "01a142e9-d649-7435-a8b4-ff3f0327fc1e"
            keys = cell.get("baseline_keys", list(cell.get("native_keys", {}).values()))
            if not keys and cell.get("native_key") in native_by_key:
                keys = [cell["native_key"]]
            if cell.get("native_key") in native_by_key and original["id"].startswith("baseline/"):
                cell["grain"] = "native_engine_record"
            if (not keys and contract in ("original", "existing_benchmark")
                    and cell.get("operation") == "count" and suite in ("sherlock", "stress_gungraun")):
                name = original["id"].split("/")[1 if suite == "sherlock" else 2]
                keys = [key for key in native_by_key if key.startswith(suite + "/")
                        and key.rsplit("/", 1)[-1] == name]
            if not keys and family in ("regime", "performance") and cell.get("source_cell"):
                name = cell["source_cell"]
                if family == "regime":
                    keys = [key for key in native_by_key
                            if key.rsplit("/", 1)[0] == suite + "/" + name]
                else:
                    keys = [key for key in native_by_key
                            if key in (f"performance/performance/{engine}/{name}"
                                       for engine in ("regexity", "regex-crate"))]
            cell["baseline_keys"] = keys
            cell["source_manifest"] = origin
            if keys and contract is None:
                cell["coverage"] = "canonical_existing"
            if not current_p12 and cell["grain"] == "native_engine_record" and len(keys) == 1:
                cell["id"] = "baseline/" + keys[0]
            pattern = cell.get("pattern")
            if pattern is not None:
                digest = sha(pattern.encode())
                patterns.setdefault(digest, pattern)
                cell["pattern_sha256"] = digest
                membership[digest].append({"kind": "source_manifest_cell", "id": cell["id"]})
            for pattern in cell.get("patterns") or []:
                if not isinstance(pattern, str):
                    raise ValueError(f"native pattern set member is not a string: {cell['id']}")
                digest = sha(pattern.encode())
                patterns.setdefault(digest, pattern)
                membership[digest].append({"kind": "source_manifest_set_member", "id": cell["id"]})
            recipe = cell.get("input_recipe")
            if cell.get("input_recipe_ref") is not None and (
                    recipe is None or isinstance(recipe, str)
                    or recipe.get("kind") == "source_function"):
                if recipe is not None:
                    cell["source_input_recipe"] = recipe
                recipe = inputs[cell["input_recipe_ref"]]
                cell["input_recipe"] = recipe
            if isinstance(recipe, str):
                recipe = {"kind": "source_function", "description": recipe,
                          "corpus": cell.get("corpus")}
                cell["input_recipe"] = recipe
            if recipe is not None and recipe["kind"] == "native_p12_materialize":
                cell["native_input_recipe"] = recipe
                sample = recipe["sample"]
                length = recipe["requested_length"]
                width = len(sample.encode())
                repeat = lambda count: {"kind": "repeat", "count": count,
                                        "value": {"kind": "text", "text": "~"}}
                if recipe["density"] == "dense":
                    recipe = {"kind": "repeat", "count": length // (width + 1),
                              "value": {"kind": "text", "text": sample + "~"}}
                elif recipe["density"] == "sparse" and width <= length:
                    at = (length - width) // 2
                    recipe = {"kind": "concat", "parts": [
                        repeat(at), {"kind": "text", "text": sample}, repeat(length - at - width)]}
                else:
                    recipe = repeat(length)
                cell["input_recipe"] = recipe
            if recipe is not None:
                recipe_hash = sha(json.dumps(recipe, sort_keys=True).encode())
                cell["input_recipe_sha256"] = recipe_hash
                if recipe["kind"] == "source_function":
                    cell["resolution_status"] = "awaiting_native_input_export"
                    cell.setdefault("input_sha256", None)
                else:
                    data = materialize(recipe)
                    digest = sha(data)
                    if cell.get("input_sha256") not in (None, digest):
                        raise ValueError(f"source input integrity mismatch: {cell['id']}")
                    cell.update(input_sha256=digest, input_bytes=len(data))
                    inputs.setdefault(digest, recipe)
                    cell["input_recipe_ref"] = digest
            for key in keys:
                if key not in native_by_key:
                    raise ValueError(f"unknown canonical baseline key: {key}")
                native = native_by_key[key]
                if cell.get("family_snapshot_measurements"):
                    for field in ("pattern", "patterns", "input_sha256", "operation", "iterations",
                                  "flags", "dialect", "force_backend", "force_operation"):
                        if (native.get(field) not in (None, "native_source_contract")
                                and cell.get(field) is not None
                                and native[field] != cell[field]):
                            raise ValueError(f"native snapshot contract differs: {key}: {field}")
                    native.setdefault("family_snapshot_measurements", {}).update(
                        cell["family_snapshot_measurements"])
                    memberships = native.setdefault("family_snapshot_memberships", [])
                    for item in cell.get("family_snapshot_memberships", []):
                        if item not in memberships:
                            memberships.append(item)
                if cell.get("measurement_owner") not in (None, native["measurement_owner"]):
                    ownership_conflicts.append({
                        "native_key": key, "assigned_owner": native["measurement_owner"],
                        "secondary_manifest_owner": cell["measurement_owner"], "source": origin,
                    })
                native.update({
                    field: cell[field] for field in (
                        "pattern", "pattern_sha256", "input_recipe_ref", "input_sha256",
                        "input_bytes", "input_recipe_sha256", "operation", "matcher",
                        "iterations", "kind", "variant", "actual_backend_variant",
                        "reference_status", "historical_metric_status",
                        "patterns", "pattern_set_sha256", "flags", "reps", "input_recipe",
                        "native_contract", "native_contract_sha256", "native_family",
                        "native_input_recipe", "force_backend", "force_operation", "dialect", "bytes",
                    ) if cell.get(field) is not None
                })
                resolved = "exact_source_manifest"
                if cell.get("operation") == "compilation":
                    resolved = "exact_non_matching_source_contract"
                elif recipe is not None and recipe["kind"] == "source_function":
                    resolved = "awaiting_native_input_export"
                elif not (cell.get("pattern") is not None or cell.get("patterns")):
                    resolved = "awaiting_native_pattern_export"
                elif recipe is None and cell.get("operation") != "compilation":
                    resolved = "awaiting_native_input_export"
                native.update(resolution_status=resolved,
                              resolved_by=cell["id"], source_manifest=origin)
            for key, value in measurements().items():
                cell.setdefault(key, value)
            if cell["grain"] != "native_engine_record" or not keys:
                existing = existing_by_id.get(cell["id"])
                if existing is None:
                    cells.append(cell)
                    existing_by_id[cell["id"]] = cell
                else:
                    for field in ("pattern", "patterns", "input_sha256", "operation",
                                  "iterations", "flags", "dialect", "force_backend",
                                  "force_operation", "native_contract"):
                        if (existing.get(field) not in (None, "native_source_contract")
                                and cell.get(field) is not None
                                and existing[field] != cell[field]):
                            raise ValueError(f"refreshed source contract differs: {cell['id']}: {field}")
                    if cell.get("family_snapshot_measurements"):
                        for field in ("coverage", "source", "source_manifest"):
                            if existing.get(field) is not None:
                                cell[field] = existing[field]
                        existing.setdefault("family_snapshot_measurements", {}).update(
                            cell.pop("family_snapshot_measurements"))
                        memberships = existing.setdefault("family_snapshot_memberships", [])
                        for item in cell.pop("family_snapshot_memberships", []):
                            if item not in memberships:
                                memberships.append(item)
                    existing.update({key: value for key, value in cell.items()
                                     if key not in measurements() and key != "measurement_evidence"})
    if len({cell["id"] for cell in cells}) != len(cells):
        raise ValueError("duplicate canonical cell IDs")
    result_sources = dict(seed.get("measurement_result_sources", {})) if args.seed else {}
    result_sources.update(merge_results(cells, load_reports(args.results, args.git_results),
                                       args.approved_combined_source_ref, source_contexts))
    expression_rows = []
    for index, row in enumerate(corpus):
        pattern_hash = sha(row["expression"].encode())
        patterns.setdefault(pattern_hash, row["expression"])
        expression_rows.append({
            "index": index, "pattern_sha256": pattern_hash,
            "metadata": {key: value for key, value in row.items() if key != "expression"},
            "membership": membership[pattern_hash],
            "benchmark_literal_membership": literal_membership[pattern_hash],
            "measurement_owner": None,
            "status": "metadata_only_no_invented_runtime_cells",
        })
    paired = [cell for cell in cells if cell.get("baseline_regexity_ir") is not None
              and cell.get("current_regex_ir") is not None]
    comparable = {comparable_identity(cell) for cell in paired}
    summary = {
        "baseline_engine_records": len(baseline["counts"]),
        "baseline_suites": len({key.partition("/")[0] for key in baseline["counts"]}),
        "historical_operation_cells": len(heldouts["cells"]),
        "expression_rows": len(corpus),
        "unique_expression_patterns": len({sha(row["expression"].encode()) for row in corpus}),
        "unique_known_registry_patterns": len({cell["pattern_sha256"] for cell in cells
                                               if cell.get("pattern_sha256")}),
        "unique_known_registry_inputs": len({cell["input_sha256"] for cell in cells
                                             if cell.get("input_sha256")}),
        "registry_records": len(cells),
        "unique_comparable_operations": len(comparable),
        "comparable_alias_records": len(paired) - len(comparable),
        "unmeasured_records": sum(cell["status"] == "unmeasured" for cell in cells),
        "incomplete_provenance_records": sum(
            cell["status"] == "measured_provenance_incomplete" for cell in cells),
        "unsupported_records": sum("unsupported" in cell["status"] for cell in cells),
        "non_matching_na_records": sum(
            cell["status"] in ("not_applicable_matching_ir", "measured_compile") for cell in cells),
        "extension_records": sum("extension" in cell["coverage"] for cell in cells),
        "native_records_unresolved": sum(
            cell.get("native_key") in baseline["counts"]
            and cell["id"] == "baseline/" + cell["native_key"]
            and cell.get("operation") != "compilation"
            and cell.get("status") != "measured_compile"
            and cell["resolution_status"] != "exact_source_manifest"
            for cell in cells),
        "records_by_grain": dict(Counter(cell["grain"] for cell in cells)),
        "records_by_coverage": dict(Counter(cell["coverage"] for cell in cells)),
        "records_by_family": dict(Counter(cell.get("family", "unspecified") for cell in cells)),
        "records_by_owner": dict(Counter(cell.get("measurement_owner") or "unclaimed"
                                          for cell in cells)),
        "records_by_status": dict(Counter(cell["status"] for cell in cells)),
        "fresh_counter_records": {name: sum(cell.get(name) is not None for cell in cells)
                                  for name in ("baseline_regexity_ir", "current_regex_ir",
                                               "final_regexity_ir")},
        "unique_fresh_measured_operations": {
            stage: len({(evidence["source"], evidence["row_id"]) for cell in cells
                        if cell.get(f"{stage}_regexity_ir") is not None
                        and (evidence := cell.get("measurement_evidence", {}).get(stage))})
            for stage in ("baseline", "final")},
        "paired_counter_records": sum(cell.get("baseline_regexity_ir") is not None
                                      and cell.get("current_regex_ir") is not None
                                      for cell in cells),
    }
    save(args.output, {
        "schema": "regexity-canonical-registry-v1", "required_baseline_matcher": PIN,
        "summary": summary, "sources": sources, "inputs": inputs, "cells": cells,
        "additional_source_manifests": extra_sources,
        "measurement_result_sources": result_sources,
        "measurement_source_contexts": source_contexts,
        "semantic_only_contracts": semantic_contracts,
        "source_coverage_boundaries": source_coverage,
        "ownership_conflicts": ownership_conflicts,
        "benchmark_targets": target_catalog(sources, baseline),
        "notes": [
            "Engine records and operation cells are different grains; do not sum as comparable cells.",
            "Historical Ir is not a fresh 1f46101 baseline; all fresh columns start null.",
            "Null pattern/input in native records is an explicit unresolved contract, not coverage.",
            "All unavailable, failed, unfavorable and unmeasured records remain in the registry.",
            "Comparable identities require the same exact contract, source and tool provenance.",
            "Incomplete-provenance reported counters are retained, not certified fresh comparisons.",
            "Expression metadata does not declare a 13-regime runtime cross product.",
        ],
    })
    save(args.expressions_output, {
        "schema": "regexity-expression-metadata-v1", "summary": summary,
        "corpus_sha256": sha((ROOT / "expressions.json").read_bytes()),
        "patterns": patterns, "expressions": expression_rows,
    })
    for shard, owner in enumerate(P12_OWNERS):
        records = [
            {key: value for key, value in cell.items()
             if key not in ("family_snapshot_measurements", "family_snapshot_memberships")}
            for cell in cells if cell.get("family") == "p12_family_attribution"
            and cell.get("canonical_shard") == shard
        ]
        save(args.output.parent / f"p12_shard{shard}.json", {
            "schema": "regexity-canonical-native-shard-v1",
            "scope": "historical_baseline_only; current source jobs remain separate registry records",
            "suite": "p12_family_attribution", "measurement_owner": owner,
            "rule": "sorted unique native_key.rsplit('/',1)[0] pair index modulo 3",
            "source_case_pairs": len({cell["canonical_pair_id"] for cell in records}),
            "engine_records": len(records), "cells": records,
            "snapshot_evidence": "benches/performance_runs/canonical_registry.json.gz",
        })
    print(json.dumps(summary, sort_keys=True))


if __name__ == "__main__":
    main()
