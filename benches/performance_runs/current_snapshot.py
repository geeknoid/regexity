#!/usr/bin/env python3
"""Publish a source-pinned current snapshot without promoting historical results.

Only guarded final-stage reports populate current counters. Updating the existing
expressions schema is opt-in; all other expression metadata remains untouched.
"""

import argparse
from collections import Counter, defaultdict
import copy
import gzip
import json
from pathlib import Path
import re
import subprocess

from canonical_inventory import PIN, merge_results, normalize_report
from expression_snapshot_refs import load, make_reference
from family_replay import ROOT, materialize, save, sha
from pike_native import PRODUCTION


HERE = Path(__file__).resolve().parent
HASH = re.compile(r"[0-9a-f]{64}")
PROFILE_FIELDS = ("final_raw_profiles", "final_profiles", "engine_profiles", "native_profiles")
CONTRACT_FIELDS = (
    "id", "family", "coverage", "grain", "pattern", "patterns", "pattern_sha256",
    "expression_index", "operation", "regime", "dialect", "flags", "iterations",
    "native_iterations", "input_sha256", "input_bytes", "input_recipe_ref",
    "input_recipe_sha256", "native_recipe", "native_recipe_sha256", "native_key",
    "native_contract", "source_contract", "force_backend", "force_operation",
    "variant", "replacement", "metric", "source", "source_options", "macro_flags", "reps",
)


def production_identity(reference):
    """Check production against the requested pin, not the data/tool commit HEAD."""
    if not re.fullmatch(r"[0-9a-f]{40}", reference):
        raise ValueError("--source-ref must be a full 40-character commit")
    subprocess.run(
        ["git", "cat-file", "-e", reference + "^{commit}"], cwd=ROOT, check=True,
    )
    paths = subprocess.check_output(
        ["git", "ls-tree", "-r", "--name-only", reference, "--", *PRODUCTION],
        cwd=ROOT, text=True,
    ).splitlines()
    tracked = subprocess.check_output(
        ["git", "ls-files", "--", *PRODUCTION], cwd=ROOT, text=True,
    ).splitlines()
    if set(paths) != set(tracked):
        raise ValueError("production path set differs from the requested source pin")
    subprocess.run(
        ["git", "diff", "--exit-code", reference, "--", *PRODUCTION],
        cwd=ROOT, check=True, stdout=subprocess.DEVNULL,
    )
    hashes = {path: sha((ROOT / path).read_bytes()) for path in sorted(paths)}
    return {
        "production_ref": reference,
        "production_fingerprint": sha(json.dumps(
            hashes, sort_keys=True, separators=(",", ":")).encode()),
        "source_sha256": hashes,
    }


def require_hash(value, label):
    if not isinstance(value, str) or not HASH.fullmatch(value):
        raise ValueError(f"missing or invalid {label}")


def validate_source_aliases(value, context, label, complete=True):
    """Compare current production identities, not collector-specific metadata."""
    if not isinstance(value, dict):
        raise ValueError(f"invalid current source identity: {label}")
    reference = context.get("production_ref", context.get("frozen_production_ref"))
    fingerprint = context.get("production_fingerprint", context.get("source_fingerprint_sha256"))
    for fields, expected in (
            (("production_ref", "frozen_production_ref", "source_ref",
              "approved_combined_source_ref"), reference),
            (("production_fingerprint", "source_fingerprint_sha256",
              "expected_source_fingerprint", "expected_source_fingerprint_sha256"), fingerprint),
            (("stage", "comparison_stage"), "final")):
        for field in fields:
            if field in value and value[field] != expected:
                raise ValueError(f"conflicting current source {field}: {label}")
    if "source_unchanged" in value and value["source_unchanged"] is not True:
        raise ValueError(f"collection reports changed sources: {label}")
    if "source_sha256" in value:
        sources = value["source_sha256"]
        if not isinstance(sources, dict) or any(not isinstance(name, str) for name in sources):
            raise ValueError(f"invalid current source map: {label}")
        for digest in sources.values():
            require_hash(digest, f"current source hash: {label}")
        def production(mapping):
            return {
                name: digest for name, digest in mapping.items()
                if any(name == path or name.startswith(path + "/") for path in PRODUCTION)
            }

        supplied = production(sources)
        expected = production(context["source_sha256"])
        if (complete and supplied != expected
                or any(expected.get(name) != digest for name, digest in supplied.items())):
            raise ValueError(f"conflicting current production source map: {label}")


