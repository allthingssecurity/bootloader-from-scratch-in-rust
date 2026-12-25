#!/bin/sh
# Format, lints and tests for the whole workspace.
#   sh tools/check-code.sh
# flint and spark run without an operating system, so clippy looks at them
# with the settings they are built with.
set -eu
cd "$(dirname "$0")/.."
cargo fmt --all --check
cargo clippy --quiet --package lab --all-targets -- -D warnings
cargo clippy --quiet --package flint --target x86_64-unknown-uefi \
    -- -D warnings
cargo clippy --quiet --package spark --target x86_64-unknown-none \
    -- -D warnings
cargo test --quiet --workspace
if awk 'length > 80 { print FILENAME ": " $0; bad = 1 } END { exit !bad }' \
    */src/*.rs
then echo "lines over 80 columns"; exit 1; fi
