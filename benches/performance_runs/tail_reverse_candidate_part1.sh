#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
export PATH="$root/target/tools/installed/bin:$PATH"
export RUSTC_WRAPPER=
export CARGO_BUILD_JOBS=1
export REGEXITY_MUTANTS=1
export PYTHONDONTWRITEBYTECODE=1

exec python3 benches/performance_runs/corpus_batch_measure.py \
    --stage candidate \
    --production-ref 1f17ffdd8b9a930538ae403fc5475917aa2eb0f0 \
    --expected-source-fingerprint 38a737b64d8d2cbd79c77591c8a159003f5ae27601625c2ca9ba9dee5aab5685 \
    --manifest benches/performance_runs/corpus_scope_owners/anchor.json.gz \
    --shard-index 0 --shard-count 1 \
    --partition-index 1 --partition-count 2 \
    --batch-size 8 --timeout-seconds 300 --build-timeout-seconds 900 \
    --output benches/performance_runs/tail_reverse_candidate_part1.json.gz \
    --work "$root/target/tail-reverse-part1" \
    --target-dir "$root/target/tail-reverse-build1"
