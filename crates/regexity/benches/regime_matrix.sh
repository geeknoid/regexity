#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
source benches/gungraun_measure.sh

# B7: minimum absolute instruction deficit a promoted cell must show beyond
# `ours < regex`, so a near-tie on a tiny case (a couple of instructions of
# setup-cost noise either way) cannot masquerade as -- or hide -- a real
# result. Chosen well below the smallest promoted case's own instruction
# count (a few hundred, even for `literal-1`), so it never gates on anything
# but genuine noise.
readonly MIN_ABS_DEFICIT=8

# Measure one `(cell, engine)` pair through Gungraun, `--empty`-subtracted so
# process startup and corpus materialisation are not counted as workload cost.
measure() {
    local binary="$1" cell="$2" engine="$3" repetitions="${4:-1}"
    local base total
    if ((repetitions > 1)); then
        base="$(gungraun_instructions "$binary" "$cell" "$engine" "--repeat=$repetitions" --empty)"
        total="$(gungraun_instructions "$binary" "$cell" "$engine" "--repeat=$repetitions")"
    else
        base="$(gungraun_instructions "$binary" "$cell" "$engine" --empty)"
        total="$(gungraun_instructions "$binary" "$cell" "$engine")"
    fi
    echo "$(((total - base) / repetitions))"
}

measure_pair() {
    local binary="$1" cell="$2"
    ours="$(measure "$binary" "$cell" ours)"
    reference="$(measure "$binary" "$cell" regex)"
    if ((ours <= 1024 || reference <= 1024)); then
        ours="$(measure "$binary" "$cell" ours 128)"
        reference="$(measure "$binary" "$cell" regex 128)"
    fi
    if ((ours <= 0 || reference <= 0)); then
        echo "invalid per-search instruction count for $cell: regexity=$ours, regex=$reference" >&2
        return 1
    fi
}

build_binary() {
    cargo build --release --bench regime_matrix --message-format=json |
        python3 -c '
import json
import sys
for line in sys.stdin:
    message = json.loads(line)
    target = message.get("target", {})
    if target.get("name") == "regime_matrix" and message.get("executable"):
        print(message["executable"])
'
}

if [[ "${1:-}" == "--gate" ]]; then
    # B7: the deterministic Gungraun tier. Blocking, unlike the calibration
    # sweep below: every promoted cell must show Regexity using strictly
    # fewer instructions than `regex`, with `MIN_ABS_DEFICIT` guarding the
    # comparison against noise on the smallest cases. A cell that is not
    # strictly faster is exactly the regression this tier exists to catch --
    # see `PatternCase::promoted`'s own doc comment for what is and is not in
    # this tier, and the two `regex!` declarations above it in
    # `regime_matrix.rs` for the specific defects `end-anchor-regression` and
    # `captured-ambiguous-loop` guard against.
    binary="$(build_binary)"
    if [[ -z "$binary" ]]; then
        echo "regime_matrix binary not found" >&2
        exit 1
    fi

    failures=0
    total=0
    while IFS= read -r cell; do
        total=$((total + 1))
        "$binary" --check "$cell"
        measure_pair "$binary" "$cell"
        deficit=$((reference - ours))
        if ((deficit < MIN_ABS_DEFICIT)); then
            echo "FAIL $cell: regexity=$ours regex=$reference deficit=$deficit " \
                "(need >= $MIN_ABS_DEFICIT fewer instructions than regex)" >&2
            failures=$((failures + 1))
        else
            echo "ok   $cell: regexity=$ours regex=$reference deficit=$deficit"
        fi
    done < <("$binary" --list-promoted)

    echo "$((total - failures))/$total promoted cells beat regex by at least $MIN_ABS_DEFICIT instructions"
    if ((failures > 0)); then
        echo "$failures promoted cell(s) are not strictly faster than regex; B7's deterministic tier is blocking" >&2
        exit 1
    fi
    exit 0
fi

output="${1:-benches/regime_matrix.tsv}"
plans="${output%.tsv}.plans.tsv"
backends="${output%.tsv}.backends.tsv"
binary="$(build_binary)"
if [[ -z "$binary" ]]; then
    echo "regime_matrix binary not found" >&2
    exit 1
fi

"$binary" --plans >"$plans"
"$binary" --backends >"$backends"
printf 'partition\tcell\tregexity_instructions\tregex_instructions\tratio\n' >"$output"
for partition in training holdout; do
    while IFS= read -r cell; do
        "$binary" --check "$cell"
        measure_pair "$binary" "$cell"
        ratio="$(awk -v ours="$ours" -v reference="$reference" \
            'BEGIN { if (reference == 0) print "nan"; else printf "%.6f", ours / reference }')"
        printf '%s\t%s\t%s\t%s\t%s\n' \
            "$partition" "$cell" "$ours" "$reference" "$ratio" >>"$output"
    done < <("$binary" "--list-$partition")
done

echo "wrote $output, $plans and $backends"
