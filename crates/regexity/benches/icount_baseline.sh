#!/usr/bin/env bash
# Drive the feature-level instruction-count suite and diff it against the
# checked-in baseline.
#
# Instruction counts, unlike wall-clock time, are deterministic and independent
# of machine load, which is what makes a *checked-in* baseline possible at all.
# Without one, every performance change re-derives its own before-numbers by
# hand, and "no performance claim without a measurement" stays a rule people
# remember rather than one the tooling enforces.
#
#   benches/icount_baseline.sh                compare every case to the baseline
#   benches/icount_baseline.sh --write        regenerate the baseline
#   benches/icount_baseline.sh class/         compare cases matching a prefix
#   benches/icount_baseline.sh --baseline F   compare against F instead
#   benches/icount_baseline.sh --allow-new    treat unknown cases as informational
#   benches/icount_baseline.sh --bench B      drive a different icount harness
#   benches/icount_baseline.sh --isolate C    measure C in a binary of its own
#   benches/icount_baseline.sh --allow-improved   an improvement is already recorded
#   benches/icount_baseline.sh --cases F      measure exactly the cases F names
#   benches/icount_baseline.sh --text         measure .text bytes, not instructions
#   benches/icount_baseline.sh --downstream   compare against a default-profile build
#   benches/icount_baseline.sh --backend B    force a SIMD arm and measure it
#
# `--cases` takes a file of case names, one per line, `#` for comments, and is
# how the pull-request gate selects its tier: the full suite under callgrind, on
# both sides of a merge base, does not fit the budget a gate has to fit, and a
# gate that does not fit its budget is one people route around. Every name in the
# file must exist in the harness, and a name that does not is a hard error rather
# than a skip -- a renamed case would otherwise shrink the gate silently, which
# is the one failure a named subset is exposed to that a whole-suite run is not.
#
# The comparison is symmetric: a case that moves by more than the tolerance in
# *either* direction fails. An improvement is the more dangerous of the two,
# because it looks like good news and needs no explanation, so it lands without
# the baseline being regenerated and every later run measures against a number
# that no longer describes the code. That is not hypothetical -- `loop/general`
# was found 14.2% below its recorded value and bisected to a commit that should
# have regenerated the baseline and did not, which is exactly the drift a
# committed baseline exists to prevent. The message for an improvement therefore
# says to regenerate rather than to investigate.
#
# `--allow-improved` says the caller has established by other means that the
# improvement was recorded. Only CI has such means: see `release.yml`, which
# compares head against the merge base measured on the same runner, where an
# improvement is the expected outcome of a performance branch and the question is
# whether the branch also updated the checked-in file.
#
# `--isolate` answers the question the shared-binary suite cannot. Every case
# compile into one binary, so changing the code emitted for one pattern shifts
# LLVM's inlining and layout decisions for the others; cases have moved 4-16% in
# the report while being instruction-identical in isolation, and a gate whose
# movements are routinely spurious is a gate reviewers learn to wave through.
# `--isolate` rebuilds the harness with `--cfg icount_isolate --cfg
# icount_case="<name>"`, which compiles the suite down to that one case, and
# measures the result. Absolute numbers from an isolated binary are not
# comparable to baseline numbers from the shared one -- the process contains
# different code -- so isolate mode reports rather than judges. The comparison it
# is for is the same case, isolated, on two revisions: identical numbers say the
# movement in the suite was codegen churn and not a regression.
#
# It is deliberately not the default. Isolation costs a rebuild per case, and the
# shared binary is the honest measurement of the crate as anyone actually links
# it; isolation is the follow-up question asked of a case that moved.
#
# `--text` swaps the dimension. Everything else in this script counts retired
# instructions, which is what a matcher costs to *run*; `--text` counts the bytes
# of machine code it compiles to, which is what it costs an instruction cache and
# what whole-binary layout churn is made of. `tests/codegen_size.rs` already pins
# the Rust source the compiler emits, and the two are not interchangeable:
# straight-line delegation is cheap source that costs almost no `.text`, and a
# bounded repetition is the reverse. It implies isolation -- `.text` for a binary
# holding every matcher is one number for all of them -- so it costs a release
# build per case and requires `--cases` rather than defaulting to the suite. The
# reported number is the isolated binary's `.text` less that of a harness built
# with a case name no case has, the same subtraction `--empty` performs for
# instructions and for the same reason.
#
# `--downstream` measures the same cases in two binaries: the one this workspace
# builds and the one a user gets. Every other number here is taken under
# `[profile.release] lto = "fat", codegen-units = 1` with `-C
# target-cpu=x86-64-v3` from `.cargo/config.toml` -- a fair choice for comparing
# against the `regex` crate on equal terms, and the wrong one for predicting what
# a dependent pays. It reports and stops: the two are different artefacts, so
# neither number belongs in the other's baseline. What it found is recorded in
# `benches/codegen_cases.rs`.
#
# `--backend` answers the question every other mode here shares an assumption
# about. Each of them measures whichever SIMD arm the measuring host detects --
# AVX2 on every machine this project has ever been benchmarked on -- so SSE2, the
# scalar fallback and NEON are executed only by the correctness tests, which
# assert agreement and measure nothing. It rebuilds the tree with
# `--cfg regexity_backend="<name>"`, which the library reads in `select_backend`,
# and the harness is asked afterwards which arm it actually dispatches to: a flag
# that stopped reaching the library would otherwise record the detected backend
# under three different baseline names. `native` is the detected arm, reported
# rather than checked, since it is the one value that cannot be checked against
# itself. There is no `avx2`: calling an AVX2 function on a CPU without AVX2 is
# undefined behaviour and a build flag cannot know what it will run on, so a host
# that has it reaches that arm as `native` and one that does not cannot measure
# it at all.
#
# Each arm keeps its own baseline (`benches/icount_<arm>_baseline.txt`) over
# `benches/backend_tier.txt`, the cases that actually enter a scanner. They are
# report-only in CI: they are absolute counts from a developer machine, and the
# gate that blocks is the merge-base one, which measures whichever arm its runner
# selects.
#
# `--bench` selects which harness to drive. Two exist and they measure opposite
# halves of the crate: `icount` (the default) measures what a *generated matcher*
# costs at run time, and `codegen_icount` measures what the *compiler* costs to
# produce it. They share this driver rather than duplicating its callgrind
# bookkeeping, and each keeps its own baseline file next to it.
#
# `--baseline` and `--allow-new` exist for the CI gate, which cannot use the
# checked-in file: it was generated on a developer machine and a runner's
# toolchain produces different absolute numbers for reasons unrelated to the
# change. Instead CI measures the merge base and the head *on the same runner*
# and diffs those, which is machine-independent by construction. A branch that
# adds a case has no merge-base number for it, hence `--allow-new`; a branch that
# regenerated `icount_baseline.txt` has recorded its improvements already, hence
# `--allow-improved`.
#
# Each case is measured twice: once running the workload, and once with
# `--empty`, which does the same startup and corpus materialisation but skips
# the workload. The reported number is the difference, so it is the construct's
# own cost rather than the cost of a process that happens to contain it.
#
# The baseline is machine-specific in its absolute values — a different CPU,
# compiler or standard library moves every number. It is the *deltas* between
# runs on one machine that the suite is for. Regenerate deliberately, in the
# same commit as the change that moved the numbers, and say why in the message.

