#!/usr/bin/env bash
set -euo pipefail

root=$(git rev-parse --show-toplevel)
cd "$root"
output="${1:-tools/expression-bench/results/pike-idle.tsv}"
gate="${2:-}"
baseline="${3:-}"
scope="${4:-default}"
inventory_args=()
if [[ "$scope" == absolute ]]; then
    inventory_args=(--absolute)
elif [[ "$scope" != default ]]; then
    echo "Unknown Pike attribution scope: $scope" >&2
    exit 1
fi
if [[ $# -gt 4 || ( -n "$gate" && "$gate" != --gate ) || ( -n "$baseline" && "$gate" != --gate ) ]]; then
    echo "usage: bash tools/expression-bench/pike_idle_scan.sh [OUTPUT] [--gate [BASELINE_TSV [default|absolute]]]" >&2
    exit 1
fi
stem="${output%.tsv}"
mkdir -p "$(dirname "$output")"
source crates/regexity/benches/gungraun_measure.sh
direct_harness="$root/tools/expression-bench/direct_callgrind_command.sh"
if [[ -n "${GUNGRAUN_COMMAND_HARNESS:-}" && "$GUNGRAUN_COMMAND_HARNESS" != "$direct_harness" ]]; then
    echo "Pike attribution requires the direct harness's named-region collection" >&2
    exit 1
fi
export GUNGRAUN_COMMAND_HARNESS="$direct_harness"

binary="${PIKE_ATTRIBUTION_BINARY:-}"
if [[ -z "$binary" ]]; then
    binary=$(
        EXPRESSION_BENCH_LEN=0 cargo build \
            --manifest-path tools/expression-bench/Cargo.toml \
            --profile primary-calibration --bin pike-attribution --message-format=json |
            python3 -c '
import json
import sys
for line in sys.stdin:
    record = json.loads(line)
    if record.get("target", {}).get("name") == "pike-attribution" and record.get("executable"):
        print(record["executable"])
'
    )
fi
if [[ -z "$binary" || ! -x "$binary" ]]; then
    echo "Pike attribution executable is missing or not executable" >&2
    exit 1
fi
export GUNGRAUN_CALLGRIND_TOGGLE=$("$binary" --profile-symbol)
if [[ "$GUNGRAUN_CALLGRIND_TOGGLE" != regexity_bench_pike_measure_boundary ]]; then
    echo "Pike attribution has an unexpected profiling boundary" >&2
    exit 1
fi
python3 - "$binary" "${stem}.metadata.json" "$scope" <<'PY'
import hashlib
import json
import platform
import subprocess
import sys
from pathlib import Path

binary = Path(sys.argv[1]).resolve()
metadata = {
    "architecture": platform.machine(),
    "profile": "primary-calibration (fat LTO); overrides must use the same profile",
    "compiler": subprocess.check_output(["rustc", "-vV"], text=True).strip(),
    "counter": subprocess.check_output(["valgrind", "--version"], text=True).strip(),
    "source_revision": subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
    "tracked_diff_sha256": hashlib.sha256(subprocess.check_output(["git", "diff"])).hexdigest(),
    "binary": str(binary),
    "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
    "collection": "empty-subtracted named function region; startup excluded",
    "profile_symbol": "regexity_bench_pike_measure_boundary",
    "campaign": sys.argv[3],
}
Path(sys.argv[2]).write_text(json.dumps(metadata, indent=2) + "\n")
PY
"$binary" --geometric-plans "${inventory_args[@]}" > "${stem}.plans.tsv"
printf 'name\tregime\tbytes\tinstructions\n' > "$output"
while IFS= read -r name; do
    for regime in sparse unicode; do
        "$binary" --geometric-match-check "$name" "$regime" 256
    done
    for regime in sparse dense unicode; do
        for length in 256 4096 8192; do
            "$binary" --geometric-check "$name" "$regime" "$length"
            base=$(gungraun_instructions "$binary" --geometric "$name" "$regime" "$length" --empty)
            total=$(gungraun_instructions "$binary" --geometric "$name" "$regime" "$length")
            if (( total < base )); then
                echo "$name/$regime/$length: negative instruction delta" >&2
                exit 1
            fi
            printf '%s\t%s\t%s\t%s\n' "$name" "$regime" "$length" "$((total-base))" >> "$output"
        done
    done
done < <("$binary" --geometric-list "${inventory_args[@]}")

python3 - "$output" "${stem}.plans.tsv" "$gate" "$baseline" "$scope" <<'PY'
import csv
import json
import sys
from pathlib import Path

with open(sys.argv[1], newline="") as source:
    rows = list(csv.DictReader(source, delimiter="\t"))
with open(sys.argv[2], newline="") as source:
    plans = list(csv.DictReader(source, delimiter="\t"))
names = {row["name"] for row in plans}
expected_names = {
    "idle-erased", "idle-tagged", "idle-three", "idle-wide", "idle-unicode",
    "direct-erased", "direct-tagged", "compact-erased", "compact-tagged",
    "compact-prefix-erased", "compact-prefix-tagged",
}
if sys.argv[5] == "absolute":
    expected_names = {"absolute-erased", "absolute-tagged"}
if names != expected_names or len(plans) != len(names):
    raise SystemExit("Pike plan inventory is incomplete or duplicated")
expected = {(name, regime, str(n)) for name in names for regime in ("sparse", "dense", "unicode") for n in (256, 4096, 8192)}
actual = {(r["name"], r["regime"], r["bytes"]) for r in rows}
if actual != expected or len(rows) != len(expected):
    raise SystemExit("Pike idle matrix is incomplete or duplicated")
measurements = {(r["name"], r["regime"], int(r["bytes"])): int(r["instructions"]) for r in rows}
if any(value <= 0 for value in measurements.values()):
    raise SystemExit("Pike instruction deltas must be positive")
if sys.argv[4]:
    baseline = Path(sys.argv[4])
    before_metadata = json.loads(baseline.with_suffix(".metadata.json").read_text())
    after_metadata = json.loads(Path(sys.argv[1]).with_suffix(".metadata.json").read_text())
    for field in ("architecture", "profile", "compiler", "counter", "collection", "profile_symbol", "campaign"):
        if before_metadata.get(field) != after_metadata[field]:
            raise SystemExit(f"Pike baseline has a different {field}")
    with baseline.open(newline="") as source:
        before_rows = list(csv.DictReader(source, delimiter="\t"))
    before = {(r["name"], r["regime"], int(r["bytes"])): int(r["instructions"]) for r in before_rows}
    if before.keys() != measurements.keys() or len(before_rows) != len(before) or any(value <= 0 for value in before.values()):
        raise SystemExit("Pike baseline cells are incomplete, duplicated or nonpositive")
    ratios = [(value / before[key], key) for key, value in measurements.items()]
    worst, key = max(ratios)
    if worst > 1.05:
        raise SystemExit(f"{key}: {worst:.3f}x the baseline exceeds the 5% regression envelope")
    print(f"Maximum before/after ratio: {worst:.3f} ({key}); all cells within 5%")
if sys.argv[3] == "--gate":
    for plan in plans:
        enabled = plan["name"] in {"idle-erased", "idle-tagged", "idle-three", "direct-erased", "direct-tagged"}
        if plan.get("start_scan") != str(enabled).lower():
            raise SystemExit(f"{plan['name']}: idle scanner eligibility changed")
        entry_enabled = plan["name"] in {"compact-prefix-erased", "compact-prefix-tagged"}
        if plan.get("entry_scan") != str(entry_enabled).lower():
            raise SystemExit(f"{plan['name']}: entry scanner eligibility changed")
    for name in ("idle-erased", "idle-tagged", "idle-three", "compact-prefix-erased", "compact-prefix-tagged"):
        if name not in names:
            continue
        for regime in ("sparse", "unicode"):
            short = measurements[name, regime, 4096]
            long = measurements[name, regime, 8192]
            slope = (long - short) / 4096
            if not 0 <= slope <= 4 or long > 40_000:
                raise SystemExit(f"{name}/{regime}: idle scan regressed: slope={slope:.3f}, total={long}")
            print(f"{name}/{regime}: {slope:.3f} instructions/byte; {long} at 8192 bytes")
print(f"Measured {len(rows)} Pike cells with oracle parity")
PY