def current_source_hashes(report, originals, context):
    verified = {}

    def identity(value, label):
        validate_source_aliases(value, context, label)
        if ("source_sha256" not in value
                or not any(key in value for key in ("production_ref", "frozen_production_ref"))
                or not any(key in value for key in
                           ("production_fingerprint", "source_fingerprint_sha256"))):
            raise ValueError(f"incomplete current source identity: {label}")
        digest = sha(json.dumps(value, sort_keys=True).encode())
        verified[digest] = copy.deepcopy(value)
        return digest

    report_hash = identity(context, "report identity")
    validate_source_aliases(report, context, "report")
    for field in ("native_source_identity", "source_identity", "identity"):
        if field in report:
            identity(report[field], field)
    if "provenance" in report:
        validate_source_aliases(report["provenance"], context, "provenance", complete=False)
    contexts = report.get("evidence_contexts", {})

    def resolve(key, label, complete=True):
        if complete:
            require_hash(key, f"{label} reference")
        elif not isinstance(key, str) or not key:
            raise ValueError(f"missing or invalid {label} reference")
        if not isinstance(contexts, dict) or key not in contexts:
            raise ValueError(f"missing current source context: {label}")
        value = contexts[key]
        # Legacy collector references are opaque names, not production proofs.
        # Content-addressed references must still bind the exact stored context.
        if HASH.fullmatch(key) and sha(json.dumps(value, sort_keys=True).encode()) != key:
            raise ValueError(f"mismatched current source context digest: {label}")
        if complete:
            identity(value, label)
        else:
            validate_source_aliases(value, context, label, complete=False)
        verified[key] = copy.deepcopy(value)
        return key

    hashes = []
    for original in originals:
        # A scalar source_sha256 is an archived artifact digest, not a current
        # production map. Explicit current source aliases still apply to the row.
        validate_source_aliases(
            {key: value for key, value in original.items()
             if key != "source_sha256" or isinstance(value, dict)},
            context, original["id"], complete=False,
        )
        identities = []
        if "source_identity" in original:
            value = original["source_identity"]
            identities.append(identity(value, original["id"]))
        if "source_identity_ref" in original:
            identities.append(resolve(original["source_identity_ref"], original["id"]))
        if len(set(identities)) > 1:
            raise ValueError(f"conflicting current source identity aliases: {original['id']}")
        source_hash = identities[0] if identities else report_hash
        if ("source_identity_sha256" in original
                and original["source_identity_sha256"] != source_hash):
            raise ValueError(f"conflicting current source identity hash: {original['id']}")
        for field in ("provenance", "final_provenance"):
            if field in original:
                provenance = original[field]
                if not isinstance(provenance, dict):
                    raise ValueError(f"invalid {field}: {original['id']}")
                # Source maps here may describe archived contract files; current
                # collector maps are explicitly bound through context_ref instead.
                validate_source_aliases(
                    {key: value for key, value in provenance.items() if key != "source_sha256"},
                    context, original["id"],
                )
                if "context_ref" in provenance:
                    resolve(provenance["context_ref"], original["id"], complete=False)
                if ("source_identity_sha256" in provenance
                        and provenance["source_identity_sha256"] != source_hash):
                    raise ValueError(f"conflicting provenance source_identity_sha256: {original['id']}")
        hashes.append(source_hash)
    return hashes, verified


def validate_executable_aliases(original):
    """Validate original executable identities before alias precedence is applied."""
    digests = []
    for field in ("final_executable_sha256", "executable_sha256"):
        if field in original:
            require_hash(original[field], f"{field}: {original['id']}")
            digests.append(original[field])
    for field in ("final_executable", "executable_record"):
        if field in original:
            record = original[field]
            if not isinstance(record, dict):
                raise ValueError(f"invalid {field}: {original['id']}")
            require_hash(record.get("sha256"), f"{field} hash: {original['id']}")
            digests.append(record["sha256"])
    if len(set(digests)) > 1:
        raise ValueError(f"conflicting executable aliases: {original['id']}")
    for field in ("provenance", "final_provenance"):
        if field not in original:
            continue
        provenance = original[field]
        if not isinstance(provenance, dict):
            raise ValueError(f"invalid {field}: {original['id']}")
        if "executables" not in provenance:
            continue
        executables = provenance["executables"]
        if not isinstance(executables, dict) or not executables:
            raise ValueError(f"invalid provenance executables: {original['id']}")
        for digest in executables.values():
            require_hash(digest, f"executable hash: {original['id']}")
        if digests and digests[0] not in executables.values():
            raise ValueError(f"conflicting provenance executables: {original['id']}")
    return digests[0] if digests else None


