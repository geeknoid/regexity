#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
source benches/gungraun_measure.sh

output="${1:-benches/count_family_attribution.tsv}"
stem="${output%.tsv}"
plans="${stem}.plans.tsv"
codegen="${stem}.codegen.tsv"
size_root="../../target/p13-dispatch-size"
binary="$(
    cargo build --release --bench count_family_attribution --message-format=json |
        python3 -c '
import json
import sys
for line in sys.stdin:
    message = json.loads(line)
    if message.get("target", {}).get("name") == "count_family_attribution" and message.get("executable"):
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

mkdir -p "$size_root/src"
cat >"$size_root/Cargo.toml" <<EOF
[package]
name = "p13-dispatch-size"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
regexity = { path = "$(pwd)" }
EOF

: >"$plans"
printf 'family\tvariant\tdecision\tmacro_instructions\tsource_bytes\tbinary_text_data_bytes\tbinary_file_bytes\temitted_functions\tgenerated_units\tdescriptor_bytes\tdispatch_functions\tdispatch_units\tdispatch_descriptors\tdispatch_source\tdispatch_binary\tdispatch_macro\tbranch_cost\tpredicted_savings\tamortization_calls\n' >"$codegen"
printf 'partition\tfamily\tlength\tdensity\tvariant\tinstructions\n' >"$output"
empty_codegen="$(gungraun_instructions "$binary" --codegen-empty)"
mapfile -t families < <("$binary" --families)
for family in "${families[@]}"; do
    {
        echo "# $family"
        "$binary" --plans "$family"
    } >>"$plans"
    selected_plan="$("$binary" --plans "$family" | awk -F '\t' '$1 == "selected" { print }')"
    decision="$(printf '%s\n' "$selected_plan" | cut -f22)"
    mapfile -t thresholds < <("$binary" --thresholds "$family")
    if [[ "${#thresholds[@]}" -ge 1 ]]; then
        low="${thresholds[0]}"
        high="${thresholds[${#thresholds[@]}-1]}"
    else
        low="$(printf '%s\n' "$selected_plan" | cut -f30)"
        high="$(printf '%s\n' "$selected_plan" | cut -f31)"
    fi
    if [[ "$low" -lt 0 || "$high" -le "$low" ]]; then
        echo "$family did not derive a crossover" >&2
        exit 1
    fi
    low_probe="$low"
    if [[ "$low_probe" -lt 1 ]]; then
        low_probe=1
    fi
    mapfile -t points < <(
        printf '%s\n' \
            "$((low_probe / 2 > 0 ? low_probe / 2 : 1))" \
            "$((low_probe > 1 ? low_probe - 1 : 1))" \
            "$low_probe" "$((low_probe + 1))" \
            "$((low + (high - low) / 2))" \
            "$((high - 1))" "$high" "$((high + 1))" "$((high * 2))" |
            sort -nu
    )
    for length in "${points[@]}"; do
        case "$length" in
            "$((low_probe / 2 > 0 ? low_probe / 2 : 1))"|"$low_probe"|"$high"|"$((high * 2))") partition=calibration ;;
            *) partition=held-out ;;
        esac
        for density in sparse dense; do
            for variant in selected fixed-4096 common-prefix literal-set; do
                base="$(gungraun_instructions "$binary" "$family" "$length" "$density" "$variant" --empty)"
                total="$(gungraun_instructions "$binary" "$family" "$length" "$density" "$variant")"
                printf '%s\t%s\t%s\t%s\t%s\t%s\n' \
                    "$partition" "$family" "$length" "$density" "$variant" \
                    "$((total - base))" >>"$output"
            done
        done
    done

    fixture="$("$binary" --fixture "$family")"
    pattern="${fixture%%$'\t'*}"
    sample="${fixture#*$'\t'}"
    for variant in selected common-prefix literal-set; do
        codegen_total="$(gungraun_instructions "$binary" --codegen "$family" "$variant")"
        macro_instructions="$((codegen_total - empty_codegen))"
        plan_row="$("$binary" --plans "$family" | awk -F '\t' -v variant="$variant" '$1 == variant { print }')"
        source_bytes="$(printf '%s\n' "$plan_row" | cut -f18)"
        emitted_functions="$(printf '%s\n' "$plan_row" | cut -f19)"
        generated_units="$(printf '%s\n' "$plan_row" | cut -f20)"
        descriptor_bytes="$(printf '%s\n' "$plan_row" | cut -f21)"
        dispatch_functions="$(printf '%s\n' "$plan_row" | cut -f23)"
        dispatch_units="$(printf '%s\n' "$plan_row" | cut -f24)"
        dispatch_descriptors="$(printf '%s\n' "$plan_row" | cut -f25)"
        dispatch_source="$(printf '%s\n' "$plan_row" | cut -f26)"
        dispatch_binary="$(printf '%s\n' "$plan_row" | cut -f27)"
        dispatch_macro="$(printf '%s\n' "$plan_row" | cut -f28)"
        branch_cost="$(printf '%s\n' "$plan_row" | cut -f29)"
        predicted_savings="$(printf '%s\n' "$plan_row" | cut -f32)"
        amortization_calls="$(printf '%s\n' "$plan_row" | cut -f33)"
        force=""
        case "$variant" in
            common-prefix) force=", force_backend = CountCommonPrefixClassSuffix" ;;
            literal-set) force=", force_backend = CountLiteralSet" ;;
        esac
        python3 - "$size_root/src/main.rs" "$pattern" "$sample" "$force" <<'PY'
