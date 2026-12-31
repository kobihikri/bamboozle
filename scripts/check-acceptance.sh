#!/bin/sh
# Holds the evidence of the first run against a real Bambu Studio: the
# account in docs/acceptance/guided-screen.md and, beside it, the audit file
# that run left on the recorder machine. Fails while either is missing or the
# audit does not show one Polymaker and one eSUN filament written for real.
set -eu
cd "$(dirname "$0")/.."

account=docs/acceptance/guided-screen.md
audit=docs/acceptance/guided-screen.audit.jsonl
refuse() { echo "check-acceptance: $1"; exit 1; }

[ -f "$account" ] || refuse "no account at $account"
[ -f "$audit" ] || refuse "no audit file at $audit"
command -v jq > /dev/null || refuse "jq is needed to read the audit"

# Every line is one record.
lines="$(awk 'END { print NR }' "$audit")"
records="$(jq -c 'select(.sequence and .port and .operation and .outcome)' "$audit" | awk 'END { print NR }')"
[ "$lines" -gt 0 ] || refuse "the audit is empty"
[ "$lines" -eq "$records" ] || refuse "$lines lines but $records records in the audit"

# Each vendor's files came from the vendor, and one filament of each was
# created in Studio's folder by a call that answered.
for vendor in Polymaker eSUN; do
  made="$(jq -r --arg vendor "$vendor" \
    'select(.outcome == "answered" and (.created | contains($vendor + " "))) | .created' "$audit")"
  [ -n "$made" ] || refuse "no $vendor filament was created in the audit"
done
jq -r '.source' "$audit" | awk '/presets\.polymaker\.com/ { found = 1 } END { exit !found }' \
  || refuse "the audit names no fetch from presets.polymaker.com"

# Nothing failed, and nothing personal: the only home is the recorder's.
failed="$(jq -r 'select(.outcome != "answered") | .sequence' "$audit")"
[ -z "$failed" ] || refuse "records that did not answer: $failed"
strangers="$(awk '/\/Users\/|\/home\// && !/\/home\/demo\//' "$audit")"
[ -z "$strangers" ] || refuse "the audit names a home that is not the recorder's"

# The account says what ran and what Studio then showed.
for said in "Bambu Studio 0" "commit " "guided-screen.audit.jsonl" "Studio shows"; do
  awk -v said="$said" 'index($0, said) { found = 1 } END { exit !found }' "$account" \
    || refuse "the account does not say: $said"
done
echo "check-acceptance: green, $records records"