def engine_executables(executables, identifier):
    bindings = {}
    for engine, aliases in (("regexity", ("regexity", "ours")),
                            ("reference", ("reference", "current_regex", "other"))):
        digests = {executables[label] for label in aliases if label in executables}
        if len(digests) > 1:
            raise ValueError(f"conflicting {engine} executable labels: {identifier}")
        if digests:
            bindings[engine] = digests.pop()
    return bindings


def validate_profile_aliases(row, original, source_identity_hash=None):
    """Check all raw evidence before normalization can hide conflicting aliases."""
    identities = {}
    binary_identities = {}
    executable_records = {
        sha(json.dumps(original[field], sort_keys=True).encode())
        for field in ("final_executable", "executable_record") if field in original
    }
    for field in PROFILE_FIELDS:
        if field not in row:
            continue
        profiles = row[field]
        if not isinstance(profiles, dict):
            raise ValueError(f"invalid {field}: {row['id']}")
        for engine, metric in (("regexity", row["final_regexity_ir"]),
                               ("reference", row["final_reference_ir"])):
            profile = profiles.get(engine)
            if (not isinstance(profile, dict) or type(profile.get("Ir")) is not int
                    or profile["Ir"] != metric or metric is None):
                raise ValueError(f"missing or mismatched {engine} profile Ir: {row['id']}")
            digest = profile.get("sha256", profile.get("profile_sha256"))
            require_hash(digest, f"{engine} profile hash: {row['id']}")
            for key in ("sha256", "profile_sha256"):
                if key in profile and profile[key] != digest:
                    raise ValueError(f"conflicting {engine} profile hash: {row['id']}")
            header = profile.get("header_sha256")
            require_hash(header, f"{engine} profile header: {row['id']}")
            if "source_identity_sha256" in profile:
                value = profile["source_identity_sha256"]
                require_hash(value, f"{engine} profile source identity: {row['id']}")
                if value != source_identity_hash:
                    raise ValueError(f"mismatched {engine} profile source identity: {row['id']}")
            for key in ("executable_sha256", "identity_sha256"):
                if key not in profile:
                    continue
                value = profile[key]
                require_hash(value, f"{engine} profile {key}: {row['id']}")
                previous = binary_identities.setdefault((engine, key), value)
                if previous != value:
                    raise ValueError(f"conflicting {engine} profile {key}: {row['id']}")
                if key == "executable_sha256":
                    executables = row["provenance"].get("executables", {})
                    expected = engine_executables(executables, row["id"]).get(engine)
                    digests = set(executables.values())
                    if expected is None and len(digests) == 1:
                        expected = digests.pop()
                    if value != expected:
                        raise ValueError(f"mismatched {engine} profile executable: {row['id']}")
                elif executable_records and value not in executable_records:
                    raise ValueError(f"mismatched {engine} executable record: {row['id']}")
            identity = (digest, header)
            if engine in identities and identities[engine] != identity:
                raise ValueError(f"conflicting {engine} profile identity: {row['id']}")
            identities[engine] = identity
    if not identities:
        raise ValueError(f"current counters require per-engine profile headers: {row['id']}")
    hash_aliases = [row["provenance"].get("profile_sha256")]
    if "profile_sha256" in original:
        hash_aliases.append(original["profile_sha256"])
    for field in ("provenance", "final_provenance"):
        if field not in original:
            continue
        provenance = original[field]
        if not isinstance(provenance, dict):
            raise ValueError(f"invalid {field}: {row['id']}")
        for key in ("production_ref", "production_fingerprint"):
            if key in provenance and provenance[key] != row["provenance"].get(key):
                raise ValueError(f"conflicting provenance {key}: {row['id']}")
        if ("source_identity_sha256" in provenance
                and provenance["source_identity_sha256"] != (
                    source_identity_hash or row["provenance"].get("source_identity_sha256"))):
            raise ValueError(f"conflicting provenance source_identity_sha256: {row['id']}")
        if "profile_sha256" in provenance:
            hash_aliases.append(provenance["profile_sha256"])
        if "executables" in provenance:
            executables = provenance["executables"]
            expected = row["provenance"].get("executables", {})
            if not isinstance(executables, dict) or not executables:
                raise ValueError(f"invalid provenance executables: {row['id']}")
            for digest in executables.values():
                require_hash(digest, f"executable hash: {row['id']}")
            if set(executables.values()) != set(expected.values()):
                raise ValueError(f"conflicting provenance executables: {row['id']}")
            bindings = engine_executables(expected, row["id"])
            for engine, digest in engine_executables(executables, row["id"]).items():
                if engine in bindings and digest != bindings[engine]:
                    raise ValueError(f"conflicting {engine} executable provenance: {row['id']}")
    for hashes in hash_aliases:
        if (not isinstance(hashes, dict)
                or any(hashes.get(engine) != identity[0]
                       for engine, identity in identities.items())):
            raise ValueError(f"conflicting provenance profile hashes: {row['id']}")
        for digest in hashes.values():
            require_hash(digest, f"profile hash: {row['id']}")


