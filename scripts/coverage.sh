#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# Which lines and regions no test reaches, and it fails if there are any. Linux only. The words after it choose packages, as for cargo.
#
# A locked process cannot write its report when it ends. Its counters are therefore kept in
# a mapped file from the start (%c), which the lock leaves alone.
set -euo pipefail
cd "$(dirname "$0")/.."
tools=${LLVM_BIN:-$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin}
target=${CARGO_TARGET_DIR:-$PWD/target}/coverage
reports=$(mktemp -d)
trap 'rm -r "$reports"' EXIT
export CARGO_TARGET_DIR=$target LLVM_PROFILE_FILE="$reports/%p-%m%c.profraw"
export RUSTFLAGS="-Cinstrument-coverage -Cllvm-args=-runtime-counter-relocation"
cargo test --locked --lib --tests "$@" >"$reports/tests.log" 2>&1 || { cat "$reports/tests.log"; exit 1; }
programs=()
while read -r program; do programs+=(--object "$program"); done \
  < <(sed -n 's/^ *Running .*(\(.*\))$/\1/p' "$reports/tests.log")
"$tools/llvm-profdata" merge --sparse "$reports"/*.profraw -o "$reports/all.profdata"
common=("${programs[@]:1}" --instr-profile "$reports/all.profdata" --ignore-filename-regex '/tests/|/rustc[-/]|/\.cargo/')
"$tools/llvm-cov" report "${common[@]}"
# For packages that were chosen, such as look, the regions are only named.
"$tools/llvm-cov" export "${common[@]}" | python3 -I scripts/missed_regions.py || (($#))
"$tools/llvm-cov" show "${common[@]}" --show-line-counts-or-regions=false |
  awk '/^\/.*:$/ { file = $0 } /^ *[0-9]+\| *0\|/ { print file, $0; missed = 1 } END { exit missed }'
