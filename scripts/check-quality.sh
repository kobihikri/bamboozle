#!/bin/sh
# Holds the code to the quality limits, at every build.
#
# Two parts. The first needs nothing but a shell and runs everywhere: no
# Rust file is longer than the limit. The second runs wherever the harness
# is installed: every measured limit (function length, parameters, branches,
# bare numbers, repeated strings, one type a file) must show no finding
# beyond the recorded floor, .claude/quality-baseline.json. The floor lists
# what predates this check and may only shrink.
#
#   sh scripts/check-quality.sh    fails on a file too long or a new finding
set -eu

cd "$(dirname "$0")/.."
longest=200

long=$(git ls-files 'crates/*.rs' | while read -r file; do
    lines=$(awk 'END { print NR }' "$file")
    if [ "$lines" -gt "$longest" ]; then
        echo "$file has $lines lines, over the limit of $longest"
    fi
done)
if [ -n "$long" ]; then
    echo "check-quality: a file is too long:"
    echo "$long"
    exit 1
fi

if ! command -v karma >/dev/null 2>&1; then
    echo "check-quality: green for file length; the harness is not installed here, so the measured limits were not run"
    exit 0
fi

answer=$(karma invoke quality.check --json)
case "$answer" in
*'"newBlocking":0'*)
    echo "check-quality: green, no finding beyond the recorded floor"
    ;;
*)
    echo "check-quality: a quality limit is broken by something new; run: karma invoke quality.check --json"
    echo "${answer##*\"aboveFloor\"}"
    exit 1
    ;;
esac