def validate_report(report, reference):
    originals = report["cells"]
    originals = list(originals.values()) if isinstance(originals, dict) else originals
    binaries = [validate_executable_aliases(original) for original in originals]
    normalized = normalize_report(copy.deepcopy(report), reference)
    if normalized.get("stage") != "final":
        raise ValueError("current snapshots accept only guarded final-stage reports")
    context = normalized.get("validated_source_identity")
    if not context:
        raise ValueError("current snapshot report lacks a validated source identity")
    if context.get("production_ref", context.get("frozen_production_ref")) != reference:
        raise ValueError("current snapshot report source differs from --source-ref")
    source_hashes, verified_contexts = current_source_hashes(report, originals, context)
    normalized["evidence_contexts"] = verified_contexts
    if report.get("source_unchanged") is False:
        raise ValueError("collection reports changed sources")
    description = report.get("measurement", report.get("provenance", {}).get(
        "measurement", "")).lower()
    if any(term not in description for term in ("gungraun", "warm", "no subtraction")):
        raise ValueError("measurement must be actual warmed Gungraun; no subtraction")
    for original, row, binary, source_hash in zip(
            originals, normalized["cells"], binaries, source_hashes):
        row["provenance"]["source_identity_sha256"] = source_hash
        row["source_identity_ref"] = source_hash
        ours, other = row.get("final_regexity_ir"), row.get("final_reference_ir")
        for name, metric in (("final_regexity_ir", ours), ("final_reference_ir", other),
                             ("final_current_regex_ir", other)):
            if metric is not None and (type(metric) is not int or metric < 0):
                raise ValueError(f"invalid named-region counter: {row['id']}: {name}")
            if name in original:
                value = original[name]
                if value is not None and (type(value) is not int or value < 0):
                    raise ValueError(f"invalid named-region counter: {row['id']}: {name}")
                if value != metric:
                    raise ValueError(f"conflicting named-region counter: {row['id']}: {name}")
        if ours is None and other is None:
            if row.get("status") == "measured":
                raise ValueError(f"measured status without counters: {row['id']}")
            continue
        if (row.get("status") != "measured" or row.get("parity") not in ("matched", "parity")
                or not row.get("final_parity_evidence", row.get("parity_evidence"))):
            raise ValueError(f"current counters require measured oracle parity: {row['id']}")
        validate_profile_aliases(row, original, source_hash)
        for digest in row["provenance"].get("executables", {}).values():
            require_hash(digest, f"executable hash: {row['id']}")
        if not row["provenance"].get("executables"):
            raise ValueError(f"current counters lack executable identity: {row['id']}")
        if binary is not None and binary not in row["provenance"]["executables"].values():
            raise ValueError(f"conflicting normalized executable identity: {row['id']}")
    return normalized


def initial_status(cell):
    """Carry explicit exclusions, but never carry old measured state as current."""
    status = cell.get("status", "unmeasured")
    if status.startswith(("unsupported", "not_applicable", "blocked_source")):
        return status
    return "unmeasured"


