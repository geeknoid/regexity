#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

gate=false
if [[ "${1:-}" == "--gate" ]]; then
    gate=true
    shift
fi
output="${1:-benches/batch_economics}"
mkdir -p "$output"

generator="$(
    cargo build --release --bench batch_economics --features codegen --message-format=json |
        python3 -c '
import json
import sys
for line in sys.stdin:
    message = json.loads(line)
    target = message.get("target", {})
    if target.get("name") == "batch_economics" and message.get("executable"):
        print(message["executable"])
'
)"
if [[ -z "$generator" ]]; then
    echo "batch_economics binary not found" >&2
    exit 1
fi

runtime_path="$(pwd)"
work="$output/work"
mkdir -p "$work/src"
printf '[package]\nname="regexity-batch-probe"\nversion="0.0.0"\nedition="2024"\n\
[workspace]\n[dependencies]\nregexity={path="%s",default-features=false}\n' \
    "$runtime_path" >"$work/Cargo.toml"

printf 'cohort\tsize\tmode\tanalysis_us\temitted_rust_bytes\temitted_functions\t\
generated_units\tdescriptor_bytes\tshared_artifacts\tshared_bytes\tclean_seconds\tclean_max_rss_kb\t\
text_bytes\trodata_bytes\tincremental_first_seconds\tincremental_last_seconds\n' \
    >"$output/build.tsv"
printf 'cohort\tsize\tmode\tmember\tanswer\tinstructions\n' >"$output/runtime.tsv"

printf 'fn main() {}\n' >"$work/src/main.rs"
cargo build --manifest-path "$work/Cargo.toml" --release --quiet

section_size() {
    local binary="$1"
    local section="$2"
    size -A "$binary" | awk -v wanted="$section" '$1 == wanted { total += $2 } END { print total + 0 }'
}

if $gate; then
    cohorts=(duplicates heterogeneous)
    sizes=(10)
else
    cohorts=(duplicates structural components heterogeneous)
    sizes=(1 2 5 10 25 100)
fi

for cohort in "${cohorts[@]}"; do
    for size in "${sizes[@]}"; do
        for mode in independent batch; do
            facts="$("$generator" --emit "$cohort" "$size" "$mode" none \
                "$work/src/main.rs" 2>&1 >/dev/null)"
            cargo clean --manifest-path "$work/Cargo.toml" \
                --package regexity-batch-probe --release --quiet
            /usr/bin/time -f '%e\t%M' -o "$work/time" \
                cargo build --manifest-path "$work/Cargo.toml" --release --quiet
            binary="$work/target/release/regexity-batch-probe"
            read -r clean_seconds clean_rss <"$work/time"
            text="$(section_size "$binary" .text)"
            rodata="$(section_size "$binary" .rodata)"

            "$generator" --emit "$cohort" "$size" "$mode" first \
                "$work/src/main.rs" >/dev/null 2>&1
            /usr/bin/time -f '%e' -o "$work/first" \
                cargo build --manifest-path "$work/Cargo.toml" --release --quiet
            "$generator" --emit "$cohort" "$size" "$mode" none \
                "$work/src/main.rs" >/dev/null 2>&1
            cargo build --manifest-path "$work/Cargo.toml" --release --quiet
            "$generator" --emit "$cohort" "$size" "$mode" last \
                "$work/src/main.rs" >/dev/null 2>&1
            /usr/bin/time -f '%e' -o "$work/last" \
                cargo build --manifest-path "$work/Cargo.toml" --release --quiet

            printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' \
                "$facts" "$clean_seconds" "$clean_rss" "$text" "$rodata" \
                "$(<"$work/first")" "$(<"$work/last")" >>"$output/build.tsv"

            "$generator" --emit "$cohort" "$size" "$mode" none \
                "$work/src/main.rs" >/dev/null 2>&1
            cargo build --manifest-path "$work/Cargo.toml" --release --quiet
        done
    done
done

native_output="$(realpath "$output")/native-runtime.json"
native_runner="$runtime_path/../../tools/batch-instructions/run.py"
if $gate; then
    python3 "$native_runner" --output "$native_output" --cohort duplicates --size 10
    python3 "$native_runner" --output "$native_output" --cohort heterogeneous --size 10
else
    python3 "$native_runner" --output "$native_output"
fi
python3 - "$native_output" "$output/runtime.tsv" <<'PY'
import csv
import json
import sys

with open(sys.argv[1], encoding="utf-8") as source:
    report = json.load(source)
with open(sys.argv[2], "w", newline="", encoding="utf-8") as target:
    writer = csv.writer(target, delimiter="\t")
    writer.writerow(("cohort", "size", "mode", "member", "answer", "instructions"))
    for cell in report["cells"].values():
        if cell["status"] != "measured" or cell["parity"] != "matched":
            raise SystemExit(f"native runtime measurement failed: {cell['key']}")
        writer.writerow((cell["cohort"], cell["size"], cell["mode"], cell["member"],
                         cell["answer"], cell["baseline_regexity_ir"]))
PY

if $gate; then
    python3 - "$output/build.tsv" "$output/runtime.tsv" <<'PY'
import csv
import sys

with open(sys.argv[1], newline="", encoding="utf-8") as source:
    builds = {
        (row["cohort"], row["mode"]): row
        for row in csv.DictReader(source, delimiter="\t")
    }
with open(sys.argv[2], newline="", encoding="utf-8") as source:
    rows = list(csv.DictReader(source, delimiter="\t"))
runtime = {
    (row["cohort"], row["mode"], row["member"]): int(row["instructions"])
    for row in rows
}
answers = {
    (row["cohort"], row["mode"], row["member"]): row["answer"]
    for row in rows
}

duplicate_independent = builds["duplicates", "independent"]
duplicate_batch = builds["duplicates", "batch"]
for metric in ("emitted_rust_bytes", "rodata_bytes"):
    independent = int(duplicate_independent[metric])
    batch = int(duplicate_batch[metric])
    if batch > independent * 0.8:
        raise SystemExit(
            f"duplicate batch {metric} did not fall by 20%: {independent} -> {batch}"
        )

heterogeneous_independent = builds["heterogeneous", "independent"]
heterogeneous_batch = builds["heterogeneous", "batch"]
if (
    float(heterogeneous_batch["clean_seconds"])
    > float(heterogeneous_independent["clean_seconds"]) * 1.05
):
    raise SystemExit("heterogeneous batch clean build regressed by more than 5%")

for cohort in ("duplicates", "heterogeneous"):
    for member in range(10):
        if answers[cohort, "independent", str(member)] != answers[
            cohort, "batch", str(member)
        ]:
            raise SystemExit(f"{cohort} member {member} answer differs in batch")
        independent = runtime[cohort, "independent", str(member)]
        batch = runtime[cohort, "batch", str(member)]
        limit = independent if cohort == "duplicates" else independent * 1.02
        if batch > limit:
            raise SystemExit(
                f"{cohort} member {member} runtime regressed: {independent} -> {batch}"
            )
PY
fi

echo "wrote $output/build.tsv and $output/runtime.tsv"
