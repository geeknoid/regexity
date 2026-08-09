#!/usr/bin/env bash
set -euo pipefail

root=$(git rev-parse --show-toplevel)
cd "$root"
output="${1:-tools/expression-bench/results/bounded-cps.tsv}"
baseline="${2:-}"
stem="${output%.tsv}"
mkdir -p "$(dirname "$output")"
source crates/regexity/benches/gungraun_measure.sh
direct_harness="$root/tools/expression-bench/direct_callgrind_command.sh"
if [[ -n "${GUNGRAUN_COMMAND_HARNESS:-}" && "$GUNGRAUN_COMMAND_HARNESS" != "$direct_harness" ]]; then
    echo "Bounded CPS attribution requires the direct named-region harness" >&2
    exit 1
fi
export GUNGRAUN_COMMAND_HARNESS="$direct_harness"
binary="${BOUNDED_CPS_ATTRIBUTION_BINARY:-}"
if [[ -z "$binary" ]]; then
    binary=$(
        EXPRESSION_BENCH_LEN=0 cargo build \
            --manifest-path tools/expression-bench/Cargo.toml \
            --profile primary-calibration --bin bounded-cps-attribution --message-format=json |
            python3 -c '
import json
import sys
for line in sys.stdin:
    record = json.loads(line)
    if record.get("target", {}).get("name") == "bounded-cps-attribution" and record.get("executable"):
        print(record["executable"])
'
    )
fi
if [[ -z "$binary" || ! -x "$binary" ]]; then
    echo "Bounded CPS attribution executable is missing or not executable" >&2
    exit 1
fi
export GUNGRAUN_CALLGRIND_TOGGLE=$("$binary" --profile-symbol)
if [[ "$GUNGRAUN_CALLGRIND_TOGGLE" != regexity_bench_bounded_cps_measure_boundary ]]; then
    echo "Bounded CPS attribution has an unexpected profiling boundary" >&2
    exit 1
fi
python3 - "$binary" "${stem}.metadata.json" <<'PY'
import hashlib
import json
import platform
import subprocess
import sys
from pathlib import Path

binary = Path(sys.argv[1]).resolve()
metadata = {
    "architecture": platform.machine(),
    "profile": "primary-calibration (fat LTO)",
    "compiler": subprocess.check_output(["rustc", "-vV"], text=True).strip(),
    "counter": subprocess.check_output(["valgrind", "--version"], text=True).strip(),
    "source_revision": subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
    "tracked_diff_sha256": hashlib.sha256(subprocess.check_output(["git", "diff"])).hexdigest(),
    "binary": str(binary),
    "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
    "collection": "empty-subtracted named function region; startup excluded",
    "profile_symbol": "regexity_bench_bounded_cps_measure_boundary",
}
Path(sys.argv[2]).write_text(json.dumps(metadata, indent=2) + "\n")
PY
"$binary" --plans > "${stem}.plans.tsv"
"$binary" --sample-check
printf 'family\tregime\tbytes\tcount\tinstructions\n' > "$output"
while IFS= read -r family; do
    for regime in background sparse dense unicode; do
        for length in 256 257 4096; do
            if ! timeout 30s "$binary" "$family" "$length" "$regime" --check; then
                echo "$family/$regime/$length: parity check failed or timed out" >&2
                exit 1
            fi
            answer=$("$binary" "$family" "$length" "$regime")
            count="${answer##*$'\t'}"
            if [[ ! "$count" =~ ^[0-9]+$ ]]; then
                echo "$family/$regime/$length: malformed Count result" >&2
                exit 1
            fi
            base=$(gungraun_instructions "$binary" "$family" "$length" "$regime" --empty)
            total=$(gungraun_instructions "$binary" "$family" "$length" "$regime")
            if (( total <= base )); then
                echo "$family/$regime/$length: nonpositive instruction delta" >&2
                exit 1
            fi
            printf '%s\t%s\t%s\t%s\t%s\n' "$family" "$regime" "$length" "$count" "$((total-base))" >> "$output"
        done
    done
done < <("$binary" --cases)
python3 - "$output" "$baseline" <<'PY'
import csv
import json
import sys
from pathlib import Path

path = Path(sys.argv[1])
rows = list(csv.DictReader(path.open(), delimiter="\t"))
keys = ("family", "regime", "bytes")
actual = {tuple(row[key] for key in keys): row for row in rows}
expected = {
    (family, regime, str(length))
    for family in ("negative", "stops", "positive", "optional", "ending", "boundary", "unbounded")
    for regime in ("background", "sparse", "dense", "unicode")
    for length in (256, 257, 4096)
}
if actual.keys() != expected or len(rows) != len(expected):
    raise SystemExit("Bounded CPS matrix is incomplete or duplicated")
if any(int(row["instructions"]) <= 0 for row in rows):
    raise SystemExit("Bounded CPS instruction deltas must be positive")
if sys.argv[2]:
    baseline = Path(sys.argv[2])
    old_rows = list(csv.DictReader(baseline.open(), delimiter="\t"))
    before = {tuple(row[key] for key in keys): row for row in old_rows}
    if before.keys() != expected or len(old_rows) != len(expected):
        raise SystemExit("Bounded CPS baseline is incomplete or duplicated")
    old = json.loads(baseline.with_suffix(".metadata.json").read_text())
    new = json.loads(path.with_suffix(".metadata.json").read_text())
    for field in ("architecture", "profile", "compiler", "counter", "collection", "profile_symbol"):
        if old.get(field) != new[field]:
            raise SystemExit(f"Bounded CPS baseline has different {field}")
    ratios = []
    for key, row in actual.items():
        if before[key]["count"] != row["count"]:
            raise SystemExit(f"{key}: Count changed from baseline")
        value = int(before[key]["instructions"])
        if value <= 0:
            raise SystemExit("Bounded CPS baseline instruction deltas must be positive")
        ratios.append((int(row["instructions"]) / value, key))
    worst, key = max(ratios)
    if worst > 1.05:
        raise SystemExit(f"{key}: {worst:.3f}x baseline exceeds the 5% envelope")
    print(f"Maximum before/after ratio: {worst:.3f} ({key})")
print(f"Measured {len(rows)} bounded CPS Count cells with oracle parity")
PY
