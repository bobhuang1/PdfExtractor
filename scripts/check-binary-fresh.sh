#!/usr/bin/env bash
# Refuse a reading taken from a binary older than the sources.
#
# An older `target/release` has given three wrong readings (C284: 6 vs 7;
# C294: 0 vs 4; C295: the despeckle default). This check compares the
# binary's timestamp with the newest source file and exits 1 when the binary
# is older, so a stale build cannot pass for the tree's answer.
#
# Usage: scripts/check-binary-fresh.sh [binary]
set -u

binary="${1:-target/release/pdfextractor-cli}"

if [ ! -x "$binary" ]; then
    echo "no binary at $binary: build it with cargo build --release -p pdfextractor-cli" >&2
    exit 1
fi

newest=$(find crates Cargo.toml Cargo.lock \
    \( -name '*.rs' -o -name 'Cargo.toml' -o -name 'Cargo.lock' \) \
    -newer "$binary" -print -quit 2>/dev/null)

if [ -n "$newest" ]; then
    echo "stale binary: $binary is older than $newest" >&2
    echo "run: cargo build --release -p pdfextractor-cli" >&2
    exit 1
fi

echo "$binary is newer than every source file"
