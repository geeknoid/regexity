#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
source benches/gungraun_measure.sh

output="${1:-benches/alternation_candidate_attribution.tsv}"
plans="${output%.tsv}.plans.tsv"

binary="$(
    cargo build --release --bench alternation_candidate_attribution --message-format=json |
        python3 -c '
import json
import sys
for line in sys.stdin:
    message = json.loads(line)
    target = message.get("target", {})
    if target.get("name") == "alternation_candidate_attribution" and message.get("executable"):
        print(message["executable"])
'
)"
if [[ -z "$binary" ]]; then
    echo "alternation_candidate_attribution binary not found" >&2
    exit 1
fi

"$binary" --plans >"$plans"
iterations="$("$binary" --iterations)"
printf 'partition\tbranches\tselected_instructions\tforced_cps_instructions\tregex_instructions\tselected_vs_cps_ratio\tregex_vs_selected_ratio\n' >"$output"
while IFS= read -r branches; do
    counts=()
    for engine in selected forced-cps regex; do
        base="$(gungraun_instructions "$binary" "$branches" "$engine" --empty)"
        total="$(gungraun_instructions "$binary" "$branches" "$engine")"
        counts+=("$(((total - base) / iterations))")
    done
    selected_ratio="$(python3 -c 'import sys; print(f"{int(sys.argv[1]) / int(sys.argv[2]):.6f}")' "${counts[0]}" "${counts[1]}")"
    regex_ratio="$(python3 -c 'import sys; print(f"{int(sys.argv[2]) / int(sys.argv[1]):.6f}")' "${counts[0]}" "${counts[2]}")"
    if [[ "$branches" -le 32 ]]; then partition=calibration; else partition=held-out; fi
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' \
        "$partition" "$branches" "${counts[0]}" "${counts[1]}" "${counts[2]}" \
        "$selected_ratio" "$regex_ratio" >>"$output"
done < <("$binary" --list)

python3 - "$output" "$plans" <<'PY'
import csv
import sys

rows = list(csv.DictReader(open(sys.argv[1]), delimiter="\t"))
plans = list(csv.DictReader(open(sys.argv[2]), delimiter="\t"))
if {row["partition"] for row in rows} != {"calibration", "held-out"}:
    raise SystemExit("branch attribution needs disjoint calibration and held-out widths")
for row, plan in zip(rows, plans, strict=True):
    if plan["strategy"] != "BranchCandidates" or plan["find_backend"] != "BranchCandidates":
        raise SystemExit(
            f"{row['branches']} branches: selected branch family was not emitted; "
            "responsible term=structural_eligibility"
        )
    if plan["forced_find_backend"] != "Cps":
        raise SystemExit(
            f"{row['branches']} branches: CPS forcing failed; "
            "responsible term=forced_backend"
        )
    selected = int(row["selected_instructions"])
    forced = int(row["forced_cps_instructions"])
    dead_band = max(96, forced * 5 // 100)
    if selected > forced + dead_band:
        raise SystemExit(
            f"{row['branches']} branches: selected={selected} forced={forced} "
            f"dead_band={dead_band}; responsible term=candidate_density"
        )
print(f"P12 branch matrix: {len(rows)} pairs, "
      f"{sum(row['partition'] == 'held-out' for row in rows)} held-out")
PY

echo "wrote $output and $plans"
