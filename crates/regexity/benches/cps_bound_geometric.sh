#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
source benches/gungraun_measure.sh

output="${1:-benches/cps_bound_geometric.tsv}"
plans="${output%.tsv}.plans.tsv"

binary="$(
    cargo build --release --bench cps_bound_attribution --message-format=json |
        python3 -c '
import json
import sys
for line in sys.stdin:
    message = json.loads(line)
    target = message.get("target", {})
    if target.get("name") == "cps_bound_attribution" and message.get("executable"):
        print(message["executable"])
'
)"
if [[ -z "$binary" ]]; then
    echo "cps_bound_attribution binary not found" >&2
    exit 1
fi

"$binary" --plans >"$plans"
printf 'name\tbackend\tcomplexity\tbytes\tinstructions\n' >"$output"
while IFS= read -r name; do
    backend="$(awk -F'\t' -v name="$name" '$1 == name { print $2 }' "$plans")"
    complexity="$(awk -F'\t' -v name="$name" '$1 == name { print $3 }' "$plans")"
    for bytes in 256 4096 65536; do
        base="$(gungraun_instructions "$binary" "$name" "$bytes" --empty)"
        total="$(gungraun_instructions "$binary" "$name" "$bytes")"
        instructions=$((total - base))
        if ((instructions < 0)); then
            echo "$name/$bytes produced a negative setup-adjusted count" >&2
            exit 1
        fi
        printf '%s\t%s\t%s\t%s\t%s\n' \
            "$name" "$backend" "$complexity" "$bytes" "$instructions" >>"$output"
    done
done < <("$binary" --list)

echo "wrote $output and $plans"
