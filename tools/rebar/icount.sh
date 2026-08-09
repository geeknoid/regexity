#!/usr/bin/env bash
# Compare Regexity with rebar's rust/regex runner using warmed retired
# instructions. The checked-in file records absolute counts and the compiler
# decisions that produced them. The gate rejects relative regressions because
# absolute counts vary with the toolchain and host; TODO B2 tracks the
# competitive floor separately.

set -euo pipefail

ROOT="${1:-}"
MODE="${2:-}"
[ -n "$ROOT" ] || {
    echo "usage: tools/rebar/icount.sh REBAR_CHECKOUT [--write]" >&2
    exit 2
}
[ "$MODE" = "" ] || [ "$MODE" = "--write" ] || {
    echo "unknown argument '$MODE'" >&2
    exit 2
}

REPO="$(cd "$(dirname "$0")/../.." && pwd)"
TOOL="$REPO/tools/rebar"
BASELINE="$TOOL/rebar_icount_baseline.tsv"
REBAR_REV=463d00f31887
actual_rev="$(git -C "$ROOT" rev-parse HEAD)"
case "$actual_rev" in
    "$REBAR_REV"*) ;;
    *)
        echo "rebar must be at $REBAR_REV, got $actual_rev" >&2
        exit 1
        ;;
esac

[ "$(uname -m)" = x86_64 ] || {
    echo "the recorded comparison requires x86_64-v3" >&2
    exit 1
}
command -v valgrind >/dev/null
command -v callgrind_annotate >/dev/null

defs="$(find "$ROOT/benchmarks/definitions/curated" -maxdepth 1 \
    -type f -name '*.toml' -print | sort | paste -sd:)"
export RUSTFLAGS="-C target-cpu=x86-64-v3"
REBAR_DEFS="$defs" REBAR_REGEXES_DIR="$ROOT/benchmarks/regexes" \
    cargo build --release --manifest-path "$TOOL/Cargo.toml" --quiet
cargo build --release --manifest-path "$ROOT/Cargo.toml" --quiet

inventory="$(mktemp)"
result="$(mktemp)"
klv="$(mktemp)"
regexity_cg="$(mktemp)"
regex_cg="$(mktemp)"
regexity_out="$(mktemp)"
regex_out="$(mktemp)"
"$TOOL/target/release/regexity-rebar" --inventory > "$inventory"

printf 'benchmark\tregexity\tregex\tadvantage_percent\tmodel\tstrategy\tgenerated_bytes\tmemoized\tfused_leading_run\temitted_funcs\talternation_switches\tbackend\trustc\tregex_version\trebar_revision\n' > "$result"

tail -n +2 "$BASELINE" | cut -f1 | while IFS= read -r benchmark; do
    "$ROOT/target/release/rebar" klv -d "$ROOT/benchmarks" \
        --max-iters 1 --max-warmup-iters 0 \
        --max-time 1ns --max-warmup-time 0ns \
        "$benchmark" > "$klv"

    valgrind --quiet --tool=callgrind --instr-atstart=no \
        --callgrind-out-file="$regexity_cg" \
        "$TOOL/target/release/regexity-rebar" < "$klv" > "$regexity_out"
    valgrind --quiet --tool=callgrind --instr-atstart=no \
        --callgrind-out-file="$regex_cg" \
        "$TOOL/target/release/regex-reference" < "$klv" > "$regex_out"

    regexity_count="$(awk -F, 'NF == 2 { print $2; exit }' "$regexity_out")"
    regex_count="$(awk -F, 'NF == 2 { print $2; exit }' "$regex_out")"
    [ -n "$regexity_count" ] && [ "$regexity_count" = "$regex_count" ] || {
        echo "$benchmark answer mismatch: regexity=$regexity_count regex=$regex_count" >&2
        exit 1
    }

    regexity_ir="$(callgrind_annotate --inclusive=no --threshold=100 \
        "$regexity_cg" 2>/dev/null |
        awk '/PROGRAM TOTALS/ { gsub(",", "", $1); total = $1 } END { print total }')"
    regex_ir="$(callgrind_annotate --inclusive=no --threshold=100 \
        "$regex_cg" 2>/dev/null |
        awk '/PROGRAM TOTALS/ { gsub(",", "", $1); total = $1 } END { print total }')"
    if [ "$regexity_ir" -ge "$regex_ir" ]; then
        echo "$benchmark lost: regexity=$regexity_ir regex=$regex_ir" >&2
    fi
    advantage="$(awk -v a="$regexity_ir" -v b="$regex_ir" \
        'BEGIN { printf "%.3f", 100 * (b - a) / b }')"
    facts="$(awk -F '\t' -v name="$benchmark" '$1 == name {
        printf "%s\t%s\t%s\t%s\t%s\t%s\t%s", $2, $3, $4, $5, $6, $7, $8
    }' "$inventory")"
    [ -n "$facts" ] || {
        echo "$benchmark is missing from the generated inventory" >&2
        exit 1
    }
    printf '%s\t%s\t%s\t%s\t%s\tx86-64-v3\t%s\t%s\t%s\n' \
        "$benchmark" "$regexity_ir" "$regex_ir" "$advantage" "$facts" \
        "$(rustc --version | tr ' ' '_')" \
        "$("$TOOL/target/release/regex-reference" --version)" \
        "$actual_rev" | tee -a "$result"
done

if [ "$MODE" = "--write" ]; then
    cp "$result" "$BASELINE"
else
    awk -F '\t' '
        NR == FNR && FNR > 1 {
            strategy[$1] = $6
            advantage[$1] = $4
            next
        }
        FNR > 1 && strategy[$1] != $6 {
            printf "%s strategy changed: %s -> %s\n", $1, strategy[$1], $6 > "/dev/stderr"
            failed = 1
        }
        FNR > 1 && $4 < advantage[$1] {
            printf "%s advantage regressed: %.3f%% -> %.3f%%\n",
                $1, advantage[$1], $4 > "/dev/stderr"
            failed = 1
        }
        END { exit failed }
    ' "$BASELINE" "$result"
fi

if [ -n "${REGEXITY_REBAR_RESULT:-}" ]; then
    cp "$result" "$REGEXITY_REBAR_RESULT"
fi

rm -f "$inventory" "$result" "$klv" "$regexity_cg" "$regex_cg" \
    "$regexity_out" "$regex_out"
