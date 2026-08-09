#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
    echo "usage: $0 OUTPUT_DIRECTORY" >&2
    exit 2
fi

output_dir=$1
root=$(git rev-parse --show-toplevel)
manifest="$root/tools/expression-bench/Cargo.toml"
measure="$root/crates/regexity/benches/gungraun_measure.sh"
rotation="${REGEXITY_CORPUS_ROTATION:-$(date -u +%G%V)}"
readonly CANDIDATES=(5351 5702 7159 7199 7838 9131 11262 13075 14790)
readonly OPERATIONS=(is-match find captures count)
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
source "$measure"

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
    selection_count=${#indexes[@]}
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

matrix="$output_dir/matrix.tsv"
printf 'index\tregime\toperation\tregexity_instructions\tregex_instructions\tdeficit\n' >"$matrix"
failures=0
for ((local = 0; local < selection_count; local++)); do
    index=${indexes[$local]}
    for regime in "${REGIMES[@]}"; do
        for operation in "${OPERATIONS[@]}"; do
            common=(--operation "$operation" --case "$local" --regime "$regime")
            regexity_answer=$("$binary" --measure regexity "${common[@]}" --answer)
            regex_answer=$("$binary" --measure regex "${common[@]}" --answer)
            if [[ "$regexity_answer" != "$regex_answer" ]]; then
                echo "$index/$regime/$operation answer mismatch" >&2
                failures=$((failures + 1))
                continue
            fi
            regexity_total=$(
                gungraun_instructions "$binary" --measure regexity "${common[@]}" --mode run
            )
            regexity_empty=$(
                gungraun_instructions "$binary" --measure regexity "${common[@]}" --mode empty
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
                echo "$index/$regime/$operation produced a negative net count" >&2
                exit 1
            fi
            deficit=$((regexity_net - regex_net))
            printf '%d\t%s\t%s\t%d\t%d\t%d\n' \
                "$index" "$regime" "$operation" "$regexity_net" "$regex_net" "$deficit" \
                >>"$matrix"
        done
    done
done

if ((failures > 0)); then
    echo "$failures rotating operation cell(s) failed answer parity" >&2
    exit 1
fi
echo "wrote $matrix"
