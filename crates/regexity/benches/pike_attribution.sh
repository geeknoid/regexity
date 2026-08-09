#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
source benches/gungraun_measure.sh

output="${1:-benches/pike_attribution.tsv}"
plans="${output%.tsv}.plans.tsv"

binary="$(
    cargo build --release --bench pike_attribution --message-format=json |
        python3 -c '
import json
import sys
for line in sys.stdin:
    message = json.loads(line)
    target = message.get("target", {})
    if target.get("name") == "pike_attribution" and message.get("executable"):
        print(message["executable"])
'
)"
if [[ -z "$binary" ]]; then
    echo "pike_attribution binary not found" >&2
    exit 1
fi

"$binary" --plans >"$plans"
iterations="$("$binary" --iterations)"
printf 'name\tform\tregexity_instructions\tregex_instructions\tdeficit\n' >"$output"
while IFS= read -r name; do
    "$binary" --check "$name"
    form="$(awk -F'\t' -v name="$name" '$1 == name { print $2 }' "$plans")"

    counts=()
    for engine in ours regex; do
        base="$(gungraun_instructions "$binary" "$name" "$engine" --empty)"
        total="$(gungraun_instructions "$binary" "$name" "$engine")"
        counts+=("$(((total - base) / iterations))")
    done
    deficit=$((counts[1] - counts[0]))
    printf '%s\t%s\t%s\t%s\t%s\n' \
        "$name" "$form" "${counts[0]}" "${counts[1]}" "$deficit" >>"$output"
done < <("$binary" --list)

echo "wrote $output and $plans"
awk -F'\t' 'NR > 1 {
    print "  " $1 " (" $2 "): regexity=" $3 " regex=" $4 " deficit=" $5
}' "$output"
