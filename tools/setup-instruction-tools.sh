#!/bin/sh
# Install the exact instruction collectors without root or a package manager.
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
tools="$root/target/tools"
archive="$tools/valgrind-3.26.0.tar.bz2"
prefix="$tools/valgrind"
runner="$tools/gungraun"
jobs=${CARGO_BUILD_JOBS:-2}
case "$jobs" in
    ''|0|*[!0-9]*) echo "CARGO_BUILD_JOBS must be a positive integer" >&2; exit 1 ;;
esac
mkdir -p "$tools/tmp"
export TMPDIR="$tools/tmp"

if [ ! -f "$archive" ]; then
    curl --fail --location --max-time 120 \
        https://sourceware.org/pub/valgrind/valgrind-3.26.0.tar.bz2 \
        --output "$archive"
fi
printf '%s  %s\n' \
    8d54c717029106f1644aadaf802ab9692e53d93dd015cbd19e74190eba616bd7 \
    "$archive" | sha256sum --check --status

if [ ! -x "$prefix/bin/valgrind" ]; then
    tar -xjf "$archive" -C "$tools"
    (
        cd "$tools/valgrind-3.26.0"
        ./configure --prefix="$prefix" --enable-only64bit > "$tools/valgrind-configure.log" 2>&1
        make -j"$jobs" > "$tools/valgrind-build.log" 2>&1
        make install > "$tools/valgrind-install.log" 2>&1
    )
fi
[ "$("$prefix/bin/valgrind" --version)" = valgrind-3.26.0 ]

if [ ! -x "$runner/bin/gungraun-runner" ]; then
    RUSTC_WRAPPER= CARGO_TARGET_DIR="$tools/gungraun-build" \
        cargo install gungraun-runner --version 0.19.4 --locked --root "$runner" \
        > "$tools/gungraun-install.log" 2>&1
fi
[ "$("$runner/bin/gungraun-runner" --version)" = 'gungraun-runner 0.19.4' ]

printf 'export PATH="%s/bin:%s/bin:$PATH"\n' "$prefix" "$runner"