set -euo pipefail

cd "$(dirname "$0")/.."
BENCH=icount
BASELINE=""

# Cases move by fractions of a percent from allocator and ASLR noise; anything
# under this is not a signal worth reporting.
# Whether the caller set it, so a mode with a different default can tell an
# explicit `TOLERANCE_PCT=1` from the absence of one.
TOLERANCE_SET="${TOLERANCE_PCT:+1}"
TOLERANCE_PCT="${TOLERANCE_PCT:-1}"

write=0
allow_new=0
cases_file=""
allow_improved=0
isolate=0
text=0
downstream=0
backend=""
filter=""
pending=""
for arg in "$@"; do
    if [ -n "$pending" ]; then
        case "$pending" in
            baseline) BASELINE="$arg" ;;
            bench) BENCH="$arg" ;;
            cases) cases_file="$arg" ;;
            backend) backend="$arg" ;;
        esac
        pending=""
        continue
    fi
    case "$arg" in
        --write) write=1 ;;
        --allow-new) allow_new=1 ;;
        --allow-improved) allow_improved=1 ;;
        --isolate) isolate=1 ;;
        --text) text=1 ;;
        --downstream) downstream=1 ;;
        --baseline) pending=baseline ;;
        --bench) pending=bench ;;
        --cases) pending=cases ;;
        --backend) pending=backend ;;
        *) filter="$arg" ;;
    esac
