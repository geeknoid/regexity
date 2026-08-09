#!/usr/bin/env bash
# Compare each published crate's public API against its checked-in baseline.
#
# `cargo public-api diff` can only diff against a published version or another
# git commit; none of these crates is published yet, so the baseline is a file
# and the comparison is `diff`. Regenerate with `--write` after an *intended*
# API change, and let the resulting hunk be reviewed alongside the change.
#
# Needs nightly, for rustdoc's JSON output.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
crates=(regexity regexity_macros regexity_macros_impl)
write=0
[[ "${1:-}" == "--write" ]] && write=1

status=0
for crate in "${crates[@]}"; do
  actual="$(cargo public-api -p "$crate" --all-features --simplified --color never)"
  baseline="$here/$crate.txt"
  if (( write )); then
    printf '%s\n' "$actual" > "$baseline"
    echo "wrote $baseline"
    continue
  fi
  if ! diff -u "$baseline" <(printf '%s\n' "$actual"); then
    echo "error: $crate's public API differs from $baseline." >&2
    echo "       If the change is intended, rerun with --write and commit the diff." >&2
    status=1
  fi
done
exit "$status"
