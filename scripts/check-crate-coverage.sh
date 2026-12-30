#!/bin/sh
# Holds the named crates to every line of their production code being run by
# their own tests. It is the phase-close form of check-coverage.sh: one phase's
# crates, measured alone, with nothing left out.
#   check-crate-coverage.sh <crate>[,<crate>]
set -eu
cd "$(dirname "$0")/.."

[ "$#" -eq 1 ] || { echo "check-crate-coverage: name the crates, comma separated"; exit 2; }
crates="$(echo "$1" | tr ',' ' ')"

table=target/crate-coverage.txt
mkdir -p target
packages=''
for crate in $crates; do
  [ -d "crates/$crate/src" ] || { echo "check-crate-coverage: no crate $crate"; exit 2; }
  packages="$packages -p $crate"
done
# shellcheck disable=SC2086
cargo llvm-cov $packages --summary-only --show-missing-lines > "$table" 2> target/crate-coverage.log || {
  echo "check-crate-coverage: the tests did not pass under measurement, see target/crate-coverage.log"
  exit 1
}

missed=0
for crate in $crates; do
  rows="$(awk -v part="$crate/src/" 'index($1, part) && $9 ~ /^[0-9]+$/ { print $1, $8, $9 }' "$table")"
  [ -n "$rows" ] || { echo "check-crate-coverage: no file of $crate was measured"; exit 1; }
  echo "$rows" | awk '$3 > 0 { print "  " $3 " of " $2 " lines missed in " $1 }'
  count="$(echo "$rows" | awk '{ sum += $3 } END { print sum + 0 }')"
  echo "check-crate-coverage: $crate has $count line(s) no test runs"
  # The line numbers, so the missing contract clause can be found from here.
  awk -v part="/$crate/src/" 'index($1, part) && $1 ~ /:$/ { print "  lines " $0 }' "$table"
  missed=$((missed + count))
done

[ "$missed" -eq 0 ] || exit 1
echo "check-crate-coverage: green, every line of $1 is run by a test"