done
[ -z "$pending" ] || { echo "--$pending needs a value" >&2; exit 1; }

case "$BENCH" in
    icount | literal_set_icount | stress_icount) FEATURES=() ;;
    # The compiler lives behind the `codegen` feature.
    codegen_icount) FEATURES=(--features codegen) ;;
    *) echo "unknown bench '$BENCH'" >&2; exit 1 ;;
esac

# `--text` swaps the dimension, not the machinery: the baseline file, the
# symmetric comparison, `--write` and the tolerance all work the same way,
# because a byte count and an instruction count are both counts. Only `measure`
# changes.
if [ "$text" = 1 ]; then
    [ "$BENCH" = icount ] || { echo "--text applies only to --bench icount" >&2; exit 1; }
    [ "$isolate" = 0 ] || { echo "--text is already isolated; drop --isolate" >&2; exit 1; }
    # Isolation is not optional here. `.text` for a binary holding every matcher
    # is one number for all of them, which is not a per-pattern measurement at
    # all, and attribution is the whole point of this dimension.
    #
    # It costs a release build per case, so the selection has to be deliberate: a
    # bare `--text` would build one binary per case in the suite. `--cases` is
    # required rather than defaulted, so what was measured is on the command line.
    [ -n "$cases_file" ] || { echo "--text needs --cases (a release build per case)" >&2; exit 1; }
    : "${BASELINE:=benches/text_size_baseline.txt}"
    # Bytes are not sampled, so this is not a noise tolerance the way the
    # instruction one is. It is the same 2% `codegen_size` allows emitted source,
    # for the same reason: a change worth making moves this by more.
    [ -n "$TOLERANCE_SET" ] || TOLERANCE_PCT=2
fi

# `--backend` forces a SIMD arm. The cfg has to reach the library rather than
# just the bench, so unlike the isolation cfgs it travels in `RUSTFLAGS` and the
# build lands in a target directory of its own -- the flag is part of every
# dependency's fingerprint, so sharing one directory would rebuild the world on
# every alternation.
#
# `.cargo/config.toml`'s `-C target-cpu=x86-64-v3` has to be repeated by hand:
# `RUSTFLAGS` replaces that table rather than adding to it, and silently dropping
# the target-cpu would make a per-backend comparison a comparison of two things
# at once. It is repeated only on x86_64, for the same reason the config file
# scopes it there: `rustc` does not know that CPU on aarch64 and the build would
# fail before measuring anything.
if [ -n "$backend" ]; then
    [ "$BENCH" = icount ] || { echo "--backend applies only to --bench icount" >&2; exit 1; }
    [ "$isolate" = 0 ] || { echo "--backend and --isolate cannot be combined" >&2; exit 1; }
    [ "$downstream" = 0 ] || { echo "--backend and --downstream cannot be combined" >&2; exit 1; }
    : "${BASELINE:=benches/icount_${backend}_baseline.txt}"
    export CARGO_TARGET_DIR="../../target/icount-backend-$backend"
    target_cpu=""
    [ "$(uname -m)" != x86_64 ] || target_cpu="-C target-cpu=x86-64-v3"
    export RUSTFLAGS="$target_cpu --cfg regexity_backend --cfg regexity_backend=\"$backend\""
fi
: "${BASELINE:=benches/${BENCH}_baseline.txt}"

