#!/bin/sh
# Measures how much of the production code the tests run, as lines.
#   check-coverage.sh                    fails unless every line is run
#   check-coverage.sh --report           prints the figure and never fails on it
#   check-coverage.sh --report --missed N  prints it and fails past N missed lines
# The files left out are the few that enter a real terminal or process and so
# cannot run under a test; the list is here, and widening it is a weakening.
set -eu
cd "$(dirname "$0")/.."

EXCLUDED='bamboozle-studio/src/system_tool.rs'
allowed=0
report=0
while [ "$#" -gt 0 ]; do
  case "$1" in
    --report) report=1; allowed=-1 ;;
    --missed) shift; allowed="$1" ;;
    *) echo "check-coverage: unknown argument $1"; exit 2 ;;
  esac
  shift
done

table=target/coverage.txt
log=target/coverage.log
# A run that fails says why: what the tests and the build said is shown.
refuse() { cat "$table" "$log" >&2; echo "check-coverage: the measured run failed" >&2; exit 1; }
mkdir -p target
if [ -n "$EXCLUDED" ]; then
  cargo llvm-cov --workspace --summary-only --ignore-filename-regex "$EXCLUDED" > "$table" 2> "$log" || refuse
else
  cargo llvm-cov --workspace --summary-only > "$table" 2> "$log" || refuse
fi

total="$(awk '$1 == "TOTAL" { print $8, $9, $10 }' "$table")"
[ -n "$total" ] || { echo "check-coverage: no total in $table"; exit 1; }
set -- $total
echo "check-coverage: $3 of lines run by tests, $2 of $1 missed"
echo "check-coverage: left out: ${EXCLUDED:-nothing}"
[ "$report" -eq 1 ] && awk '$1 != "TOTAL" && $9 ~ /^[0-9]+$/ && $9 > 0 { print "  " $9 " missed in " $1 }' "$table"

[ "$allowed" -lt 0 ] && exit 0
[ "$2" -le "$allowed" ] && exit 0
echo "check-coverage: $2 missed lines, $allowed allowed"
cargo llvm-cov report --show-missing-lines --ignore-filename-regex "$EXCLUDED" 2>&1 | awk '/^Uncovered Lines/ { on = 1 } on'
exit 1
