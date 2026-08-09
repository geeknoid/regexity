#!/usr/bin/env bash

gungraun_instructions() {
    local executable="$1"
    shift
    local arguments=""
    local argument
    for argument in "$@"; do
        if [[ -n "$arguments" ]]; then
            arguments+=$'\n'
        fi
        arguments+="$argument"
    done

    local output
    if [[ -n "${GUNGRAUN_COMMAND_HARNESS:-}" ]]; then
        output="$(
            REGEXITY_GUNGRAUN_COMMAND="$executable" \
            REGEXITY_GUNGRAUN_ARGUMENTS="$arguments" \
                "$GUNGRAUN_COMMAND_HARNESS" 2>&1
        )"
    else
        output="$(
            REGEXITY_GUNGRAUN_COMMAND="$executable" \
            REGEXITY_GUNGRAUN_ARGUMENTS="$arguments" \
            CARGO_TERM_COLOR=never \
                cargo bench --quiet --bench command_gungraun 2>&1
        )"
    fi
    local instructions
    instructions="$(
        awk '
            $1 == "Instructions:" {
                split($2, values, "|")
                gsub(",", "", values[1])
                print values[1]
                exit
            }
        ' <<<"$output"
    )"
    if [[ ! "$instructions" =~ ^[0-9]+$ ]]; then
        printf '%s\n' "$output" >&2
        echo "could not extract Gungraun instruction count" >&2
        return 1
    fi
    printf '%s\n' "$instructions"
}
