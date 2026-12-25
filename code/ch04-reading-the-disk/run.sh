#!/bin/sh
# Everything that chapter 4 shows, saved in results/raw/. This belongs to
# the code of chapter 4: `git checkout ch04` first.
set -eu
cd "$(dirname "$0")/.."
results=../results/raw
cargo run --quiet -- check "$results" > "$results/ch04-check.txt"
cp disk/flint.txt "$results/ch04-flint.txt"
