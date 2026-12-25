#!/bin/sh
# Everything that chapter 8 shows, saved in results/raw/. This belongs to
# the code of chapter 8: `git checkout ch08` first. It makes the folders
# keys and signed if they are not there, and signs again.
set -eu
cd "$(dirname "$0")/.."
results=../results/raw
cargo run --quiet -- get-linux > /dev/null
cargo run --quiet -- check "$results" > "$results/ch08-check.txt"
cargo run --quiet -- sign > /dev/null
cargo run --quiet -- sign > "$results/ch08-sign.txt"
cp signed/flint.txt "$results/ch08-flint.txt"
# One letter more or less, and the fingerprint is a completely different one.
for text in "Good morning, Martha" "Good morning, Marthe"; do
    printf '%s\n' "$text"
    printf '%s' "$text" | openssl dgst -sha256 | sed 's/.*= /  /'
done > "$results/ch08-fingerprints.txt"
{
    echo '$ cargo run -q -- spoil system-1/initrd'
    cargo run --quiet -- spoil system-1/initrd
} > "$results/ch08-spoil.txt"
cargo run --quiet -- spoil system-1/initrd > /dev/null
ls -l signed/system-1/vmlinuz disk/system-1/vmlinuz \
    signed/EFI/BOOT/BOOTX64.EFI disk/EFI/BOOT/BOOTX64.EFI |
    awk '{ print $5, $9 }' > "$results/ch08-sizes.txt"