# Only runtime matcher harnesses carry the isolation cfgs. `codegen_icount`
# measures the compiler rather than generated matcher code.
if [ "$isolate" = 1 ] && [ "$BENCH" != icount ] && [ "$BENCH" != stress_icount ]; then
    echo "--isolate applies only to --bench icount or stress_icount" >&2
    exit 1
fi

# `--downstream` measures the same cases twice: once in the binary this
# repository builds and once in the one a user gets. It reports and stops -- the
# two are not the same artefact, so neither number belongs in the other's
# baseline, and the question it answers is whether the repository's profile is a
# fair proxy, which is a comparison and not a gate.
if [ "$downstream" = 1 ]; then
    [ "$text" = 0 ] || { echo "--downstream and --text cannot be combined" >&2; exit 1; }
    [ "$isolate" = 0 ] || { echo "--downstream and --isolate cannot be combined" >&2; exit 1; }
    [ "$write" = 0 ] || { echo "--downstream does not write a baseline" >&2; exit 1; }
fi

[ "$text" = 1 ] || command -v valgrind >/dev/null ||
    { echo "valgrind is required" >&2; exit 1; }
[ "$text" = 0 ] || command -v size >/dev/null ||
    { echo "binutils' size(1) is required by --text" >&2; exit 1; }

# The path cargo reports for what it just built, read from its JSON output.
#
# Picking the newest executable out of `deps/` looks equivalent and is not.
# `cargo rustc` does not rebuild when it has already built the same command line,
# so nothing is written, and the newest mtime then belongs to whichever case was
# built last -- which is the *normal* case for the isolation mode, whose whole
# job is measuring one case on two revisions. Cargo reports the artifact whether
# it rebuilt or not, so this is right in both.
artifact() {
    grep -o '"executable":"[^"]*"' | tail -1 | cut -d '"' -f 4
}

BIN=$(cargo build --release --bench "$BENCH" "${FEATURES[@]}" --quiet \
        --message-format=json-render-diagnostics | artifact)
[ -x "${BIN:-}" ] || { echo "could not locate the $BENCH binary" >&2; exit 1; }

# The arm that was asked for has to be the arm that runs. `native` is whatever
# this CPU detects, so it is the one value that cannot be checked against itself;
# it is reported instead, because a baseline named `native` means nothing without
# it.
if [ -n "$backend" ]; then
    got=$("$BIN" --backend)
    if [ "$backend" = native ]; then
        echo "native backend on this host: $got" >&2
    elif [ "$got" != "$backend" ]; then
        echo "asked for the $backend arm and got $got" >&2
        exit 1
    fi
fi

# The same harness as `$BIN`, built the way a downstream user builds: cargo's
# default release profile instead of this workspace's `lto = "fat",
# codegen-units = 1`, and no `-C target-cpu=x86-64-v3` from `.cargo/config.toml`.
#
# The profile comes from `--config`, which overrides the manifest's
# `[profile.release]` unambiguously. The target-cpu cannot: it is set in
# `.cargo/config.toml` under `[target.'cfg(target_arch = "x86_64")']`, and
# `build.rustflags=[]` does not touch that table -- an override that silently
# does nothing, and would leave this mode reporting an x86-64-v3 build as if it
# were a baseline one. `CARGO_ENCODED_RUSTFLAGS` takes precedence over every
# rustflags table there is, and unlike `RUSTFLAGS` an empty value means "set, and
# empty" rather than "unset". A target directory of its own, or the two profiles
# would evict each other's artefacts on every invocation.
#
# Because a silent no-op override is the failure this mode is most exposed to,
# the flags are checked rather than assumed: rustc is asked which target features
# it would compile with, and the answer has to differ on the two sides. Both
# directions are asserted, so a guard that stopped seeing `avx2` anywhere would
# fail rather than pass everything.
downstream_build() {
    DOWN_BIN=$(CARGO_TARGET_DIR=../../target/icount-downstream \
        CARGO_ENCODED_RUSTFLAGS="" \
        cargo build --release --bench "$BENCH" "${FEATURES[@]}" --quiet \
            --message-format=json-render-diagnostics \
            --config 'profile.release.lto=false' \
            --config 'profile.release.codegen-units=16' | artifact)
    [ -x "${DOWN_BIN:-}" ] || { echo "could not locate the downstream binary" >&2; exit 1; }
    avx2_enabled ||
        { echo "this workspace no longer compiles with avx2; there is nothing to compare against" >&2; exit 1; }
    ! avx2_enabled CARGO_ENCODED_RUSTFLAGS= CARGO_TARGET_DIR=../../target/icount-downstream ||
        { echo "the downstream build still enables avx2; the rustflags override did nothing" >&2; exit 1; }
}

