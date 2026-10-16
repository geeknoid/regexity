#!/usr/bin/env bash
set -euo pipefail

if [[ "${P12_ALLOW_HISTORICAL_PROCESS_SUBTRACTION:-0}" != 1 ]]; then
    printf '%s\n' \
        'P12 process-subtraction measurements are historical diagnostics, not acceptance evidence.' \
        'Use benches/performance_runs/p12_replay.py --shard {0,1,2} --stage baseline --output <repository-path>.json for actual warmed Gungraun named-region Ir.' \
        'To inspect the old diagnostic only, explicitly set P12_ALLOW_HISTORICAL_PROCESS_SUBTRACTION=1.' >&2
    exit 2
fi
printf '%s\n' 'WARNING: historical P12 process subtraction enabled; this output is INVALID for performance acceptance.' >&2

cd "$(dirname "$0")/.."
source benches/gungraun_measure.sh

output="${1:-benches/p12_family_attribution.tsv}"
stem="${output%.tsv}"
plans="${stem}.plans.tsv"
codegen="${stem}.codegen.tsv"
inventory="${stem}.inventory.tsv"
census="${stem}.census.tsv"
dispatch="${stem}.dispatch.tsv"

binary="$(
    cargo build --release --bench p12_family_attribution --message-format=json |
        python3 -c '
import json
import sys
for line in sys.stdin:
    message = json.loads(line)
    if message.get("target", {}).get("name") == "p12_family_attribution" and message.get("executable"):
        print(message["executable"])
'
)"
[[ -n "$binary" ]]
GUNGRAUN_COMMAND_HARNESS="$(
    find ../../target/release/deps -maxdepth 1 -type f \
        -name 'command_gungraun-*' -executable -print -quit
)"
if [[ -z "$GUNGRAUN_COMMAND_HARNESS" ]]; then
    GUNGRAUN_COMMAND_HARNESS="$(
        cargo build --release --bench command_gungraun --message-format=json |
            python3 -c '
import json
import sys
for line in sys.stdin:
    message = json.loads(line)
    if message.get("target", {}).get("name") == "command_gungraun" and message.get("executable"):
        print(message["executable"])
'
    )"
fi
export GUNGRAUN_COMMAND_HARNESS

"$binary" --plans >"$plans"
"$binary" --inventory >"$inventory"
"$binary" --dispatch >"$dispatch"
printf 'partition\tfamily\tlength\tdensity\tvariant\tinstructions\tpredicted_work\tresponsible_term\n' >"$output"
printf 'family\tvariant\tmacro_instructions\tsource_bytes\tbenchmark_text_data_bytes\tbenchmark_file_bytes\n' >"$codegen"

while IFS=$'\t' read -r partition family length density; do
    IFS=$'\t' read -r predicted_selected predicted_forced responsible_term \
        < <("$binary" --predict "$family" "$length" "$density")
    for variant in selected forced; do
        base="$(gungraun_instructions "$binary" "$family" "$length" "$density" "$variant" --empty)"
        total="$(gungraun_instructions "$binary" "$family" "$length" "$density" "$variant")"
        if [[ "$variant" == selected ]]; then
            predicted="$predicted_selected"
        else
            predicted="$predicted_forced"
        fi
        printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' \
            "$partition" "$family" "$length" "$density" "$variant" \
            "$((total - base))" "$predicted" "$responsible_term" >>"$output"
    done
    "$binary" "$family" "$length" "$density" selected --check >/dev/null
done < <("$binary" --cells)

empty_codegen="$(gungraun_instructions "$binary" --codegen-empty)"
size_line="$(size "$binary" | tail -1)"
benchmark_text_data_bytes="$(printf '%s\n' "$size_line" | awk '{print $1 + $2}')"
benchmark_file_bytes="$(stat -c '%s' "$binary")"
while IFS= read -r family; do
    for variant in selected forced; do
        total="$(gungraun_instructions "$binary" --codegen "$family" "$variant")"
        source="$("$binary" --codegen "$family" "$variant")"
        printf '%s\t%s\t%s\t%s\t%s\t%s\n' \
            "$family" "$variant" "$((total - empty_codegen))" "$source" \
            "$benchmark_text_data_bytes" "$benchmark_file_bytes" >>"$codegen"
    done
