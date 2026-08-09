#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
    echo "usage: $0 OUTPUT.tsv" >&2
    exit 2
fi

root="$(cd "$(dirname "$0")/../../.." && pwd)"
arguments=(--output "$1")
if [[ -n "${REGEXITY_CORPUS_LOSS_START:-}" ]]; then
    arguments+=(--start "$REGEXITY_CORPUS_LOSS_START")
fi
if [[ -n "${REGEXITY_CORPUS_LOSS_LIMIT:-}" ]]; then
    arguments+=(--limit "$REGEXITY_CORPUS_LOSS_LIMIT")
fi
python3 "$root/tools/expression-bench/loss_cases.py" "${arguments[@]}"