def partition_inventory(cells):
    result = {}
    for kind, count in (("count", 24), ("native", 8)):
        partitions = [[] for _ in range(count)]
        for cell in cells:
            corpus = cell.get("family") == "corpus_losses"
            if corpus != (kind == "count"):
                continue
            key = cell["pattern_sha256"] if corpus else sha(cell["id"].encode())
            partitions[int(key, 16) % count].append(cell["id"])
        result[kind] = [{
            "index": index, "count": len(ids),
            "ids_sha256": sha("\n".join(sorted(ids)).encode()),
        } for index, ids in enumerate(partitions)]
    return result


def partition_cells(cells, kind, index):
    count = 24 if kind == "count" else 8
    if not 0 <= index < count:
        raise ValueError(f"{kind} partition index must be in [0,{count})")
    return [
        cell for cell in cells
        if (cell.get("family") == "corpus_losses") == (kind == "count")
        and int(cell["pattern_sha256"] if kind == "count"
                else sha(cell["id"].encode()), 16) % count == index
    ]


def partition_statuses(report, originals, identity):
    """Import inventory/attempt metadata only; measured evidence takes another path."""
    if report.get("source_ref") != identity["production_ref"]:
        raise ValueError("partition source_ref differs from the requested pin")
    if report.get("production_fingerprint") != identity["production_fingerprint"]:
        raise ValueError("partition production fingerprint differs")
    kind, index = report["partition_kind"], report["partition_index"]
    if kind not in ("count", "native"):
        raise ValueError("unknown partition kind")
    expected = {cell["id"]: cell for cell in partition_cells(originals, kind, index)}
    rows = report["cells"]
    if len(rows) != len(expected) or {row["id"] for row in rows} != set(expected):
        raise ValueError("status partition must enumerate exactly its canonical IDs")
    result = {}
    for row in rows:
        if any(row.get(key) is not None for key in
               ("current_regex_ir", "final_reference_ir", "final_regexity_ir", "comparison")):
            raise ValueError("status-only partitions cannot supply measured counters/comparisons")
        for key in CONTRACT_FIELDS:
            if key in row and key in expected[row["id"]] and row[key] != expected[row["id"]][key]:
                recipe = expected[row["id"]].get("input_recipe")
                if (key == "input_recipe_ref" and recipe is not None
                        and row[key] == sha(json.dumps(recipe, sort_keys=True).encode())
                        and report.get("inputs", {}).get(row[key]) == recipe):
                    continue
                raise ValueError(f"status partition contract differs: {row['id']}: {key}")
        status = row["status"]
        if status not in (
                "unmeasured", "pending", "attempted", "tool_failure", "collection_failure",
                "compile_failure", "resource_timeout", "semantic_failure",
                "unsupported_operation", "unsupported_contract", "unsupported_reference",
                "not_applicable_matching_ir", "blocked_source_exclusion_not_approved"):
            raise ValueError(f"invalid status-only partition status: {status}")
        result[row["id"]] = {
            "status": status, "parity": "not_run",
            **{key: row[key] for key in ("reason", "attempts", "blocker", "tool", "source")
               if key in row},
        }
    return result


