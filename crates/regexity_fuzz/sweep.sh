#!/usr/bin/env bash
#
# A deep differential sweep against a rotating pattern pool.
#
# `cargo test --workspace` always compiles the same pool, because
# `REGEXITY_FUZZ_SEED` defaults to 1 and nothing varies it. That makes the fuzz
# targets a regression suite wearing a fuzzer's clothes: they re-prove known
# ground on every run and find nothing new unless a human remembers to change
# the environment. This script is the thing that remembers.
#
# Why the rotation lives here and not in `build.rs`:
#
#   Cargo re-runs a build script only when one of its declared inputs changes,
#   and there is no way to declare "the wall clock" as an input. A date-derived
#   *default* seed inside `build.rs` would therefore be read once, baked into
#   the compiled pool, and never revisited -- it would look like it rotated
#   while in fact freezing whatever day the pool was first built on. That is
#   strictly worse than an honestly fixed seed, because it would also make a
#   failure hard to reproduce.
#
#   So the seed is rotated from outside, where a clock actually exists.
#
# Reproducing a failure needs nothing but the report: every mismatch and every
# watchdog abort prints `REGEXITY_FUZZ_SEED` and `REGEXITY_FUZZ_PATTERNS`, and
# re-exporting those two values recompiles exactly the pool that failed.
#
# Those two reproduce our side of the comparison. The other side is whichever
# `regex` and `fancy-regex` cargo resolved, so the report names their versions
# too and `Cargo.lock` is tracked, which together make an oracle bump a
# reviewable commit rather than a mismatch on a day nothing changed.
#
# Usage:
#   ./sweep.sh                 # today's pool, default depth
#   ./sweep.sh 7               # a specific seed
#   REGEXITY_FUZZ_PATTERNS=1000 ./sweep.sh
#
# Exit status:
#   0  every comparison agreed and every case finished promptly
#   1  an answer was wrong (or the run failed for any other reason)
#   2  every comparison agreed, but a case ran past the reporting threshold
#
# Suitable for a scheduler (cron, or CI once it exists) at any cadence; the
# default seed changes once per UTC day.

set -euo pipefail

cd "$(dirname "$0")"

SEED="${1:-$(date -u +%Y%m%d)}"
PATTERNS="${REGEXITY_FUZZ_PATTERNS:-500}"
# Bolero's per-target iteration count. The fixed corpora run regardless; this
# only scales the randomised half.
ITERATIONS="${BOLERO_RANDOM_ITERATIONS:-50000}"

echo "regexity fuzz sweep"
echo "  REGEXITY_FUZZ_SEED=${SEED}"
echo "  REGEXITY_FUZZ_PATTERNS=${PATTERNS}"
echo "  BOLERO_RANDOM_ITERATIONS=${ITERATIONS}"
echo
echo "To reproduce anything this finds, re-export the two REGEXITY_FUZZ_*"
echo "values above; they are also printed with every mismatch."
echo

export REGEXITY_FUZZ_SEED="${SEED}"
export REGEXITY_FUZZ_PATTERNS="${PATTERNS}"
export BOLERO_RANDOM_ITERATIONS="${ITERATIONS}"
# The growth sweep is off in the default `cargo test` path because it measures
# wall time and a saturated machine makes that meaningless. A sweep run is the
# one place it belongs: it is the only check here that looks for backtracking
# blowups rather than wrong answers.
export REGEXITY_GROWTH=1

# Where the run is captured, so the exit status can be classified from what was
# actually reported rather than from cargo's single "something failed" code.
OUT="$(mktemp -t regexity-sweep.XXXXXX)"
trap 'rm -f "${OUT}"' EXIT

# Each pattern becomes two compiled matchers (reduced and unreduced), so a deep
# pool is a large build. Bound the parallelism rather than the pool: rustc's
# peak memory scales with the number of concurrent codegen units, and a runaway
# build is the one failure mode the watchdog cannot catch.
#
# Not `exec`, because the exit status is classified below.
set +e
cargo test --jobs "${CARGO_BUILD_JOBS:-4}" -p regexity_fuzz -- --nocapture 2>&1 | tee "${OUT}"
STATUS="${PIPESTATUS[0]}"
set -e

if [[ "${STATUS}" -eq 0 ]]; then
  exit 0
fi

# A sweep is a batch, and its two kinds of bad news want different responses. A
# wrong answer is a defect in `regexity` and stops everything; a case that ran
# past the watchdog's reporting threshold is a performance finding about a
# pattern the generator produced, and every comparison in that sweep still ran
# and agreed. Reporting both as exit 1 means a nightly job cannot page on the
# first without also paging on the second.
#
# The test harness marks a slow-case failure with REGEXITY-SLOW-CASE (see
# `report_slow` in tests/fuzz.rs); every wrong-answer report says "mismatch".
# So: slow cases and no mismatch is exit 2, anything else is exit 1.
if grep -q 'REGEXITY-SLOW-CASE' "${OUT}" && ! grep -q 'mismatch' "${OUT}"; then
  echo
  echo "sweep: every comparison agreed; one or more cases were too slow (exit 2)"
  exit 2
fi

exit 1
