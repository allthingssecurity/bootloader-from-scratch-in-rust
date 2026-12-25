#!/bin/sh
# Everything that chapter 3 shows, saved in results/raw/. This belongs to
# the code of chapter 3: `git checkout ch03` first.
set -eu
cd "$(dirname "$0")/.."
results=../results/raw
cargo run --quiet -- check "$results" > "$results/ch03-check.txt"
