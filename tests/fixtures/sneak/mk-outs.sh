#!/usr/bin/env bash
# Generate expected outputs for sneak's tests by running the coreutils `ghead`
# against every file in inputs/. Outputs are written to expected/.
#
# Usage: ./mk-outs.sh   (can be run from any directory)

set -euo pipefail

# Run from the repo root so that file headers (==> path <==) match the paths
# the Rust tests pass to sneak.
cd "$(dirname "$0")/../../.."

IN="tests/fixtures/sneak/inputs"
OUT="tests/fixtures/sneak/expected"

mkdir -p "$OUT"
rm -f "$OUT"/*

# Flags accepted by sneak:
#   -c (bytes): Prints the first K bytes
#   -n (lines): Prints the first K lines
#   -q (quiet): Does not print file headers
#   -v (verbose): Prints file headers

# Not covered here (assert these in the Rust tests instead):
#   - cant-touch-this.txt: unreadable file -> error on stderr, non-zero exit
#   - invalid counts (-n abc, -n -1) -> error, non-zero exit

# Single files: default (10 lines), and -n / -c with interesting K values:
# 0, 1, 2, 3 (= line count of three.txt), 100 (more than any file).
# -c 1 on one.txt splits a multibyte character; -c 12 on three.txt splits \r\n.
for file in "$IN"/*.txt; do
    base=$(basename "$file" .txt)
    [ "$base" = "cant-touch-this" ] && continue
    ghead "$file" > "$OUT/$base.txt.out"
    for k in 0 1 2 3 100; do
        ghead -n "$k" "$file" > "$OUT/$base.txt.n$k.out"
    done
    for k in 0 1 12 100; do
        ghead -c "$k" "$file" > "$OUT/$base.txt.c$k.out"
    done
done

# Only one test needed to see -c vs -n: the last one wins
ghead -c 5 -n 2 "$IN/twelve.txt" > "$OUT/twelve.txt.c5n2.out"
ghead -n 2 -c 5 "$IN/twelve.txt" > "$OUT/twelve.txt.n2c5.out"

# Only one test needed to see -q vs -v: -v forces a header on a single file
ghead -v "$IN/two.txt" > "$OUT/two.txt.v.out"
ghead -q "$IN/two.txt" > "$OUT/two.txt.q.out"

# Multiple files at once: headers between files by default
ALL=("$IN/empty.txt" "$IN/one.txt" "$IN/three.txt" "$IN/no-newline.txt" "$IN/twelve.txt")
ghead        "${ALL[@]}" > "$OUT/all.out"
ghead -n 1   "${ALL[@]}" > "$OUT/all.n1.out"
ghead -c 12  "${ALL[@]}" > "$OUT/all.c12.out"

# Only one test needed to see -c vs -n
ghead -c 5 -n 1 "${ALL[@]}" > "$OUT/all.c5n1.out"

# Only one test needed to see -q vs -v (and that the last one wins)
ghead -q    -n 2 "${ALL[@]}" > "$OUT/all.q.out"
ghead -v    -n 2 "${ALL[@]}" > "$OUT/all.v.out"
ghead -q -v -n 2 "${ALL[@]}" > "$OUT/all.qv.out"
ghead -v -q -n 2 "${ALL[@]}" > "$OUT/all.vq.out"

# Reading from stdin (with -v the header is "==> 'standard input' <==")
ghead      < "$IN/twelve.txt" > "$OUT/twelve.txt.stdin.out"
ghead -n 2 < "$IN/twelve.txt" > "$OUT/twelve.txt.n2.stdin.out"
ghead -c 5 < "$IN/twelve.txt" > "$OUT/twelve.txt.c5.stdin.out"
ghead -v   < "$IN/twelve.txt" > "$OUT/twelve.txt.v.stdin.out"

echo "Wrote $(ls "$OUT" | wc -l | tr -d ' ') files to $OUT"