def compact_cell(original, merged, recipes, profiles):
    row = {key: original[key] for key in CONTRACT_FIELDS if key in original}
    recipe = original.get("input_recipe")
    if recipe is not None:
        key = row.get("input_recipe_ref") or sha(json.dumps(recipe, sort_keys=True).encode())
        if key in recipes and recipes[key] != recipe:
            key = sha(json.dumps(recipe, sort_keys=True).encode())
        recipes[key] = recipe
        row["input_recipe_ref"] = key
    baseline = original.get("measurement_evidence", {}).get("baseline", {})
    row.update(
        baseline_regexity_ir=original.get("baseline_regexity_ir"),
        baseline_reference_ir=original.get("current_regex_ir"),
        baseline_source_ref=PIN,
        baseline_status=original.get("status"),
        baseline_parity=original.get("parity"),
        current_regex_ir=merged.get("final_reference_ir"),
        final_regexity_ir=merged.get("final_regexity_ir"),
        status=merged.get("final_status", initial_status(original)),
        parity=merged.get("final_parity", "not_run"),
        comparison=None,
    )
    if baseline:
        row["baseline_evidence"] = {
            key: baseline[key] for key in ("source_sha256", "row_id", "provenance")
            if key in baseline
        }
    if baseline or any(row[key] is not None for key in
                       ("baseline_regexity_ir", "baseline_reference_ir")):
        row["archived_baseline"] = {
            "source_ref": PIN,
            "regexity_ir": row["baseline_regexity_ir"],
            "reference_ir": row["baseline_reference_ir"],
            "status": original.get("status"),
            "parity": original.get("parity"),
            "contract_sha256": sha(json.dumps(
                {key: original[key] for key in CONTRACT_FIELDS if key in original},
                sort_keys=True, separators=(",", ":")).encode()),
            "source_sha256": baseline.get("source_sha256"),
            "row_id": baseline.get("row_id"),
            "qualification": "archived canonical exact-contract join; not current evidence",
            "modern_profile_attestation": "not revalidated",
        }
    final = merged.get("measurement_evidence", {}).get("final")
    if final:
        row["current_evidence"] = {
            key: final[key] for key in (
                "source_sha256", "row_id", "provenance", "parity", "parity_evidence")
            if final.get(key) is not None
        }
        profile_key = (final["source_sha256"], final["row_id"])
        if profile_key in profiles:
            row["current_evidence"]["profiles"] = profiles[profile_key]
    ours, other = row["final_regexity_ir"], row["current_regex_ir"]
    if (row["status"] == "measured" and row["parity"] in ("matched", "parity")
            and ours is not None and other is not None):
        row["comparison"] = "win" if ours < other else "loss" if ours > other else "tie"
        reference = row.get("input_recipe_ref")
        if reference not in recipes:
            raise ValueError(f"measured cell lacks a self-contained input recipe: {row['id']}")
        data = materialize(recipes[reference])
        if sha(data) != row.get("input_sha256") or len(data) != row.get("input_bytes"):
            raise ValueError(f"measured input differs from canonical recipe: {row['id']}")
    return row


def expression_snapshots(expressions, registry, cells, source_ref):
    metadata = registry["expressions"]
    if len(metadata) != len(expressions):
        raise ValueError("expression registry does not cover all expression rows")
    by_pattern = defaultdict(list)
    for cell in cells:
        digest = cell.get("pattern_sha256")
        if digest:
            by_pattern[digest].append(cell)
    result = []
    for index, (expression, entry) in enumerate(zip(expressions, metadata)):
        digest = sha(expression["expression"].encode())
        if entry["index"] != index or entry["pattern_sha256"] != digest:
            raise ValueError(f"expression registry identity differs: {index}")
        matched = by_pattern[digest]
        operations = [{
            key: cell.get(key) for key in (
                "id", "operation", "regime", "dialect", "input_sha256", "input_bytes",
                "input_recipe_ref", "baseline_regexity_ir", "baseline_reference_ir",
                "current_regex_ir", "final_regexity_ir", "status", "parity", "comparison",
                "source", "current_evidence", "archived_baseline")
        } for cell in matched]
        snapshot = {
            "schema": "regexity-expression-current-snapshot-v1",
            "source_ref": source_ref, "pattern_sha256": digest,
            "status": "inventoried" if matched else "unmeasured_no_declared_runtime_cells",
            "statuses": dict(sorted(Counter(cell["status"] for cell in matched).items())),
            "operations": operations,
        }
        result.append({"index": index, **snapshot})
    return result


