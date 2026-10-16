#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
tools="$root/target/tools"
mkdir -p "$tools"
cd "$tools"

curl -fL --retry 2 \
    https://sourceware.org/pub/valgrind/valgrind-3.26.0.tar.bz2 \
    -o valgrind-3.26.0.tar.bz2
printf '%s  %s\n' \
    8d54c717029106f1644aadaf802ab9692e53d93dd015cbd19e74190eba616bd7 \
    valgrind-3.26.0.tar.bz2 | sha256sum -c -
tar -xjf valgrind-3.26.0.tar.bz2
cd valgrind-3.26.0
./configure --prefix="$tools/installed"
make -j2
make install

cd "$root"
RUSTC_WRAPPER= CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR="$tools/runner-build" \
    cargo install gungraun-runner --version 0.19.4 --locked \
    --root "$tools/installed"
"$tools/installed/bin/valgrind" --version
"$tools/installed/bin/gungraun-runner" --version
printf 'PATH=%s/installed/bin:$PATH\n' "$tools"
