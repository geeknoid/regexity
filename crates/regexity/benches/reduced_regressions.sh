#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
source benches/gungraun_measure.sh

# B5: minimum absolute instruction deficit a permanent minimized fixture must
# show Regexity *losing* by (regexity_instructions - regex_instructions)
# before this gate calls it a genuine, reproducible differential loss rather
# than measurement noise. Mirrors regime_matrix.rs's own MIN_ABS_DEFICIT
# convention, just with the opposite sign, since a B5 fixture is a known
# loss, not a win -- and matches `reduce.py --min-deficit`'s own default, so
# a fixture that satisfied the reducer's predicate also satisfies this gate.
# Override with `MIN_ABS_DEFICIT=<n> benches/reduced_regressions.sh --gate`.
readonly MIN_ABS_DEFICIT="${MIN_ABS_DEFICIT:-100}"

# Measure one `(name, engine)` pair through Gungraun, `--empty`-subtracted so
# process startup and haystack materialisation are not counted as workload
# cost -- the same convention `regime_matrix.sh` and `backend_attribution.sh`
# use.
measure() {
    local binary="$1" name="$2" engine="$3"
    local base total
    base="$(gungraun_instructions "$binary" "$name" "$engine" --empty)"
    total="$(gungraun_instructions "$binary" "$name" "$engine")"
    echo "$((total - base))"
}

build_binary() {
    local bench="$1"
    cargo build --release --bench "$bench" --message-format=json |
        python3 -c '
import json
import sys
target = sys.argv[1]
for line in sys.stdin:
    message = json.loads(line)
    t = message.get("target", {})
    if t.get("name") == target and message.get("executable"):
        print(message["executable"])
' "$bench"
}

reduced_binary="$(build_binary reduced_regressions)"
if [[ -z "$reduced_binary" ]]; then
    echo "reduced_regressions binary not found" >&2
    exit 1
fi
# B5: end-anchored miss and captured repetition already have a canonical
# minimized witness in regime_matrix.rs's own deterministic tier
# (`end-anchor-regression`, `captured-ambiguous-loop`) -- link them here
# rather than pinning a second, near-identical pattern/haystack pair in
# `reduced_regressions.rs`. Building `regime_matrix` is only needed to
# report those two; its own `--gate` is the one place that blocks on them.
matrix_binary="$(build_binary regime_matrix)"
if [[ -z "$matrix_binary" ]]; then
    echo "regime_matrix binary not found" >&2
    exit 1
fi
readonly LINKED_CELLS=(
    "end-anchor-regression/long-miss"
    "captured-ambiguous-loop/short-dense"
)

if [[ "${1:-}" == "--gate" ]]; then
    failures=0
    total=0

    while IFS= read -r name; do
        total=$((total + 1))
        "$reduced_binary" --check "$name"
        regexity="$(measure "$reduced_binary" "$name" ours)"
        reference="$(measure "$reduced_binary" "$name" regex)"
        deficit=$((regexity - reference))
        if ((deficit < MIN_ABS_DEFICIT)); then
            echo "FAIL $name: regexity=$regexity regex=$reference deficit=$deficit " \
                "(need >= $MIN_ABS_DEFICIT more instructions than regex)" >&2
            failures=$((failures + 1))
        else
            echo "ok   $name: regexity=$regexity regex=$reference deficit=$deficit"
        fi
    done < <("$reduced_binary" --list)

    for cell in "${LINKED_CELLS[@]}"; do
        "$matrix_binary" --check "$cell"
        ours="$(measure "$matrix_binary" "$cell" ours)"
        reference="$(measure "$matrix_binary" "$cell" regex)"
        echo "linked $cell (see regime_matrix.rs --gate for its own blocking " \
            "check): regexity=$ours regex=$reference"
    done

    echo "$((total - failures))/$total reduced-regression fixtures show at least a $MIN_ABS_DEFICIT-instruction Regexity deficit"
    if ((failures > 0)); then
        echo "$failures reduced-regression fixture(s) no longer show the required deficit" >&2
        exit 1
    fi
    exit 0
fi

output="${1:-benches/reduced_regressions.tsv}"
printf 'name\tregexity_instructions\tregex_instructions\tdeficit\n' >"$output"
while IFS= read -r name; do
    "$reduced_binary" --check "$name"
    regexity="$(measure "$reduced_binary" "$name" ours)"
    reference="$(measure "$reduced_binary" "$name" regex)"
    printf '%s\t%s\t%s\t%s\n' "$name" "$regexity" "$reference" "$((regexity - reference))" >>"$output"
done < <("$reduced_binary" --list)

echo "wrote $output"