def build_snapshot(args):
    identity = production_identity(args.source_ref)
    registry, expression_registry = load(args.registry), load(args.expression_registry)
    expressions = load(args.expressions)
    originals = registry["cells"]
    if len({cell["id"] for cell in originals}) != len(originals):
        raise ValueError("duplicate canonical cell IDs")
    merged = copy.deepcopy(originals)
    for cell in merged:
        for key in tuple(cell):
            if key.startswith("final_"):
                cell.pop(key)
        cell.get("measurement_evidence", {}).pop("final", None)
    reports, contexts, headers, profiles, statuses = [], {}, {}, {}, {}
    selected, selected_rows, certificates, aliases = {}, {}, {}, {}
    for path in args.results:
        raw = path.read_bytes()
        report = json.loads(gzip.decompress(raw) if raw.startswith(b"\x1f\x8b") else raw)
        if report.get("schema") == "regexity-current-partition-v1":
            imported = partition_statuses(report, originals, identity)
            for key, value in imported.items():
                if key in statuses and statuses[key] != value:
                    raise ValueError(f"conflicting partition status: {key}")
                statuses[key] = value
            continue
        normalized = validate_report(report, args.source_ref)
        digest = sha(raw)
        origin = "sha256:" + digest
        reports.append((origin, raw))
        context = normalized["validated_source_identity"]
        for reference, value in normalized["evidence_contexts"].items():
            if reference in contexts and contexts[reference] != value:
                raise ValueError(f"conflicting evidence context: {reference}")
        contexts.update(normalized["evidence_contexts"])
        for row in normalized["cells"]:
            previous = selected.get(row["id"])
            if previous is not None:
                for key in CONTRACT_FIELDS:
                    if (key in previous and key in row and previous[key] != row[key]
                            and key != "input_recipe_ref"):
                        raise ValueError(f"duplicate report contract differs: {row['id']}: {key}")
                if previous.get("status") == "measured":
                    if row.get("status") != "measured":
                        if row.get("status") not in ("unmeasured", "pending"):
                            raise ValueError(f"measurement conflicts with current outcome: {row['id']}")
                        continue
                    for key in ("final_regexity_ir", "final_reference_ir", "parity"):
                        if previous.get(key) != row.get(key):
                            raise ValueError(f"duplicate current measurement differs: {row['id']}: {key}")
                    previous_digest = selected_rows[row["id"]].removeprefix("sha256:")
                    alias = {
                        "source_sha256": previous_digest, "row_id": row["id"],
                        "provenance": previous["provenance"],
                        "profiles": profiles.get((previous_digest, row["id"])),
                        **certificates.get((previous_digest, row["id"]), {}),
                    }
                    if alias not in aliases.setdefault(row["id"], []):
                        aliases[row["id"]].append(alias)
                elif (previous.get("status") not in ("unmeasured", "pending")
                      or row.get("status") not in ("unmeasured", "pending", "measured")):
                    if previous.get("status") != row.get("status"):
                        raise ValueError(f"conflicting current outcomes: {row['id']}")
            selected[row["id"]] = row
            selected_rows[row["id"]] = origin
            records = row.get("final_raw_profiles", row.get(
                "final_profiles", row.get("engine_profiles", row.get("native_profiles"))))
            if records:
                profiles[(digest, row["id"])] = records
            certificates[(digest, row["id"])] = {
                key: row[key] for key in (
                    "native_proof", "native_proof_sha256", "collector_identity",
                    "final_parity_evidence", "native_reduction", "derived_metrics")
                if key in row
            }
        headers[digest] = {
            key: context[key] for key in (
                "production_ref", "frozen_production_ref", "production_fingerprint",
                "source_fingerprint_sha256", "source_sha256", "tools", "driver_sha256",
                "measurement", "manifest_sha256")
            if context.get(key) is not None
        }
        headers[digest].update({
            key: report[key] for key in (
                "evidence_contexts", "reproduction", "tool_install_recipe",
                "collection_options", "measurement", "source_unchanged")
            if key in report
        })
    merge_results(merged, reports, args.source_ref, selected_rows=selected_rows)
    # The shared inventory merger normalizes raw reports again with the report
    # identity. Publish the selected, fully validated per-row provenance instead.
    for current in merged:
        final = current.get("measurement_evidence", {}).get("final")
        if final:
            final["provenance"] = copy.deepcopy(selected[final["row_id"]]["provenance"])
    recipes = dict(registry["inputs"])
    cells = [compact_cell(original, current, recipes, profiles)
             for original, current in zip(originals, merged)]
    for cell in cells:
        evidence = cell.get("current_evidence")
        if evidence:
            evidence.update(certificates.get(
                (evidence["source_sha256"], evidence["row_id"]), {}))
            if cell["id"] in aliases:
                evidence["equivalent_measurement_evidence"] = aliases[cell["id"]]
        if cell["id"] in statuses:
            attempt = statuses[cell["id"]]
            cell["collection_attempt"] = attempt
            if not cell.get("current_evidence"):
                cell["status"] = attempt["status"]
    expression_rows = expression_snapshots(expressions, expression_registry, cells, args.source_ref)
    used_recipes = {cell["input_recipe_ref"] for cell in cells if cell.get("input_recipe_ref")}
    snapshot = {
        "schema": "regexity-current-snapshot-v1", **identity,
        "baseline_source_ref": PIN,
        "registry_sha256": sha(args.registry.read_bytes()),
        "expression_registry_sha256": sha(args.expression_registry.read_bytes()),
        "summary": {
            "canonical_cells": len(cells), "expression_rows": len(expression_rows),
            "statuses": dict(sorted(Counter(cell["status"] for cell in cells).items())),
            "comparisons": dict(sorted(Counter(
                cell["comparison"] for cell in cells if cell["comparison"] is not None).items())),
        },
        "partition_contract": {
            "count": "family=corpus_losses; int(pattern_sha256,16)%24",
            "native": "family!=corpus_losses; int(sha256(id UTF-8),16)%8",
            "ids_hash": "SHA256(sorted IDs joined LF; no trailing LF)",
            "partitions": partition_inventory(cells),
        },
        "result_sources": headers, "evidence_contexts": contexts,
        "inputs": {key: recipes[key] for key in sorted(used_recipes) if key in recipes},
        "cells": cells, "expressions": expression_rows,
        "notes": [
            "Current counters come only from guarded final-stage reports at source_ref.",
            "Historical baseline/reference counters are not current measurements.",
            "Missing measurements are null, never wins; exclusions remain distinct.",
            "Native contracts and declared operations are not expanded into synthetic cross products.",
        ],
    }
    production_identity(args.source_ref)
    if args.partition_kind is not None:
        if args.update_expressions or args.results:
            raise ValueError("partition export is inventory-only; omit results/update-expressions")
        selected = partition_cells(cells, args.partition_kind, args.partition_index)
        recipe_keys = {cell["input_recipe_ref"] for cell in selected
                       if cell.get("input_recipe_ref")}
        partition = {
            "schema": "regexity-current-partition-v1", **identity,
            "source_ref": args.source_ref, "partition_kind": args.partition_kind,
            "partition_index": args.partition_index,
            "partition_count": 24 if args.partition_kind == "count" else 8,
            "ids_sha256": sha("\n".join(sorted(cell["id"] for cell in selected)).encode()),
            "summary": {"canonical_cells": len(selected), "comparisons": {}},
            "inputs": {key: recipes[key] for key in sorted(recipe_keys) if key in recipes},
            "cells": selected,
        }
        save(args.output, partition)
        return partition
    save(args.output, snapshot)
    if args.update_expressions:
        snapshot_digest = sha(args.output.read_bytes())
        for expression, current in zip(expressions, expression_rows):
            benchmark = expression.setdefault("benchmark", {})
            if not isinstance(benchmark, dict):
                raise ValueError("existing expression benchmark must be an object")
            previous = benchmark.get("current_snapshot")
            replacement = {
                key: value for key, value in current.items() if key != "index"
            }
            if previous is not None and previous != replacement:
                history = benchmark.setdefault("current_snapshot_history", [])
                if previous not in history:
                    history.append(previous)
            benchmark["current_snapshot"] = make_reference(
                current, current["index"], args.output, snapshot_digest)
        save(args.expressions, expressions)
    return snapshot


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-ref", required=True)
    parser.add_argument("--registry", type=Path, default=HERE / "canonical_registry.json.gz")
    parser.add_argument("--expression-registry", type=Path,
                        default=HERE / "expression_registry.json.gz")
    parser.add_argument("--results", type=Path, action="append", default=[])
    parser.add_argument("--output", type=Path, default=HERE / "current_snapshot.json.gz")
    parser.add_argument("--expressions", type=Path, default=ROOT / "expressions.json")
    parser.add_argument("--update-expressions", action="store_true")
    parser.add_argument("--partition-kind", choices=("count", "native"),
                        help="export a complete inventory-only worker partition")
    parser.add_argument("--partition-index", type=int, default=0)
    args = parser.parse_args()
    paths = [args.registry, args.expression_registry, args.output, args.expressions, *args.results]
    if any(not path.resolve().is_relative_to(ROOT) for path in paths):
        parser.error("all paths must remain inside the repository")
    inputs = [args.registry, args.expression_registry, args.expressions, *args.results]
    if args.output.resolve() in {path.resolve() for path in inputs}:
        parser.error("snapshot output must not overwrite its inputs")
    snapshot = build_snapshot(args)
    print(json.dumps(snapshot["summary"], sort_keys=True))


if __name__ == "__main__":
    main()
