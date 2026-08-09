#!/usr/bin/env bash
set -euo pipefail

root=$(git rev-parse --show-toplevel)
cd "$root"
output="${1:-tools/expression-bench/results/literal-miss.tsv}"
stem="${output%.tsv}"
mkdir -p "$(dirname "$output")"
source crates/regexity/benches/gungraun_measure.sh
export GUNGRAUN_COMMAND_HARNESS="${GUNGRAUN_COMMAND_HARNESS:-$root/tools/expression-bench/direct_callgrind_command.sh}"

binary=$(
    EXPRESSION_BENCH_LEN=0 cargo build \
        --manifest-path tools/expression-bench/Cargo.toml \
        --profile primary-calibration --bin primary-attribution --message-format=json |
        python3 -c '
import json
import sys
for line in sys.stdin:
    record = json.loads(line)
    if record.get("target", {}).get("name") == "primary-attribution" and record.get("executable"):
        print(record["executable"])
'
)
if [[ -z "$binary" || ! -x "$binary" ]]; then
    echo "Cargo did not produce the primary attribution executable" >&2
    exit 1
fi

python3 - "$binary" "${stem}.metadata.json" <<'PY'
import hashlib
import json
import platform
import subprocess
import sys
from pathlib import Path

binary = Path(sys.argv[1])
metadata = {
    "architecture": platform.machine(),
    "profile": "primary-calibration (fat LTO)",
    "compiler": subprocess.check_output(["rustc", "-vV"], text=True).strip(),
    "counter": subprocess.check_output(["valgrind", "--version"], text=True).strip(),
    "source_revision": subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
    "tracked_diff_sha256": hashlib.sha256(subprocess.check_output(["git", "diff"])).hexdigest(),
    "binary": str(binary),
    "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
    "max_relative_error": 0.20,
    "training": "needle at 256 and 4096 bytes; coefficients fixed before holdout validation",
}
Path(sys.argv[2]).write_text(json.dumps(metadata, indent=2) + "\n")
PY

printf 'partition\tfamily\tlength\tcohort\tinstructions\tpredicted\n' > "$output"
while IFS=$'\t' read -r kind family; do
    work=$("$binary" --work "$family")
    if grep -q '^selected[[:space:]].*sparse_scan_work: Some(3125)' <<< "$work"; then
        cohort=yes
    else
        cohort=no
    fi
    for length in 256 8192; do
        for regime in sparse dense; do
            "$binary" "$family" "$length" "$regime" selected --check >/dev/null
            IFS=$'\t' read -r predicted ignored term \
                < <("$binary" --predict "$family" "$length" "$regime")
            expected=1626
            if [[ "$regime" == sparse ]]; then
                expected=$((1626 + (length * 3110 + 9999) / 10000))
            fi
            if (( predicted != expected )); then
                echo "$family/$length/$regime: existing match curve changed" >&2
                exit 1
            fi
        done
    done
    for length in 256 257 4096 4097 8192 8193; do
        partition=held-out
        if [[ "$kind" == calibration && ( "$length" == 256 || "$length" == 4096 ) ]]; then
            partition=calibration
        fi
        "$binary" "$family" "$length" miss selected --check >/dev/null
        base=$(gungraun_instructions "$binary" "$family" "$length" miss selected --empty)
        total=$(gungraun_instructions "$binary" "$family" "$length" miss selected)
        if (( total < base )); then
            echo "$family/$length: negative instruction delta" >&2
            exit 1
        fi
        IFS=$'\t' read -r predicted ignored term \
            < <("$binary" --predict "$family" "$length" miss)
        printf '%s\t%s\t%s\t%s\t%s\t%s\n' \
            "$partition" "$family" "$length" "$cohort" "$((total-base))" "$predicted" >> "$output"
    done
done < <("$binary" --literal-miss-cases)
"$binary" --work primary-exact-literal --operations > "${stem}.operations.tsv"

python3 - "$output" "${stem}.operations.tsv" <<'PY'
import csv
import sys

with open(sys.argv[1], newline="") as source:
    rows = list(csv.DictReader(source, delimiter="\t"))
active = {
    "primary-exact-literal", "literal-miss-bytes", "literal-miss-foobar",
    "literal-miss-qwerty", "literal-miss-repeated",
}
excluded = {"literal-miss-short", "literal-miss-long", "literal-miss-unicode"}
expected = {
    (family, str(length))
    for family in active | excluded
    for length in (256, 257, 4096, 4097, 8192, 8193)
}
actual = {(row["family"], row["length"]) for row in rows}
if actual != expected or len(rows) != len(expected):
    raise SystemExit("Literal miss matrix is incomplete or has duplicate cells")
for row in rows:
    if row["family"] in active:
        if row["cohort"] != "yes":
            raise SystemExit(f"{row['family']}: calibrated cohort was not selected")
        measured = int(row["instructions"])
        if measured <= 0:
            raise SystemExit(f"{row['family']}: nonpositive measurement")
        error = abs(int(row["predicted"]) - measured) / measured
        if error > 0.20:
            raise SystemExit(f"{row['family']}/{row['length']}: error {error:.2%} exceeds 20%")
    elif row["cohort"] != "no" or int(row["predicted"]) != 1626:
        raise SystemExit(f"{row['family']}: excluded shape's model changed")
for partition in ("calibration", "held-out"):
    cells = [row for row in rows if row["family"] in active and row["partition"] == partition]
    maximum = max(abs(int(row["predicted"]) - int(row["instructions"])) / int(row["instructions"]) for row in cells)
    print(f"{partition}: {len(cells)} cells, maximum error {maximum:.2%}")
with open(sys.argv[2], newline="") as source:
    operations = list(csv.DictReader(source, delimiter="\t"))
selected = {row["variant"]: row for row in operations if row["variant"].startswith("selected/")}
if "selected/Find" not in selected or "selected/Anchored" not in selected:
    raise SystemExit("Operation projection report is incomplete")
for name, row in selected.items():
    scan = "Some(3125)" if name == "selected/Find" else "None"
    setup = "Some(2350)" if name == "selected/Find" else "None"
    if f"sparse_scan_work: {scan}" not in row["work"] or f"sparse_setup_cost: {setup}" not in row["work"]:
        raise SystemExit(f"{name}: miss calibration leaked or was lost")
PY
