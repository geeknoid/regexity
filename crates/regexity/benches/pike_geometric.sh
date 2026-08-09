#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
source benches/gungraun_measure.sh

output="${1:-benches/pike_geometric.tsv}"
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

"$binary" --geometric-plans >"$plans"
printf 'name\tform\tregime\tbytes\tstate_bound\tinstructions\n' >"$output"
while IFS= read -r name; do
    form="$(awk -F'\t' -v name="$name" '$1 == name { print $2 }' "$plans")"
    state_bound="$(awk -F'\t' -v name="$name" '$1 == name { print $3 }' "$plans")"
    for regime in sparse dense; do
        for bytes in 256 4096 65536; do
            "$binary" --geometric-check "$name" "$regime" "$bytes"
            base="$(gungraun_instructions \
                "$binary" --geometric "$name" "$regime" "$bytes" --empty)"
            total="$(gungraun_instructions \
                "$binary" --geometric "$name" "$regime" "$bytes")"
            instructions=$((total - base))
            if ((instructions < 0)); then
                echo "$name/$regime/$bytes produced a negative setup-adjusted count" >&2
                exit 1
            fi
            printf '%s\t%s\t%s\t%s\t%s\t%s\n' \
                "$name" "$form" "$regime" "$bytes" "$state_bound" \
                "$instructions" >>"$output"
        done
    done
done < <("$binary" --geometric-list)

echo "wrote $output and $plans"