done < <("$binary" --cases)

python3 - "$output" "$plans" "$codegen" "$inventory" "$dispatch" "$census" <<'PY'
import csv
import sys

runtime = list(csv.DictReader(open(sys.argv[1]), delimiter="\t"))
plans = {
    row["family"]: row
    for row in csv.DictReader(open(sys.argv[2]), delimiter="\t")
}
codegen = list(csv.DictReader(open(sys.argv[3]), delimiter="\t"))
inventory = list(csv.reader(open(sys.argv[4]), delimiter="\t"))
dispatches = {
    row["family"]: row
    for row in csv.DictReader(open(sys.argv[5]), delimiter="\t")
}
census_path = sys.argv[6]

if len(inventory) != 24:
    raise SystemExit(
        f"P12 count inventory has {len(inventory)} rows, expected 24; "
        "responsible term=inventory"
    )
aliases = [row for row in inventory if row[1] == "structural-alias"]
if aliases != [[
    "count-folded-literal-probe",
    "structural-alias",
    "normalized-to-CountKernel(LiteralSet)",
]]:
    raise SystemExit(
        "P12 folded-probe normalization proof is missing; "
        "responsible term=structural_eligibility"
    )

by_cell = {}
for row in runtime:
    key = (row["family"], int(row["length"]), row["density"])
    row["instructions"] = int(row["instructions"])
    row["predicted_work"] = int(row["predicted_work"])
    by_cell.setdefault(key, {})[row["variant"]] = row

if not by_cell:
    raise SystemExit("P12 matrix has no runtime cells")
if {row["partition"] for row in runtime} != {"calibration", "held-out"}:
    raise SystemExit("P12 matrix must contain disjoint calibration and held-out partitions")