# Does a build under the given environment compile with avx2 on?
#
# `--print cfg` makes rustc report and exit, so each side is asked in the target
# directory it was just built in and nothing is rebuilt to answer.
avx2_enabled() {
    env "$@" cargo rustc --release --bench "$BENCH" "${FEATURES[@]}" --quiet -- --print cfg 2>/dev/null |
        grep -q 'target_feature="avx2"'
}

# Isolated builds go to a target directory of their own. Sharing one would let
# `cargo rustc` overwrite the shared binary with a single-case one, and every
# later run of this script -- including the gate -- would then be measuring a
# binary containing one case while reporting it as the suite.
ISO_TARGET=../../target/icount-isolate

# Rebuild the harness containing only $1, and leave its path in $BIN.
#
# `cargo rustc` rather than `RUSTFLAGS`, so the cfgs reach the bench target only:
# under `RUSTFLAGS` they would be part of every dependency's fingerprint and each
# case would rebuild the entire tree rather than one file.
isolate_build() {
    local name="$1" report want=1 held
    # `--none` is a name no case has, so the gate keeps nothing. It is how
    # `--text` prices the harness itself; see `text_measure`.
    [ "$name" != --none ] || want=0
    BIN=$(CARGO_TARGET_DIR="$ISO_TARGET" cargo rustc --release --bench "$BENCH" --quiet \
            --message-format=json-render-diagnostics \
            -- --cfg icount_isolate --cfg "icount_case=\"$name\"" | artifact)
    [ -x "${BIN:-}" ] || { echo "could not locate the isolated icount binary" >&2; exit 1; }
    # Believing an isolated number requires proving it came from an isolated
    # binary. A stale artifact, a cfg that failed to reach the target, or a
    # misspelled case name all produce a binary that measures fine and means
    # something else; each of them fails one of these two checks.
    report=$("$BIN" --isolation)
    [ "$report" = "isolated $want" ] || {
        echo "isolating '$name' produced '$report', wanted 'isolated $want'" >&2
        exit 1
    }
    held=$("$BIN" --list)
    [ "$want" = 1 ] || name=""
    [ "$held" = "$name" ] || {
        echo "isolated binary holds '$held', not '$name'" >&2
        exit 1
    }
}

# Retired instructions for one invocation, with callgrind's own output discarded.
ir() {
    valgrind --tool=callgrind --callgrind-out-file=/dev/null "$@" 2>&1 >/dev/null |
        sed -n 's/.*refs: *\([0-9,]*\).*/\1/p' | tr -d ,
}

# `.text` bytes of the isolated binary for $1, less the bytes a harness holding
# no case at all costs.
#
# The subtraction is the same idea as the `--empty` one below and for the same
# reason: what is wanted is the pattern's footprint, not the footprint of a
# process that happens to contain it. Because each case is built into a binary of
# its own and the link garbage-collects, the difference also picks up the runtime
# helpers that case pulls in -- which belong to it, since another pattern would
# not have brought them.
EMPTY_TEXT=""

text_of() {
    size -A "$1" | awk '$1 == ".text" { print $2 }'
}

text_measure() {
    local name="$1"
    if [ -z "$EMPTY_TEXT" ]; then
        # A case name no case has. `isolated 0` is the check that it really
        # selected nothing rather than, say, silently keeping the suite.
        isolate_build --none
        EMPTY_TEXT=$(text_of "$BIN")
    fi
    isolate_build "$name"
    echo $(( $(text_of "$BIN") - EMPTY_TEXT ))
}

