#!/usr/bin/env bash
set -euo pipefail

: "${REGEXITY_GUNGRAUN_COMMAND:?benchmark command is not set}"
output=$(mktemp)
trap 'rm -f "$output"' EXIT

arguments=()
if [[ -n "${REGEXITY_GUNGRAUN_ARGUMENTS:-}" ]]; then
    mapfile -t arguments <<<"$REGEXITY_GUNGRAUN_ARGUMENTS"
fi

collection=()
if [[ -n "${GUNGRAUN_CALLGRIND_TOGGLE:-}" ]]; then
    collection=(--collect-atstart=no "--toggle-collect=$GUNGRAUN_CALLGRIND_TOGGLE")
fi
valgrind --quiet --tool=callgrind --error-exitcode=99 \
    "${collection[@]}" \
    --callgrind-out-file="$output" \
    "$REGEXITY_GUNGRAUN_COMMAND" "${arguments[@]}" >/dev/null
awk '
    $1 == "summary:" { print "Instructions: " $2; found = 1 }
    END { if (!found) exit 1 }
' "$output"
