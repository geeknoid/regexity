#!/usr/bin/env bash
#
# Check that every `exclude_re` entry in `mutants.toml` still matches at least one
# mutant.
#
# An exclusion names an *equivalent mutant*: one no test can kill. It earns its
# place by suppressing something. When the code it describes is refactored --
# renamed, moved to another file, rewritten, or deleted -- the entry stops matching
# and becomes silent dead weight. That is worse than useless: nothing fails, the
# justification comment now describes code that no longer exists, and the next
# reader trusts it. Worse still, a *line-scoped* entry whose lines merely shifted
# stops suppressing a mutant that is still there and still unkillable, so the run
# reports a false survivor and everyone learns to skim the survivor list.
#
# Both failure modes are invisible without this check, because `cargo mutants`
# applies `exclude_re` silently and never reports an entry that matched nothing.
#
# Note that `cargo mutants --list` *applies* `exclude_re`, so the unfiltered list
# has to be produced through a copy of the config with the exclusions removed. The
# copy lives in a temp dir; the repository's own config is never modified.
set -euo pipefail

cd "$(dirname "$0")/.."

config=".cargo/mutants.toml"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# The stripped config keeps `exclude_globs` and `test_workspace` -- the goal is a
# list of the mutants cargo-mutants would otherwise consider, not of every mutant
# in the tree.
sed '/^exclude_re = \[/,/^\]/d' "$config" >"$tmp/mutants.toml"
printf 'exclude_re = []\n' >>"$tmp/mutants.toml"

cargo mutants --config "$tmp/mutants.toml" --list >"$tmp/all.txt"
printf 'Considering %d mutants.\n\n' "$(wc -l <"$tmp/all.txt")"

# Pull the quoted regexes out of the `exclude_re` array. Entries use either quote
# style, so both are matched, and the closing `]` ends the array.
python3 - "$config" "$tmp/all.txt" <<'PY'
import re, sys

config, listing = sys.argv[1], sys.argv[2]
text = open(config, encoding="utf-8").read()
body = text.split("exclude_re = [", 1)[1].split("\n]", 1)[0]
patterns = [m.group(2) for m in re.finditer(r"""^\s*(['"])(.*)\1,\s*$""", body, re.M)]
mutants = open(listing, encoding="utf-8").read().splitlines()

if not patterns:
    sys.exit("no exclude_re entries found -- has the config format changed?")

# A *partial* parse is the dangerous one. An entry that loses its trailing comma,
# gets wrapped across two lines or picks up a trailing comment stops matching the
# grammar above, and everything below would then cheerfully report the entries it
# did see as healthy -- an exclusion nobody checks is exactly the silent dead
# weight this script exists to find. So account for every line in the array.
unparsed = [
    line
    for line in body.splitlines()
    if line.strip()
    and not line.lstrip().startswith("#")
    and not re.match(r"""^\s*(['"])(.*)\1,\s*$""", line)
]
if unparsed:
    print("lines inside exclude_re that were not parsed as entries:", file=sys.stderr)
    for line in unparsed:
        print(f"  {line}", file=sys.stderr)
    sys.exit(
        "\nEach of these would be skipped silently, leaving an exclusion "
        "unchecked.\nRe-format it to one quoted entry per line ending in a comma."
    )

dead = []
for p in patterns:
    n = sum(1 for m in mutants if re.search(p, m))
    if n == 0:
        dead.append(p)
    print(f"{n:4d}  {p}")

print(f"\n{len(patterns)} exclusions checked.")
if dead:
    print(f"\n{len(dead)} exclusion(s) match no mutant:", file=sys.stderr)
    for p in dead:
        print(f"  {p}", file=sys.stderr)
    sys.exit(
        "\nEach of these describes code that has since been refactored. Re-pin it to\n"
        "the current site (and check the justification still holds), or delete it if\n"
        "the code it described is gone."
    )
print("Every exclusion still suppresses something.")
PY
