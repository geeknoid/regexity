#!/usr/bin/env python3
"""Enumerate the existing memory, compile-size and downstream-build contracts.

These axes are not matching-Ir comparisons. Batch runtime member rows retain
their original source identity, but the old startup-subtracted script values
are not valid named-region evidence.
"""

import json
import re

from canonical_inventory import BENCHES, HERE, decode_rust, LITERALS
from family_replay import materialize, save, sha


def literal(text):
    match = next(match for match in LITERALS.finditer(text)
                 if match["raw"] is not None or match["cooked"])
    return match["raw"] if match["raw"] is not None else decode_rust(match["cooked"])


def source(name):
    path = BENCHES / name
    return {"path": str(path.relative_to(HERE.parents[1])), "sha256": sha(path.read_bytes())}


def cell(family, name, operation, **fields):
    row = {
        "id": f"{family}/{name}", "family": family,
        "coverage": "canonical_existing", "grain": "non_matching_metric_cell",
        "operation": operation, "regime": name, "measurement_owner": None,
        "baseline_regexity_ir": None, "current_regex_ir": None,
        "final_regexity_ir": None, "parity": "not_applicable_metric",
        "status": "not_applicable_matching_ir",
        "runtime_ir_acceptance": "not_applicable_non_matching_metric",
        **fields,
    }
    if row.get("input_recipe") is not None:
        data = materialize(row["input_recipe"])
        row.update(input_bytes=len(data), input_sha256=sha(data),
                   input_recipe_sha256=sha(json.dumps(row["input_recipe"], sort_keys=True).encode()))
    if row.get("pattern") is not None:
        row["pattern_sha256"] = sha(row["pattern"].encode())
    if row.get("patterns") is not None:
        row["pattern_set_sha256"] = sha(json.dumps(row["patterns"], ensure_ascii=False).encode())
    row["native_recipe_sha256"] = sha(json.dumps({
        key: row[key] for key in ("source", "operation", "regime", "pattern", "patterns",
                                  "input_recipe", "cohort", "size", "mode", "mutation", "member")
        if key in row
    }, sort_keys=True).encode())
    return row


def memory():
    text = (BENCHES / "memory.rs").read_text()
    names = re.findall(r'\bCase\s*\{\s*name:\s*"([^"]+)"', text)
    matchers = {}
    for match in re.finditer(r'\bregex!\(\s*(\w+)\s*,', text):
        matchers[match[1]] = literal(text[match.end():])
    sherlock = (BENCHES / "sherlock.txt").read_bytes()
    for name in names:
        family, size = name.split("/")
        dialect = "Rust"
        flags = []
        if family in ("nested", "plain"):
            length = {"1k": 1024, "64k": 65536, "595k": 595 * 1024}[size]
            recipe = {"kind": "repeat", "count": length // 8,
                      "value": {"kind": "text", "text": "aaaaaaax"}}
            pattern = matchers[family.title()]
            operation = "is_match"
        elif family == "caps":
            count = int(size)
            recipe = {"kind": "text", "text": " ".join(f"w{i}" for i in range(count))}
            pattern = matchers["Caps" + size]
            operation = "captures"
        else:
            operation, density, length = size.split("-")
            length = {"1k": 1024, "64k": 65536}[length]
            dialect = "DotNet"
            flags = ["right_to_left"]
            pattern = matchers["RtlDense" if density == "dense" else "RtlSparse"]
            if density == "dense":
                recipe = {"kind": "repeat", "count": length,
                          "value": {"kind": "text", "text": "y"}}
            else:
                end = min(length, len(sherlock))
                while end < len(sherlock) and sherlock[end] & 0xC0 == 0x80:
                    end -= 1
                recipe = {"kind": "text", "text": sherlock[:end].decode("utf-8")}
            operation = {"find": "find_iter_count", "caps": "captures_iter_count",
                         "replace": "replace_all"}[operation]
        yield cell("memory", name, operation, pattern=pattern, input_recipe=recipe,
                   dialect=dialect, macro_flags=flags, source=source("memory.rs"),
                   metric="peak_live_heap_bytes", includes_input_allocation=True,
                   replacement="<>" if operation == "replace_all" else None)


