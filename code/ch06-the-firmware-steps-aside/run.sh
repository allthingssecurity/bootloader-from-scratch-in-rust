#!/bin/sh
# Everything that chapter 6 shows, saved in results/raw/. This belongs to
# the code of chapter 6: `git checkout ch06` first.
set -eu
cd "$(dirname "$0")/.."
results=../results/raw
cargo run --quiet -- check "$results" > "$results/ch06-check.txt"
