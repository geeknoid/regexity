#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
source benches/gungraun_measure.sh

measure() {
    local binary="$1" name="$2" engine="$3" operation="$4"
    local base total repetitions=1
    if [[ "$name" == "dense-dfa-candidate-stream" && "$operation" == "is-match" ]]; then
        repetitions=128
    fi
    base="$(gungraun_instructions "$binary" "$name" "$engine" "$operation" --mode empty)"
    total="$(gungraun_instructions "$binary" "$name" "$engine" "$operation" --mode run)"
    echo "$(((total - base) / repetitions))"
}

binary=$(
    cargo build --release --bench reduced_regressions --message-format=json |
        python3 -c '
import json
import sys

for line in sys.stdin:
    message = json.loads(line)
    target = message.get("target", {})
    if target.get("name") == "reduced_regressions" and message.get("executable"):
        print(message["executable"])
'
)
if [[ -z "$binary" ]]; then
    echo "reduced_regressions binary not found" >&2
    exit 1
fi

output="${1:-benches/reduced_operation_regressions.tsv}"
gate=false
if [[ "$output" == "--gate" ]]; then
    gate=true
fi
if ! "$gate"; then
    printf 'name\toperation\tregexity_instructions\tregex_instructions\tdeficit\n' >"$output"
fi

failures=0
while IFS= read -r name; do
    "$binary" --check "$name"
    for operation in is-match find captures count; do
        regexity="$(measure "$binary" "$name" ours "$operation")"
        reference="$(measure "$binary" "$name" regex "$operation")"
        deficit=$((regexity - reference))
        if "$gate"; then
            if ((regexity <= 0 || reference <= 0 || deficit >= 0)); then
                echo "FAIL $name/$operation: regexity=$regexity regex=$reference deficit=$deficit" >&2
                failures=$((failures + 1))
            else
                echo "ok   $name/$operation: regexity=$regexity regex=$reference deficit=$deficit"
            fi
        else
            printf '%s\t%s\t%d\t%d\t%d\n' \
                "$name" "$operation" "$regexity" "$reference" "$deficit" >>"$output"
        fi
    done
done < <("$binary" --list)

if ((failures > 0)); then
    echo "$failures operation-specific reduced-regression cell(s) lose to regex" >&2
    exit 1
fi
if ! "$gate"; then
    echo "wrote $output"
fi