# Retired instructions for $2 in the binary $1.
ir_case() {
    local bin="$1" name="$2" total empty delta
    total=$(ir "$bin" "$name")
    empty=$(ir "$bin" --empty "$name")
    delta=$(( total - empty ))
    # A fully anchored case can cost less than the run-to-run variation in the
    # calibration run itself, which shows up as a small negative. Report it as
    # zero rather than as a number whose sign invites over-reading.
    [ "$delta" -lt 0 ] && delta=0
    echo "$delta"
}

measure() {
    local name="$1"
    if [ "$text" = 1 ]; then
        text_measure "$name"
        return
    fi
    ir_case "$BIN" "$name"
}

if [ -n "$cases_file" ]; then
    # Not combinable with a filter: both narrow the run, and a gate that is
    # narrowed twice is one whose actual coverage nobody can read off the
    # command line.
    [ -z "$filter" ] || { echo "--cases and a filter cannot be combined" >&2; exit 1; }
    [ -f "$cases_file" ] || { echo "no such file: $cases_file" >&2; exit 1; }
    mapfile -t known < <("$BIN" --list)
    cases=()
    unknown=0
    while read -r name || [ -n "$name" ]; do
        case "$name" in ''|'#'*) continue ;; esac
        if printf '%s\n' "${known[@]}" | grep -Fxq -- "$name"; then
            cases+=("$name")
        else
            echo "'$name' in $cases_file is not a case in the $BENCH suite" >&2
            unknown=1
        fi
    done < "$cases_file"
    [ "$unknown" = 0 ] || exit 1
    [ "${#cases[@]}" -gt 0 ] || { echo "$cases_file names no cases" >&2; exit 1; }
else
    mapfile -t cases < <("$BIN" --list | { [ -n "$filter" ] && grep -F "$filter" || cat; })
    [ "${#cases[@]}" -gt 0 ] || { echo "no cases matched '$filter'" >&2; exit 1; }
fi

# Isolate mode reports and stops. It does not write a baseline: a file of
# isolated numbers next to a file of shared ones invites diffing the two, and
# they measure different binaries. Compare an isolated number against the same
# case isolated on another revision, which is what the mode exists for.
if [ "$downstream" = 1 ]; then
    downstream_build
    printf '%-34s %12s %12s %8s\n' CASE REPO DOWNSTREAM DELTA
    for name in "${cases[@]}"; do
        here=$(ir_case "$BIN" "$name")
        there=$(ir_case "$DOWN_BIN" "$name")
        printf '%-34s %12s %12s %7s%%\n' "$name" "$here" "$there" \
            "$(awk -v a="$here" -v b="$there" 'BEGIN { printf "%+.1f", a ? (b - a) * 100 / a : 0 }')"
    done
    exit 0
fi

if [ "$isolate" = 1 ]; then
    [ "$write" = 0 ] || { echo "--isolate does not write a baseline" >&2; exit 1; }
    printf '%-34s %12s\n' CASE ISOLATED
    for name in "${cases[@]}"; do
        isolate_build "$name"
        printf '%-34s %12s\n' "$name" "$(measure "$name")"
    done
    exit 0
fi

if [ "$write" = 1 ]; then
    {
        if [ "$text" = 1 ]; then
            echo "# .text bytes per $BENCH case, less an empty harness's."
            echo "# Regenerate with benches/icount_baseline.sh --text --cases $cases_file --write."
        elif [ -n "$backend" ]; then
            echo "# Retired instructions per case on the $backend SIMD arm, workload only."
            echo "# Regenerate with benches/icount_baseline.sh --backend $backend --cases $cases_file --write."
        else
            echo "# Retired instructions per $BENCH case, workload only."
            echo "# Regenerate with benches/icount_baseline.sh --bench $BENCH --write."
        fi
        echo "# host: $(uname -m) $(rustc --version)"
        for name in "${cases[@]}"; do
            printf '%s\t%s\n' "$name" "$(measure "$name")"
        done
    } > "$BASELINE.tmp"
    mv "$BASELINE.tmp" "$BASELINE"
    echo "wrote $BASELINE (${#cases[@]} cases)"
    exit 0