def set_patterns(regime):
    if regime == "PureLiteral":
        return [f"literal-{i:03}" for i in range(32)]
    if regime == "LiteralPoor":
        return [f"[a-z]{{{i},{i + 3}}}\\d?" for i in range(1, 33)]
    if regime == "Mixed":
        return [f"route-{i:02}" if i % 2 == 0 else f"[a-z]{{{i},{i + 4}}}\\d?"
                for i in range(16)]
    if regime == "Wide":
        return [f"keyword-{i:03}" for i in range(160)]
    if regime == "Routes":
        text = (BENCHES / "codegen_cases.rs").read_text()
        body = text.split("Self::Routes => [", 1)[1].split("]\n", 1)[0]
        return [match["raw"] if match["raw"] is not None else decode_rust(match["cooked"])
                for match in LITERALS.finditer(body) if match["raw"] is not None or match["cooked"]]
    raise ValueError(f"unknown native set regime: {regime}")


def compile_size():
    text = (BENCHES / "codegen_cases.rs").read_text().split("pub static CODEGEN_CASES:", 1)[1]
    for body in re.findall(r"CodegenCase\s*\{(.*?)\n    \}", text, re.DOTALL):
        name = re.search(r'name:\s*"([^"]+)"', body)[1]
        fields = {}
        if "CodegenInput::Regex(" in body:
            fields["pattern"] = literal(body.split("CodegenInput::Regex(", 1)[1])
        else:
            regime = re.search(r"CodegenInput::Set\(SetRegime::(\w+)\)", body)[1]
            fields["patterns"] = set_patterns(regime)
        yield cell("compile_time", name, "compile_size", **fields,
                   source=source("codegen_cases.rs"),
                   driver=source("compile_time.rs"), metric="generated_rust_bytes",
                   contextual_analysis_wall_time="not_acceptance_evidence")


def batch_pattern(cohort, index):
    suffix = chr(ord("a") + index // 26) + chr(ord("a") + index % 26)
    if cohort == "duplicates":
        return r"(?:a|aa){16,32}b"
    if cohort == "structural":
        return r"(?:a|aa){16,32}" + suffix
    text = (BENCHES / "batch_economics.rs").read_text()
    body = text.split(f'"{cohort}" => {{', 1)[1].split("][index %", 1)[0]
    patterns = [match["raw"] if match["raw"] is not None else decode_rust(match["cooked"])
                for match in LITERALS.finditer(body) if match["raw"] is not None or match["cooked"]]
    return patterns[index % len(patterns)] + suffix


def batch():
    for cohort in ("duplicates", "structural", "components", "heterogeneous"):
        for size in (1, 2, 5, 10, 25, 100):
            patterns = [batch_pattern(cohort, index) for index in range(size)]
            for mode in ("independent", "batch"):
                for mutation in ("none", "first", "last"):
                    changed = list(patterns)
                    if mutation != "none":
                        changed[0 if mutation == "first" else -1] += "x"
                    yield cell("batch_economics", f"{cohort}/{size}/{mode}/build/{mutation}",
                               "downstream_build", patterns=changed,
                               cohort=cohort, size=size, mode=mode, mutation=mutation,
                               source=source("batch_economics.rs"),
                               driver=source("batch_economics.sh"),
                               metric="generated_code_size_and_build_cost",
                               wall_time_acceptance="not_used_in_this_instruction_gate")
                for member, pattern in enumerate(patterns):
                    yield cell("batch_economics", f"{cohort}/{size}/{mode}/runtime/{member}",
                               "count", pattern=pattern, cohort=cohort, size=size,
                               mode=mode, member=member,
                               source=source("batch_economics.rs"),
                               driver=source("batch_economics.sh"),
                               input_recipe={"kind": "text", "text": "a" * 32 + "b"},
                               grain="native_runtime_source_cell",
                               status="awaiting_named_region_adapter",
                               parity="not_run",
                               runtime_ir_acceptance="historical_startup_subtraction_invalid")


def main():
    cells = [*memory(), *compile_size(), *batch()]
    save(HERE / "source_axes.json", {
        "schema": "regexity-cell-inventory-v1", "cells": cells,
        "summary": {family: sum(row["family"] == family for row in cells)
                    for family in ("memory", "compile_time", "batch_economics")},
        "notes": ["All axes and member ranges come from existing sources, not synthetic regimes.",
                  "Memory and compiler/build-size rows are not matching instruction comparisons."],
    })
    print(len(cells))


if __name__ == "__main__":
    main()
