#!/usr/bin/env bash
# Measure line/region coverage once, and print the regions no test reaches.
#
# Deliberately not a gate, and deliberately not run in CI on every push. This
# project uses mutation testing to judge whether tests are any good; a coverage
# percentage is a poor target and an easy one to satisfy without adding a single
# assertion. The one question coverage answers soundly is "is there any test at
# all that reaches this line", so that -- not the number -- is what this prints.
#
# Two caveats to read the output with, both established by running it:
#
#  1. Doc tests are under-attributed. `--doctests` moved only 3 of 246 regions
#     even though several of the zero regions have doc examples that plainly
#     exercise them. Treat a zero region as "no integration test reaches this".
#  2. Generic code is reported per monomorphization, so a `#[must_use]`
#     accessor on a generic type shows tens of thousands of zero-count
#     instances. This script merges by line, which is the useful view.
#
# See `COVERAGE.md` for the triage of the run this script produces.
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
target="${CARGO_TARGET_DIR:-/tmp/regexity-coverage}"
json="$target/coverage.json"
mkdir -p "$target"

(
  cd "$repo"
  CARGO_TARGET_DIR="$target" cargo llvm-cov --workspace --all-features \
    --json --output-path "$json" "$@"
)

python3 - "$json" "$repo" <<'PY'
import json, sys
report, repo = sys.argv[1], sys.argv[2].rstrip('/') + '/'
data = json.load(open(report))['data'][0]
def merge(ls):
    out = []
    for l in ls:
        if out and l == out[-1][1] + 1:
            out[-1][1] = l
        else:
            out.append([l, l])
    return out
total = 0
for f in sorted(data['files'], key=lambda f: f['filename']):
    name = f['filename']
    if not name.startswith(repo + 'crates/'):
        continue
    rel = name[len(repo):]
    if '/src/' not in rel or '/../' in rel:
        continue
    lines = {}
    for line, _col, count, has_count, *_ in f['segments']:
        if has_count:
            lines[line] = lines.get(line, 0) + count
    zero = sorted(l for l, c in lines.items() if c == 0)
    if not zero:
        continue
    total += len(zero)
    spans = ', '.join(f'{a}' if a == b else f'{a}-{b}' for a, b in merge(zero))
    print(f'{rel}: {spans}')
print(f'\n{total} source lines are reached by no test.')
PY
