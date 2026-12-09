#!/usr/bin/env bash
# Generate expected outputs for yap's tests by running the system `cat`
# against every file in inputs/. Outputs are written to expected/.
#
# Usage: ./mk-outs.sh   (can be run from any directory)

set -euo pipefail

cd "$(dirname "$0")"

INPUTS="inputs"
OUT="expected"

mkdir -p "$OUT"
rm -f "$OUT"/*

# Single files, with each flag combination
for file in "$INPUTS"/*.txt; do
    base=$(basename "$file" .txt)
    cat      "$file" > "$OUT/$base.txt.out"
    cat -n   "$file" > "$OUT/$base.txt.n.out"
    cat -b   "$file" > "$OUT/$base.txt.b.out"
    cat -n -b "$file" > "$OUT/$base.txt.nb.out"
done

# Multiple files at once.
# Numbering continues across files (GNU behaviour). BSD cat restarts per file,
# so concatenate first and number the combined stream.
ALL=("$INPUTS"/empty.txt "$INPUTS"/fox.txt "$INPUTS"/spiders.txt "$INPUTS"/the-bustle.txt)
cat    "${ALL[@]}" > "$OUT/all.out"
cat "${ALL[@]}" | cat -n > "$OUT/all.n.out"
cat "${ALL[@]}" | cat -b > "$OUT/all.b.out"

# Reading from stdin
cat    < "$INPUTS/the-bustle.txt" > "$OUT/the-bustle.txt.stdin.out"
cat -n < "$INPUTS/the-bustle.txt" > "$OUT/the-bustle.txt.n.stdin.out"
cat -b < "$INPUTS/the-bustle.txt" > "$OUT/the-bustle.txt.b.stdin.out"

echo "Wrote $(ls "$OUT" | wc -l | tr -d ' ') files to $(pwd)/$OUT"