paired = 0
sole = 0
held_out = 0
census = []
for family, plan in plans.items():
    eligible = int(plan["eligible"])
    calibration = plan["calibration"]
    cells = [(key, values) for key, values in by_cell.items() if key[0] == family]
    if len(cells) != 8:
        raise SystemExit(f"{family}: expected 8 cells, got {len(cells)}")
    if eligible == 1:
        sole += 1
        if calibration != "SoleEligible":
            raise SystemExit(
                f"{family}: sole eligible family is mislabeled {calibration}; "
                "responsible term=calibration_provenance"
            )
        continue
    paired += 1
    if calibration != "MeasuredHeldOut":
        raise SystemExit(
            f"{family}: competing family is not measurement-certified ({calibration}); "
            "responsible term=calibration_provenance"
        )
    for (key, values) in cells:
        if len(values) != 2:
            raise SystemExit(f"{key}: missing selected or forced measurement")
        selected = values["selected"]
        forced = values["forced"]
        dead_band = max(96, forced["instructions"] * 5 // 100)
        if selected["instructions"] > forced["instructions"] + dead_band:
            raise SystemExit(
                f"{key}: selected={selected['instructions']} "
                f"forced={forced['instructions']} "
                f"dead_band={dead_band}; "
                f"responsible term={selected['responsible_term']}"
            )
        measured_ratio = selected["instructions"] / max(1, forced["instructions"])
        predicted_ratio = selected["predicted_work"] / max(1, forced["predicted_work"])
        ratio_error = max(
            measured_ratio / max(predicted_ratio, 1e-12),
            predicted_ratio / max(measured_ratio, 1e-12),
        )
        if ratio_error > 3.25:
            raise SystemExit(
                f"{key}: measured_ratio={measured_ratio:.3f} "
                f"predicted_ratio={predicted_ratio:.3f} tolerance=3.25; "
                f"responsible term={selected['responsible_term']}"
            )
        if next(row["partition"] for row in runtime
                if row["family"] == key[0]
                and int(row["length"]) == key[1]
                and row["density"] == key[2]) == "held-out":
            held_out += 1

    dispatch = dispatches.get(family)
    if dispatch is None:
        raise SystemExit(f"{family}: missing CodegenFacts dispatch record")
    selected_material = 0
    forced_material = 0
    dead_band_cells = 0
    selected_total = 0
    forced_total = 0
    for _, values in cells:
        selected = values["selected"]["instructions"]
        forced = values["forced"]["instructions"]
        selected_total += selected
        forced_total += forced
        dead_band = max(96, max(selected, forced) * 5 // 100)
        if selected + dead_band < forced:
            selected_material += 1
        elif forced + dead_band < selected:
            forced_material += 1
        else:
            dead_band_cells += 1
    if dispatch["banded"] == "true":
        if dispatch["decision"] != "Accepted":
            raise SystemExit(
                f"{family}: banded dispatch has decision {dispatch['decision']}"
            )
        classification = "generated-crossover"
        proof = "CodegenFacts arms; count_family_attribution sparse/dense held-outs"
    elif selected_material and forced_material:
        raise SystemExit(
            f"{family}: both candidates materially win measured cells but no "
            "generated dispatch exists"
        )
    elif selected_material:
        classification = "selected-static-dominance"
        proof = "selected wins every material calibration/held-out cell"
    elif forced_material:
        classification = "forced-static-dominance"
        proof = "forced wins every material calibration/held-out cell"
    else:
        classification = "dead-band-equivalence"
        proof = "all calibration/held-out cells are within 5% or 96 instructions"
    census.append({
        "family": family,
        "kind": plan["kind"],
        "selected": plan["selected"],
        "forced": plan["forced"],
        "classification": classification,
        "decision": dispatch["decision"],
        "thresholds": dispatch["thresholds"],
        "density_probe": dispatch["density_probe"],
        "selected_material_cells": selected_material,
        "forced_material_cells": forced_material,
        "dead_band_cells": dead_band_cells,
        "selected_instructions": selected_total,
        "forced_instructions": forced_total,
        "source_delta": int(plan["source_selected"]) - int(plan["source_forced"]),
        "proof": proof,
    })

by_codegen = {}
for row in codegen:
    by_codegen.setdefault(row["family"], {})[row["variant"]] = row
for family in plans:
    variants = by_codegen.get(family, {})
    if set(variants) != {"selected", "forced"}:
        raise SystemExit(f"{family}: incomplete generated-size/macro evidence")
    for variant, row in variants.items():
        if any(
            int(row[field]) <= 0
            for field in (
                "macro_instructions",
                "source_bytes",
                "benchmark_text_data_bytes",
                "benchmark_file_bytes",
            )
        ):
            raise SystemExit(
                f"{family}/{variant}: invalid codegen measurement; "
                "responsible term=generated_size"
            )

expected = (42, 15, 27, 336, 60)
actual = (len(plans), paired, sole, len(by_cell), held_out)
if actual != expected:
    raise SystemExit(
        "P12 matrix inventory mismatch: "
        f"families={actual[0]} measured={actual[1]} sole={actual[2]} "
        f"cells={actual[3]} held_out={actual[4]}; "
        f"expected={expected}; responsible term=inventory"
    )

if set(dispatches) != set(plans):
    raise SystemExit("P12 dispatch census does not cover every family")
crossovers = [row for row in census if row["classification"] == "generated-crossover"]
dominance = [row for row in census if row["classification"] != "generated-crossover"]
if len(crossovers) != 1 or crossovers[0]["family"] != "count-common-prefix":
    raise SystemExit(
        "P13 crossover census changed: expected only count-common-prefix, got "
        + ", ".join(row["family"] for row in crossovers)
    )
if len(dominance) != paired - 1:
    raise SystemExit(
        f"P13 dominance census has {len(dominance)} rows, expected {paired - 1}"
    )
with open(census_path, "w", newline="") as stream:
    fields = [
        "family",
        "kind",
        "selected",
        "forced",
        "classification",
        "decision",
        "thresholds",
        "density_probe",
        "selected_material_cells",
        "forced_material_cells",
        "dead_band_cells",
        "selected_instructions",
        "forced_instructions",
        "source_delta",
        "proof",
    ]
    writer = csv.DictWriter(stream, fieldnames=fields, delimiter="\t")
    writer.writeheader()
    writer.writerows(census)

print(
    f"P12 matrix: {len(plans)} families, {paired} measured pairs, "
    f"{sole} sole-eligible families, {len(by_cell)} cells, "
    f"{held_out} held-out pair cells; P13 census: {len(crossovers)} crossover, "
    f"{len(dominance)} dominance/equivalence proofs"
)
PY

rm -f "$dispatch"
echo "wrote $output, $plans, $codegen, $inventory and $census"
