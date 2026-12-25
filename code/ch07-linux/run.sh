#!/bin/sh
# Everything that chapter 7 shows, saved in results/raw/. This belongs to
# the code of chapter 7: `git checkout ch07` first. The first run fetches
# Linux; later runs need no network.
set -eu
cd "$(dirname "$0")/.."
results=../results/raw
cargo run --quiet -- get-linux > /dev/null
cargo run --quiet -- get-linux > "$results/ch07-get-linux.txt"
cargo run --quiet -- check "$results" > "$results/ch07-check.txt"
cp disk/flint.txt "$results/ch07-flint.txt"