import pathlib
import sys

path, pattern, sample, force = sys.argv[1:]
pathlib.Path(path).write_text(
    "use regexity::{Regex, regex};\n"
    f"regex!(Matcher, r#\"{pattern}\"#{force});\n"
    "fn main() {\n"
    f"    println!(\"{{}}\", Matcher.count(std::hint::black_box(r#\"{sample}\"#)));\n"
    "}\n"
)
PY
        cargo build --quiet --release --manifest-path "$size_root/Cargo.toml"
        size_line="$(size "$size_root/target/release/p13-dispatch-size" | tail -1)"
        text_bytes="$(printf '%s\n' "$size_line" | awk '{print $1 + $2}')"
        file_bytes="$(stat -c '%s' "$size_root/target/release/p13-dispatch-size")"
        printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' \
            "$family" "$variant" "$decision" "$macro_instructions" "$source_bytes" \
            "$text_bytes" "$file_bytes" "$emitted_functions" "$generated_units" \
            "$descriptor_bytes" "$dispatch_functions" "$dispatch_units" \
            "$dispatch_descriptors" "$dispatch_source" "$dispatch_binary" \
            "$dispatch_macro" "$branch_cost" "$predicted_savings" \
            "$amortization_calls" >>"$codegen"
    done
done

python3 - "$output" "$plans" "$codegen" <<'PY'
import csv
import sys

rows = list(csv.DictReader(open(sys.argv[1]), delimiter="\t"))
plan_rows = {}
family = None
header = None
for line in open(sys.argv[2]):
    line = line.rstrip("\n")
    if line.startswith("# "):
        family = line[2:]
        header = None
        continue
    fields = line.split("\t")
    if fields[0] == "variant":
        header = fields
        continue
    if family and header and len(fields) == len(header):
        plan_rows[(family, fields[0])] = dict(zip(header, fields))

def scaled(length, rate, scale):
    scale = max(1, int(scale))
    return (length * int(rate) + scale - 1) // scale

def predicted(row, length, density):
    candidates = row[
        "adversarial_candidates" if density == "dense" else "expected_candidates"
    ]
    matches = row[
        "adversarial_matches" if density == "dense" else "expected_matches"
    ]
    if density == "sparse":
        candidates = matches = 0
    total = (
        length * int(row["expected_per_byte"])
        + int(row["comparison_bias"])
        + scaled(length, row["scan"], row["density_scale"])
        + scaled(length, row["operation_work"], row["density_scale"])
        + int(row["setup"])
    )
    total += scaled(length, candidates, row["density_scale"]) * (
        int(row["verify"]) + int(row["width"]) + int(row["restart_work"])
    )
    total += scaled(length, matches, row["density_scale"]) * (
        int(row["publish"]) + int(row["capture_publication"])
    )
    return max(
        1,
        total
        - int(row["early_termination_credit"])
        - int(row["limit_credit"]),
    )

by_regime = {}
partitions = {}
for row in rows:
    key = (row["family"], int(row["length"]), row["density"])
    by_regime.setdefault(key, {})[row["variant"]] = int(row["instructions"])
    partitions[key] = row["partition"]
for regime, counts in by_regime.items():
    family = regime[0]
    decision = next(
        row["decision"]
        for row in csv.DictReader(open(sys.argv[3]), delimiter="\t")
        if row["family"] == family and row["variant"] == "selected"
    )
    if decision != "Accepted":
        if counts["selected"] > counts["literal-set"] + 96:
            raise SystemExit(
                f"{regime}: rejected dispatch did not retain its best single plan"
            )
        continue
    best = min(counts["common-prefix"], counts["literal-set"])
    if counts["selected"] > best + 96:
        raise SystemExit(
            f"{regime}: selected={counts['selected']} exceeds measured best={best} + 96"
        )
held_out = {
    key: counts for key, counts in by_regime.items() if partitions[key] == "held-out"
}
if not held_out:
    raise SystemExit("count-family calibration has no held-out cases")
