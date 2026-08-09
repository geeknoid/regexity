#!/usr/bin/env bash
set -euo pipefail

gate=false
if [[ "${1:-}" == "--gate" ]]; then
    gate=true
    shift
fi
if [[ $# -ne 1 ]]; then
    echo "usage: $0 [--gate] OUTPUT_DIRECTORY" >&2
    exit 2
fi

output_dir=$1
root=$(git rev-parse --show-toplevel)
manifest="$root/tools/expression-bench/Cargo.toml"
source "$root/crates/regexity/benches/gungraun_measure.sh"
rotation="${REGEXITY_CORPUS_ROTATION:-$(date -u +%G%V)}"
readonly CANDIDATES=(5351 5702 7159 7199 7838 9131 11262 13075 14790)
selection_count="${REGEXITY_CORPUS_SELECTION_COUNT:-2}"
if [[ -n "${REGEXITY_CORPUS_REGIMES:-}" ]]; then
    if [[ ! "$REGEXITY_CORPUS_REGIMES" =~ ^[a-z0-9-]+(,[a-z0-9-]+)*$ ]]; then
        echo "REGEXITY_CORPUS_REGIMES must be comma-separated regime names" >&2
        exit 2
    fi
    IFS=, read -r -a REGIMES <<<"$REGEXITY_CORPUS_REGIMES"
else
    REGIMES=(ascii-prose literal-sparse)
fi

if [[ ! "$rotation" =~ ^[0-9]+$ ]]; then
    echo "REGEXITY_CORPUS_ROTATION must be a non-negative integer" >&2
    exit 2
fi
mkdir -p "$output_dir"
indexes=()
if [[ -n "${EXPRESSION_BENCH_INDEXES:-}" ]]; then
    if [[ ! "$EXPRESSION_BENCH_INDEXES" =~ ^[0-9]+(,[0-9]+)*$ ]]; then
        echo "EXPRESSION_BENCH_INDEXES must be comma-separated corpus indexes" >&2
        exit 2
    fi
    IFS=, read -r -a indexes <<<"$EXPRESSION_BENCH_INDEXES"
    rotation=explicit
else
    if [[ ! "$selection_count" =~ ^[1-9][0-9]*$ ]] ||
        ((selection_count > ${#CANDIDATES[@]})); then
        echo "REGEXITY_CORPUS_SELECTION_COUNT must be between 1 and ${#CANDIDATES[@]}" >&2
        exit 2
    fi
    for ((offset = 0; offset < selection_count; offset++)); do
        position=$(((rotation + offset) % ${#CANDIDATES[@]}))
        indexes+=("${CANDIDATES[$position]}")
    done
fi
indexes_csv=$(IFS=,; echo "${indexes[*]}")

binary=$(
    EXPRESSION_BENCH_INDEXES="$indexes_csv" \
    EXPRESSION_BENCH_FORCE_MATRIX=1 \
        cargo build \
            --release \
            --manifest-path "$manifest" \
            --bin expression-runner \
            --message-format=json |
        python3 -c '
import json
import sys

executable = ""
for line in sys.stdin:
    record = json.loads(line)
    if (
        record.get("reason") == "compiler-artifact"
        and record.get("target", {}).get("name") == "expression-runner"
        and record.get("executable")
    ):
        executable = record["executable"]
print(executable)
'
)
if [[ -z "$binary" || ! -x "$binary" ]]; then
    echo "cargo did not produce an expression-runner executable" >&2
    exit 1
fi

"$binary" --compile-report >"$output_dir/compile.ndjson"
"$binary" --list-forced >"$output_dir/inventory.tsv"
python3 - "$output_dir/metadata.json" "$rotation" "$indexes_csv" <<'PY'
import json
import os
import platform
import subprocess
import sys

metadata = {
    "architecture": platform.machine(),
    "compiler": subprocess.run(
        ["rustc", "-vV"], check=True, capture_output=True, text=True
    ).stdout.strip(),
    "counter_backend": (
        "Direct Callgrind Instructions"
        if os.environ.get("GUNGRAUN_COMMAND_HARNESS")
        else "Gungraun Callgrind Instructions"
    ),
    "rotation": sys.argv[2],
    "corpus_indexes": [int(index) for index in sys.argv[3].split(",")],
}
with open(sys.argv[1], "w", encoding="utf-8") as output:
    json.dump(metadata, output, indent=2, sort_keys=True)
    output.write("\n")
PY
raw="$output_dir/forced.tsv"
printf 'forced\tindex\tlocal\tregime\toperation\tbackend\tselected\tsource_bytes\tregexity_instructions\tregex_instructions\tdeficit\n' >"$raw"

tail -n +2 "$output_dir/inventory.tsv" |
    while IFS=$'\t' read -r forced index local operation backend selected source_bytes; do
        for regime in "${REGIMES[@]}"; do
            common=(--operation "$operation" --case "$local" --regime "$regime")
            regexity_answer=$(
                "$binary" --measure regexity "${common[@]}" --forced "$forced" --answer
            )
            regex_answer=$("$binary" --measure regex "${common[@]}" --answer)
            if [[ "$regexity_answer" != "$regex_answer" ]]; then
                echo "$index/$regime/$operation/$backend answer mismatch" >&2
                exit 1
            fi
            regexity_total=$(
                gungraun_instructions "$binary" \
                    --measure regexity "${common[@]}" --forced "$forced" --mode run
            )
            regexity_empty=$(
                gungraun_instructions "$binary" \
                    --measure regexity "${common[@]}" --forced "$forced" --mode empty
            )
            regex_total=$(
                gungraun_instructions "$binary" --measure regex "${common[@]}" --mode run
            )
            regex_empty=$(
                gungraun_instructions "$binary" --measure regex "${common[@]}" --mode empty
            )
            regexity_net=$((regexity_total - regexity_empty))
            regex_net=$((regex_total - regex_empty))
            if ((regexity_net < 0 || regex_net < 0)); then
                echo "$index/$regime/$operation/$backend produced a negative net count" >&2
                exit 1
            fi
            printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%d\t%d\t%d\n' \
                "$forced" "$index" "$local" "$regime" "$operation" "$backend" \
                "$selected" "$source_bytes" "$regexity_net" "$regex_net" \
                "$((regexity_net - regex_net))" >>"$raw"
        done
    done

python3 - "$raw" "$output_dir/envelope.tsv" "$output_dir/summary.json" "$gate" <<'PY'
import csv
import json
import sys

rows = list(csv.DictReader(open(sys.argv[1], encoding="utf-8"), delimiter="\t"))
groups = {}
for row in rows:
    row["regexity_instructions"] = int(row["regexity_instructions"])
    row["regex_instructions"] = int(row["regex_instructions"])
    groups.setdefault((row["index"], row["regime"], row["operation"]), []).append(row)

columns = [
    "index",
    "regime",
    "operation",
    "selected_backend",
    "selected_instructions",
    "envelope_backend",
    "envelope_instructions",
    "regex_instructions",
    "selected_deficit",
    "implementation_deficit",
    "classification",
]
output_rows = []
with open(sys.argv[2], "w", encoding="utf-8", newline="") as output:
    writer = csv.DictWriter(output, columns, delimiter="\t")
    writer.writeheader()
    for key, candidates in sorted(groups.items()):
        selected = [row for row in candidates if row["selected"] == "true"]
        if len(selected) != 1:
            raise SystemExit(f"{key}: expected one selected backend, got {len(selected)}")
        selected = selected[0]
        envelope = min(candidates, key=lambda row: row["regexity_instructions"])
        reference = {row["regex_instructions"] for row in candidates}
        if len(reference) != 1:
            raise SystemExit(f"{key}: regex instruction counts changed across forced runs")
        regex_instructions = reference.pop()
        if selected["regexity_instructions"] > envelope["regexity_instructions"]:
            classification = "planner-defect"
        elif envelope["regexity_instructions"] > regex_instructions:
            classification = "implementation-gap"
        else:
            classification = "dominates"
        result = {
            "index": key[0],
            "regime": key[1],
            "operation": key[2],
            "selected_backend": selected["backend"],
            "selected_instructions": selected["regexity_instructions"],
            "envelope_backend": envelope["backend"],
            "envelope_instructions": envelope["regexity_instructions"],
            "regex_instructions": regex_instructions,
            "selected_deficit": (
                selected["regexity_instructions"] - envelope["regexity_instructions"]
            ),
            "implementation_deficit": (
                envelope["regexity_instructions"] - regex_instructions
            ),
            "classification": classification,
        }
        output_rows.append(result)
        writer.writerow(result)

planner_defects = [row for row in output_rows if row["selected_deficit"] > 0]
implementation_gaps = [row for row in output_rows if row["implementation_deficit"] > 0]
summary = {
    "cells": len(output_rows),
    "planner_defect_cells": len(planner_defects),
    "planner_worst_deficit": max(
        (row["selected_deficit"] for row in planner_defects), default=0
    ),
    "planner_total_deficit": sum(row["selected_deficit"] for row in planner_defects),
    "planner_worst_ratio": max(
        (
            row["selected_instructions"] / max(1, row["envelope_instructions"])
            for row in planner_defects
        ),
        default=1.0,
    ),
    "implementation_gap_cells": len(implementation_gaps),
    "implementation_worst_deficit": max(
        (row["implementation_deficit"] for row in implementation_gaps), default=0
    ),
    "implementation_total_deficit": sum(
        row["implementation_deficit"] for row in implementation_gaps
    ),
}
with open(sys.argv[3], "w", encoding="utf-8") as output:
    json.dump(summary, output, indent=2, sort_keys=True)
    output.write("\n")

if sys.argv[4] == "true" and planner_defects:
    for row in sorted(
        planner_defects,
        key=lambda row: (
            -row["selected_deficit"],
            -row["selected_instructions"] / max(1, row["envelope_instructions"]),
        ),
    ):
        print(
            f"planner defect {row['index']}/{row['regime']}/{row['operation']}: "
            f"{row['selected_backend']}={row['selected_instructions']} > "
            f"{row['envelope_backend']}={row['envelope_instructions']}",
            file=sys.stderr,
        )
    raise SystemExit(
        f"{len(planner_defects)} selected backend(s) exceed the forced lower envelope"
    )
PY

echo "wrote $output_dir/envelope.tsv"
