#!/bin/sh
# Holds a check only a person at the machine can make to the record of it:
# who saw what, where, and that what they saw is what was promised.
# usage: sh scripts/e2e/attested.sh <evidence name>
set -eu
evidence=docs/filament-import-path/evidence/$1.json
[ -f "$evidence" ] || { echo "attested: $evidence is missing"; exit 1; }
jq -e '(.attestedBy | length) > 0 and (.observed | length) > 0 and .holds == true' "$evidence" >/dev/null || { echo "attested: $evidence does not record who saw what, and that it holds"; exit 1; }
echo "attested: $1 holds, as recorded in $evidence"
