#!/bin/sh
# Everything that chapter 9 shows, saved in results/raw/. This belongs to
# the code of chapter 9: `git checkout ch09` first. It signs again and puts
# system 2 on the signed disk. It takes a little over a minute.
set -eu
cd "$(dirname "$0")/.."
results=../results/raw
cargo run --quiet -- get-linux > /dev/null
cargo run --quiet -- check "$results" > "$results/ch09-check.txt"
cp disk/flint.txt "$results/ch09-flint-before.txt"
cargo run --quiet -- sign > /dev/null
cargo run --quiet -- update > "$results/ch09-update.txt"
cp signed/flint.txt "$results/ch09-flint-after.txt"
cat notebook.txt > "$results/ch09-note-empty.txt"
# A second update has to wait until the first has shown that it works.
cargo run --quiet -- update > "$results/ch09-too-early.txt" 2>&1 || true
ls signed > "$results/ch09-folders.txt"
