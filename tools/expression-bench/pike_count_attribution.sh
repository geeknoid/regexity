#!/usr/bin/env bash
set -euo pipefail

root=$(git rev-parse --show-toplevel)
cd "$root"
output="${1:-tools/expression-bench/results/pike-count.tsv}"
scope="${2:-default}"
inventory_args=()
measure_args=()
lengths=(256 257 4096 4097)
variants=(selected nfa cps regex)
regimes=(background sparse dense unicode)
case "$scope" in
    default) ;;
    floor) inventory_args=(--floor) ;;
    scanner|scanner-alternatives|scanner-normalized|scanner-rejections)
        inventory_args=(--scanner)
        lengths=(256 257 4096 8192)
        regimes+=(unicode-dense)
        if [[ "$scope" == scanner-alternatives ]]; then
            inventory_args=(--scanner-alternatives)
            variants+=(count-cps)
        elif [[ "$scope" == scanner-normalized || "$scope" == scanner-rejections ]]; then
            inventory_args=("--$scope")
            measure_args=(--pointer)
            variants=(selected nfa cps count-cps)
            if [[ "$scope" == scanner-rejections ]]; then
                regimes=(prefix-only suffix-only failed-candidates long-decoys mixed-decoys)
            fi
        fi
        ;;
    unbanded)
        inventory_args=(--unbanded)
        lengths=(9 41 256 4096)
        variants=(selected nfa requested-cps regex)
        ;;
    *) echo "Unknown Count attribution scope: $scope" >&2; exit 1 ;;
esac
stem="${output%.tsv}"
mkdir -p "$(dirname "$output")"
source crates/regexity/benches/gungraun_measure.sh
direct_harness="$root/tools/expression-bench/direct_callgrind_command.sh"
if [[ -n "${GUNGRAUN_COMMAND_HARNESS:-}" && "$GUNGRAUN_COMMAND_HARNESS" != "$direct_harness" ]]; then
    echo "Public Count attribution requires the direct harness's named-region collection" >&2
    exit 1
fi
export GUNGRAUN_COMMAND_HARNESS="$direct_harness"
binary="${PIKE_COUNT_ATTRIBUTION_BINARY:-}"
if [[ -z "$binary" ]]; then
    binary=$(
        EXPRESSION_BENCH_LEN=0 cargo build \
            --manifest-path tools/expression-bench/Cargo.toml \
            --profile primary-calibration --bin pike-count-attribution --message-format=json |
            python3 -c '
import json
import sys
for line in sys.stdin:
    record = json.loads(line)
    if record.get("target", {}).get("name") == "pike-count-attribution" and record.get("executable"):
        print(record["executable"])
'
    )
fi
if [[ -z "$binary" || ! -x "$binary" ]]; then
    echo "Count attribution executable is missing or not executable" >&2
    exit 1
fi
export GUNGRAUN_CALLGRIND_TOGGLE=$("$binary" --profile-symbol "${measure_args[@]}")
expected_profile_symbol=regexity_bench_count_measure_boundary
if [[ "$scope" == scanner-normalized || "$scope" == scanner-rejections ]]; then
    expected_profile_symbol=regexity_bench_count_cps_measure_boundary
fi
if [[ "$GUNGRAUN_CALLGRIND_TOGGLE" != "$expected_profile_symbol" ]]; then
    echo "Count attribution has an unexpected profiling boundary" >&2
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
    "scope": "public Count evidence, not a calibration or promotion gate",
    "campaign": sys.argv[3],
    "collection": "empty-subtracted named function region; compilation/startup excluded",
    "profile_symbol": "regexity_bench_count_measure_boundary",
}
if sys.argv[3] == "scanner-alternatives":
    metadata["count_cps_profile_symbol"] = "regexity_bench_count_cps_measure_boundary"
elif sys.argv[3] in ("scanner-normalized", "scanner-rejections"):
    metadata["collection"] = "empty-subtracted common function-pointer region; compilation/startup excluded"
    metadata["profile_symbol"] = "regexity_bench_count_cps_measure_boundary"
    metadata["scope"] = "normalized public Count alternatives; attribution, not trained/held-out calibration"