for regime, counts in held_out.items():
    family = regime[0]
    decision = next(
        row["decision"]
        for row in csv.DictReader(open(sys.argv[3]), delimiter="\t")
        if row["family"] == family and row["variant"] == "selected"
    )
    if decision != "Accepted":
        continue
    best = min(counts["common-prefix"], counts["literal-set"])
    if counts["selected"] > best + 96:
        raise SystemExit(
            f"held-out {regime}: selected={counts['selected']} "
            f"exceeds measured best={best} + 96"
        )
    common_predicted = predicted(plan_rows[(family, "common-prefix")], regime[1], regime[2])
    literal_predicted = predicted(plan_rows[(family, "literal-set")], regime[1], regime[2])
    predicted_ratio = common_predicted / literal_predicted
    measured_ratio = counts["common-prefix"] / max(1, counts["literal-set"])
    ratio_error = max(
        predicted_ratio / max(measured_ratio, 1e-9),
        measured_ratio / max(predicted_ratio, 1e-9),
    )
    # Tiny crossover cells sit inside the selector's instruction dead band;
    # permit the same order-of-magnitude error as the B8 aggregate fit while
    # still rejecting a family whose predicted ratio is qualitatively wrong.
    if ratio_error > 3.0:
        responsible = max(
            (
                "setup_cost",
                "scan_work",
                "candidate_density",
                "verifier_work",
                "match_publication_cost",
            ),
            key=lambda term: {
                "setup_cost": abs(
                    int(plan_rows[(family, "common-prefix")]["setup"])
                    - int(plan_rows[(family, "literal-set")]["setup"])
                ),
                "scan_work": abs(
                    int(plan_rows[(family, "common-prefix")]["scan"])
                    - int(plan_rows[(family, "literal-set")]["scan"])
                ),
                "candidate_density": abs(
                    int(plan_rows[(family, "common-prefix")]["expected_candidates"])
                    - int(plan_rows[(family, "literal-set")]["expected_candidates"])
                ),
                "verifier_work": abs(
                    int(plan_rows[(family, "common-prefix")]["verify"])
                    - int(plan_rows[(family, "literal-set")]["verify"])
                ),
                "match_publication_cost": abs(
                    int(plan_rows[(family, "common-prefix")]["publish"])
                    - int(plan_rows[(family, "literal-set")]["publish"])
                ),
            }[term],
        )
        raise SystemExit(
            f"held-out {regime}: predicted/measured forced-family cost ratio "
            f"error={ratio_error:.3f} exceeds 3.0; responsible term={responsible}"
        )
families = sorted({key[0] for key in by_regime})
for family in families:
    cells = [counts for key, counts in by_regime.items() if key[0] == family]
    decision = next(
        row["decision"]
        for row in csv.DictReader(open(sys.argv[3]), delimiter="\t")
        if row["family"] == family and row["variant"] == "selected"
    )
    if decision != "Accepted":
        continue
    selected_total = sum(counts["selected"] for counts in cells)
    common_total = sum(counts["common-prefix"] for counts in cells)
    literal_total = sum(counts["literal-set"] for counts in cells)
    best_single = min(common_total, literal_total)
    if selected_total * 100 >= best_single * 99:
        raise SystemExit(
            f"{family}: dispatch portfolio is not materially better: "
            f"selected={selected_total}, best-single={best_single}"
        )

codegen = list(csv.DictReader(open(sys.argv[3]), delimiter="\t"))
if len(codegen) != len(families) * 3:
    raise SystemExit("codegen calibration is incomplete")
for family in families:
    variants = {row["variant"]: row for row in codegen if row["family"] == family}
    selected = variants["selected"]
    singles = [variants["common-prefix"], variants["literal-set"]]
    if selected["decision"] == "Accepted":
        if int(selected["source_bytes"]) <= max(int(row["source_bytes"]) for row in singles):
            raise SystemExit(f"{family}: dispatch source did not retain both lowering arms")
        baseline = variants["literal-set"]
        if int(selected["dispatch_source"]) < int(selected["source_bytes"]) - int(baseline["source_bytes"]):
            raise SystemExit(f"{family}: source-size model undercharged dispatch")
        if int(selected["dispatch_binary"]) < int(selected["binary_text_data_bytes"]) - int(baseline["binary_text_data_bytes"]):
            raise SystemExit(f"{family}: binary-size model undercharged dispatch")
        if int(selected["dispatch_macro"]) < int(selected["macro_instructions"]) - int(baseline["macro_instructions"]):
            raise SystemExit(f"{family}: macro-instruction model undercharged dispatch")
        if (
            int(selected["predicted_savings"]) * int(selected["amortization_calls"])
            < int(selected["dispatch_macro"]) + int(selected["dispatch_binary"])
        ):
            raise SystemExit(f"{family}: accepted dispatch does not amortize")
    elif int(selected["source_bytes"]) != int(variants["literal-set"]["source_bytes"]):
        raise SystemExit(f"{family}: rejected dispatch retained generated source")
    elif (
        int(selected["predicted_savings"]) * int(selected["amortization_calls"])
        >= int(selected["dispatch_macro"]) + int(selected["dispatch_binary"])
    ):
        raise SystemExit(f"{family}: rejected dispatch would amortize")
    if int(selected["macro_instructions"]) <= 0:
        raise SystemExit(f"{family}: invalid macro instruction count")

plans = open(sys.argv[2]).read()
accepted = sum(row["variant"] == "selected" and row["decision"] == "Accepted" for row in codegen)
rejected = sum(
    row["variant"] == "selected" and row["decision"] != "Accepted" for row in codegen
)
if accepted < 3 or rejected < 1:
    raise SystemExit(
        f"expected at least three accepted and one rejected family, got {accepted}/{rejected}"
    )
PY
echo "wrote $output, $plans and $codegen"
