#!/bin/sh
# Everything that chapter 5 shows, saved in results/raw/. This belongs to
# the code of chapter 5: `git checkout ch05` first.
set -eu
cd "$(dirname "$0")/.."
results=../results/raw
cargo run --quiet -- check "$results" > "$results/ch05-check.txt"
cp disk/flint.txt "$results/ch05-flint.txt"
