#!/usr/bin/env bash
# Generate expected outputs for tldr's tests by running the coreutils `gwc`
# against every file in inputs/. Outputs are written to expected/.
#
# Usage: ./mk-outs.sh   (can be run from any directory)

set -euo pipefail

# Run from the repo root so that the filenames wc prints match the paths
# the Rust tests pass to tldr.
cd "$(dirname "$0")/../../.."

IN="tests/fixtures/tldr/inputs"
OUT="tests/fixtures/tldr/expected"

mkdir -p "$OUT"
rm -f "$OUT"/*

# Flags accepted by tldr:
#   -l (lines): Displays count for lines
#   -w (words): Displays count for words
#   -c (bytes): Displays count for bytes
#   -m (characters): Displays count for characters
# Following the GNU version, no flags are mutually exclusive, and output
# columns are always in the order lines, words, chars, bytes.

# Inputs:
#   atlamal.txt: multibyte UTF-8, so -m and -c differ
#   empty.txt:   all counts are zero
#   fox.txt:     no trailing newline (0 lines), tabs and runs of spaces

# Not covered here (assert these in the Rust tests instead):
#   - missing file -> error on stderr, non-zero exit, other files still counted

# Single files: every flag combination. The no-flag case behaves like -lwc.
COMBOS=(l w c m lw lc lm wc wm cm lwc lwm lcm wcm lwcm)
for file in "$IN"/*.txt; do
    base=$(basename "$file" .txt)
    gwc "$file" > "$OUT/$base.txt.out"
    for flags in "${COMBOS[@]}"; do
        gwc "-$flags" "$file" > "$OUT/$base.txt.$flags.out"
    done
done

# Only one test needed to see that flag order doesn't change column order
gwc -cl  "$IN/atlamal.txt" > "$OUT/atlamal.txt.cl.out"
gwc -m -l "$IN/atlamal.txt" > "$OUT/atlamal.txt.m_l.out"

# Only one test needed to see that repeated flags are harmless
gwc -ll "$IN/fox.txt" > "$OUT/fox.txt.ll.out"

# Multiple files at once: adds a "total" line and shared column widths
ALL=("$IN/atlamal.txt" "$IN/empty.txt" "$IN/fox.txt")
gwc        "${ALL[@]}" > "$OUT/all.out"
gwc -l     "${ALL[@]}" > "$OUT/all.l.out"
gwc -wm    "${ALL[@]}" > "$OUT/all.wm.out"
gwc -lwcm  "${ALL[@]}" > "$OUT/all.lwcm.out"

# Reading from stdin (no filename column). Piped, not redirected, to match
# the Rust tests' write_stdin: with a pipe wc can't stat a size, so GNU pads
# every column to width 7.
cat "$IN/atlamal.txt" | gwc    > "$OUT/atlamal.txt.stdin.out"
cat "$IN/atlamal.txt" | gwc -m > "$OUT/atlamal.txt.m.stdin.out"
cat "$IN/fox.txt"     | gwc -l > "$OUT/fox.txt.l.stdin.out"

echo "Wrote $(ls "$OUT" | wc -l | tr -d ' ') files to $OUT"
