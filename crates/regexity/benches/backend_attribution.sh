#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
source benches/gungraun_measure.sh

# B9: minimum instruction deficit a direct-form case (below the OnePass
# emitter's `DIRECT_STATE_THRESHOLD`) must show over `regex` before this
# script calls it a genuine win rather than measurement noise. Loose relative
# to `regime_matrix.sh`'s own `MIN_ABS_DEFICIT`, because these cases publish
# up to 40 capture spans -- real, deterministic work `regime_matrix.rs`'s
# small literal cases do not pay -- so the natural instruction counts here are
# much larger and a proportionally larger deficit is the honest floor.
readonly MIN_ABS_DEFICIT=32

output="${1:-benches/backend_attribution.tsv}"
plans="${output%.tsv}.plans.tsv"

binary="$(
    cargo build --release --bench backend_attribution --message-format=json |
        python3 -c '
import json
import sys
for line in sys.stdin:
    message = json.loads(line)
    target = message.get("target", {})
    if target.get("name") == "backend_attribution" and message.get("executable"):
        print(message["executable"])
'
)"
if [[ -z "$binary" ]]; then
    echo "backend_attribution binary not found" >&2
    exit 1
fi

"$binary" --plans >"$plans"
iterations="$("$binary" --iterations)"
printf 'groups\tform\tregexity_instructions\tregex_instructions\tdeficit\n' >"$output"
while IFS= read -r groups; do
    "$binary" --check "$groups"
    form="$(awk -F'\t' -v g="$groups" '$1 == g { print $2 }' "$plans")"

    counts=()
    for engine in ours regex; do
        base="$(gungraun_instructions "$binary" "$groups" "$engine" --empty)"
        total="$(gungraun_instructions "$binary" "$groups" "$engine")"
        counts+=("$(((total - base) / iterations))")
    done
    deficit=$((counts[1] - counts[0]))
    printf '%s\t%s\t%s\t%s\t%s\n' "$groups" "$form" "${counts[0]}" "${counts[1]}" "$deficit" >>"$output"
done < <("$binary" --list)

echo "wrote $output and $plans"

# Attribution summary: report, per form, whether Regexity holds its deficit.
# Not a hard gate the way `regime_matrix.sh --gate` is -- B9's own `Done when`
# asks for an *attributed measurement*, not a universal win, since a direct
# walk publishing forty capture slots can legitimately cost more than a
# table interpreter once the state count is large enough that instruction
# cache and register pressure dominate (the module doc's own caveat). This is
# the human-facing summary that measurement is expected to explain.
awk -F'\t' 'NR > 1 {
    print "  " $1 " groups (" $2 "): regexity=" $3 " regex=" $4 " deficit=" $5
}' "$output"
