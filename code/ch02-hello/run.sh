#!/bin/sh
# Everything that chapter 2 shows, saved in results/raw/. This belongs to
# the code of chapter 2: `git checkout ch02` first.
set -eu
cd "$(dirname "$0")/.."
results=../results/raw
cargo run --quiet -- check "$results" > "$results/ch02-check.txt"
ls -l disk/EFI/BOOT/BOOTX64.EFI | awk '{ print $5, "bytes" }' \
    > "$results/ch02-size.txt"