Path(sys.argv[2]).write_text(json.dumps(metadata, indent=2) + "\n")
PY
"$binary" --plans "${inventory_args[@]}" > "${stem}.plans.tsv"
"$binary" --sample-check "${inventory_args[@]}"
printf 'family\tregime\tbytes\tvariant\tcount\tinstructions\n' > "$output"
while IFS= read -r name; do
    for regime in "${regimes[@]}"; do
        for length in "${lengths[@]}"; do
            if ! timeout 30s "$binary" "$name" "$length" "$regime" selected --check; then
                echo "$name/$regime/$length: Count parity check failed or timed out" >&2
                exit 1
            fi
            for variant in "${variants[@]}"; do
                if [[ "$variant" == count-cps || "$scope" == scanner-normalized || "$scope" == scanner-rejections ]]; then
                    export GUNGRAUN_CALLGRIND_TOGGLE="$("$binary" --profile-symbol count-cps)"
                    if [[ "$GUNGRAUN_CALLGRIND_TOGGLE" != regexity_bench_count_cps_measure_boundary ]]; then
                        echo "Function-pointer Count has an unexpected profiling boundary" >&2
                        exit 1
                    fi
                else
                    export GUNGRAUN_CALLGRIND_TOGGLE=regexity_bench_count_measure_boundary
                fi
                answer=$("$binary" "$name" "$length" "$regime" "$variant" "${measure_args[@]}")
                count="${answer##*$'\t'}"
                if [[ ! "$count" =~ ^[0-9]+$ ]]; then
                    echo "$name/$regime/$length/$variant: malformed Count result" >&2
                    exit 1
                fi
                base=$(gungraun_instructions "$binary" "$name" "$length" "$regime" "$variant" --empty "${measure_args[@]}")
                total=$(gungraun_instructions "$binary" "$name" "$length" "$regime" "$variant" "${measure_args[@]}")
                if (( total <= base )); then
                    echo "$name/$regime/$length/$variant: nonpositive instruction delta" >&2
                    exit 1
                fi
                printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$name" "$regime" "$length" "$variant" "$count" "$((total-base))" >> "$output"
            done
        done
    done
done < <("$binary" --cases "${inventory_args[@]}")

python3 - "$output" "${stem}.plans.tsv" "$scope" <<'PY'
import csv
import sys

with open(sys.argv[1], newline="") as source:
    rows = list(csv.DictReader(source, delimiter="\t"))
with open(sys.argv[2], newline="") as source:
    plans = list(csv.DictReader(source, delimiter="\t"))
if sys.argv[3] == "unbanded":
    families = {"floor-fixed", "floor-partition"}
    lengths = (9, 41, 256, 4096)
    generated_variants = ("selected", "nfa", "requested-cps")
elif sys.argv[3] == "floor":
    families = {"floor-assignment", "floor-separator"}
    lengths = (256, 257, 4096, 4097)
    generated_variants = ("selected", "nfa", "cps")
else:
    families = {"user-agent", "lazy-capture", "compact-capture", "nullable-capture"}
    lengths = (256, 257, 4096, 4097)
    generated_variants = ("selected", "nfa", "cps")
regimes = ("background", "sparse", "dense", "unicode")
if sys.argv[3] in ("scanner", "scanner-alternatives", "scanner-normalized", "scanner-rejections"):
    families = {"user-agent", "scanner-short", "scanner-nullable", "scanner-positive"}
    lengths = (256, 257, 4096, 8192)
    regimes += ("unicode-dense",)
    if sys.argv[3] in ("scanner-alternatives", "scanner-normalized", "scanner-rejections"):
        generated_variants += ("count-cps",)
    if sys.argv[3] == "scanner-rejections":
        regimes = ("prefix-only", "suffix-only", "failed-candidates", "long-decoys", "mixed-decoys")
measured_variants = generated_variants if sys.argv[3] in ("scanner-normalized", "scanner-rejections") else (*generated_variants, "regex")
expected = {(family, regime, str(n), variant) for family in families for regime in regimes for n in lengths for variant in measured_variants}
actual = {(r["family"], r["regime"], r["bytes"], r["variant"]) for r in rows}
if actual != expected or len(rows) != len(expected):
    raise SystemExit("Public Count matrix is incomplete or duplicated")
expected_plans = {(family, variant) for family in families for variant in generated_variants}
if {(r["family"], r["variant"]) for r in plans} != expected_plans or len(plans) != len(expected_plans):
    raise SystemExit("Public Count route inventory is incomplete or duplicated")
answers = {}
for row in rows:
    key = row["family"], row["regime"], row["bytes"]
    answers.setdefault(key, set()).add(int(row["count"]))
    if int(row["instructions"]) <= 0:
        raise SystemExit(f"{key}: nonpositive instruction delta")
if any(len(values) != 1 for values in answers.values()):
    raise SystemExit("Measured variants disagree on their public Count answer")
print(f"Measured {len(rows)} public Count cells with complete variant/oracle parity")
PY
