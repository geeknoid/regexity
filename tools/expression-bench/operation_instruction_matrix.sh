#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 3 ]]; then
    echo "usage: $0 OUTPUT.tsv PATTERN HAYSTACK_FILE" >&2
    exit 2
fi

output=$1
pattern=$2
haystack=$3
root=$(git rev-parse --show-toplevel)
manifest="$root/tools/expression-bench/Cargo.toml"
measure="$root/crates/regexity/benches/gungraun_measure.sh"
compile_report="${output%.tsv}.compile.ndjson"
metadata="${output%.tsv}.metadata.json"
source "$measure"

if [[ ! -f "$haystack" ]]; then
    echo "haystack file does not exist: $haystack" >&2
    exit 2
fi

binary=$(
    EXPRESSION_BENCH_AD_HOC_PATTERN="$pattern" \
        cargo build \
            --release \
            --manifest-path "$manifest" \
            --bin expression-runner \
            --message-format=json |
        python3 -c '
import json
import sys

executable = ""
for line in sys.stdin:
    record = json.loads(line)
    if (
        record.get("reason") == "compiler-artifact"
        and record.get("target", {}).get("name") == "expression-runner"
        and record.get("executable")
    ):
        executable = record["executable"]
print(executable)
'
)

if [[ -z "$binary" || ! -x "$binary" ]]; then
    echo "cargo did not produce an expression-runner executable" >&2
    exit 1
fi

"$binary" --compile-report >"$compile_report"
python3 - "$metadata" <<'PY'
import json
import platform
import subprocess
import sys

metadata = {
    "architecture": platform.machine(),
    "compiler": subprocess.run(
        ["rustc", "-vV"], check=True, capture_output=True, text=True
    ).stdout.strip(),
    "counter_backend": "Gungraun Callgrind Instructions",
}
with open(sys.argv[1], "w", encoding="utf-8") as output:
    json.dump(metadata, output, indent=2, sort_keys=True)
    output.write("\n")
PY
printf 'operation\tregexity_instructions\tregex_instructions\tdeficit\n' >"$output"

for operation in is-match find captures count; do
    regexity_answer=$(
        "$binary" --measure regexity --operation "$operation" --haystack-file "$haystack" --answer
    )
    regex_answer=$(
        "$binary" --measure regex --operation "$operation" --haystack-file "$haystack" --answer
    )
    if [[ "$regexity_answer" != "$regex_answer" ]]; then
        echo "$operation answer mismatch: regexity=$regexity_answer regex=$regex_answer" >&2
        exit 1
    fi

    regexity_total=$(
        gungraun_instructions "$binary" \
            --measure regexity --operation "$operation" --haystack-file "$haystack" --mode run
    )
    regexity_empty=$(
        gungraun_instructions "$binary" \
            --measure regexity --operation "$operation" --haystack-file "$haystack" --mode empty
    )
    regex_total=$(
        gungraun_instructions "$binary" \
            --measure regex --operation "$operation" --haystack-file "$haystack" --mode run
    )
    regex_empty=$(
        gungraun_instructions "$binary" \
            --measure regex --operation "$operation" --haystack-file "$haystack" --mode empty
    )
    regexity_net=$((regexity_total - regexity_empty))
    regex_net=$((regex_total - regex_empty))
    if ((regexity_net < 0 || regex_net < 0)); then
        echo "$operation produced a negative empty-subtracted instruction count" >&2
        exit 1
    fi
    printf '%s\t%d\t%d\t%d\n' \
        "$operation" "$regexity_net" "$regex_net" "$((regexity_net - regex_net))" \
        >>"$output"
done