fi

[ -f "$BASELINE" ] || { echo "no baseline; run with --write" >&2; exit 1; }

regressions=0
improvements=0
uncertifiable=0
printf '%-34s %12s %12s %8s\n' CASE BASELINE NOW DELTA
while read -r name; do
    base=$(awk -F'\t' -v n="$name" '$1 == n { print $2 }' "$BASELINE")
    now=$(measure "$name")
    # A case the baseline does not mention, and a case whose baseline is `0`, are
    # both cases this gate cannot say anything about. They used to be reported and
    # then passed, which is the worst of the three options: `0` made the
    # percentage arithmetic below substitute "no change" for "no signal", so three
    # cases sat permanently exempt and `surface/is-match` could have risen from 0
    # to five million instructions without failing anything. Refuse to certify
    # instead. A case that genuinely costs nothing measurable needs a `repeat`
    # count (see `Feature::reps`), not an exemption.
    if [ -z "$base" ]; then
        # Under `--allow-new` this is a case the branch introduced, which is a
        # normal thing for a branch to do and not a reason to fail it.
        if [ "$allow_new" = 1 ]; then
            printf '%-34s %12s %12s %8s\n' "$name" - "$now" "NEW"
            continue
        fi
        printf '%-34s %12s %12s %8s\n' "$name" - "$now" "NO BASELINE"
        uncertifiable=$((uncertifiable + 1))
        continue
    fi
    if [ "$base" -eq 0 ]; then
        printf '%-34s %12s %12s %8s\n' "$name" "$base" "$now" "ZERO BASELINE"
        uncertifiable=$((uncertifiable + 1))
        continue
    fi
    pct=$(awk -v b="$base" -v n="$now" 'BEGIN { printf "%.1f", (n - b) * 100.0 / b }')
    flag=""
    # Symmetric, because the baseline rots in both directions. A case that got
    # 20% faster used to print its delta and pass, so the improvement landed
    # unrecorded, every later run measured against a stale number, and the file
    # drifted from the code it describes -- which is what happened to
    # `loop/general`, found at -14.2% and bisected to a commit that should have
    # regenerated the baseline and did not.
    if awk -v p="$pct" -v t="$TOLERANCE_PCT" 'BEGIN { exit !(p > t) }'; then
        flag=" REGRESSED"
        regressions=$((regressions + 1))
    elif awk -v p="$pct" -v t="$TOLERANCE_PCT" 'BEGIN { exit !(-p > t) }'; then
        # Under `--allow-improved` the caller has already established that the
        # improvement *was* recorded, so reporting it is all that is wanted. See
        # the CI gate, where the recorded-ness is a property of the branch's diff
        # rather than of the measurement.
        if [ "$allow_improved" = 1 ]; then
            flag=" improved"
        else
            flag=" UNRECORDED IMPROVEMENT"
            improvements=$((improvements + 1))
        fi
    fi
    printf '%-34s %12s %12s %7s%%%s\n' "$name" "$base" "$now" "$pct" "$flag"
done < <(printf '%s\n' "${cases[@]}")

status=0
if [ "$regressions" != 0 ]; then
    echo "$regressions case(s) regressed by more than ${TOLERANCE_PCT}%" >&2
    status=1
fi
if [ "$improvements" != 0 ]; then
    echo "$improvements case(s) improved by more than ${TOLERANCE_PCT}% and the baseline" \
         "does not know it. This is not something to investigate: regenerate with" >&2
    if [ "$text" = 1 ]; then
        echo "    benches/icount_baseline.sh --text --cases $cases_file --write" >&2
    elif [ -n "$backend" ]; then
        echo "    benches/icount_baseline.sh --backend $backend --cases $cases_file --write" >&2
    else
        echo "    benches/icount_baseline.sh --bench $BENCH --write" >&2
    fi
    echo "in the same commit as the change that earned it, and say why in the message." >&2
    status=1
fi
if [ "$uncertifiable" != 0 ]; then
    echo "$uncertifiable case(s) have no usable baseline; regenerate with --write" >&2
    status=1
fi
exit "$status"
