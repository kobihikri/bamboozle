#!/bin/sh
# Holds a research record of a numbered source to having been read whole.
#   check-research.sh <slug>
# The record is the one docs/research/index.jsonl lists under that slug. It
# passes when it names a source address, states how many numbered sections
# the source has ("Sections in the source: N"), carries one "### k. heading"
# with text under it for every k from 1 to N and no other, says of nothing
# that it was not read, closes on a "## Conclusion" with text under it, and
# is pointed at from docs/design/research.md.
set -eu
cd "$(dirname "$0")/.."

INDEX=docs/research/index.jsonl
DESIGN=docs/design/research.md
slug="${1:?check-research: name the record, as in: check-research.sh esun-terms}"

fail() {
  echo "check-research: $slug: $*"
  exit 1
}

row="$(awk -v want="\"slug\":\"$slug\"" 'index($0, want)' "$INDEX")"
[ -n "$row" ] || fail "$INDEX lists no such record"
record="$(printf '%s\n' "$row" | awk '{ sub(/^.*"path":"/, ""); sub(/".*$/, ""); print; exit }')"
[ -f "$record" ] || fail "its record $record is not there"

awk '/"url": *"https:\/\//' "$record" | awk 'END { exit NR == 0 }' ||
  fail "$record names no source address"

stated="$(awk '/^Sections in the source: [0-9]+$/ { print $NF; exit }' "$record")"
[ -n "$stated" ] || fail "$record does not state \"Sections in the source: N\""

awk -v stated="$stated" '
  function close_section() {
    if (open && !body) { printf "section %d has no text under it\n", open; bad = 1 }
  }
  /^### [0-9]+\. / {
    close_section()
    number = $2; sub(/\.$/, "", number); number += 0
    if (number != last + 1) { printf "section %d follows section %d\n", number, last; bad = 1 }
    last = number; open = number; body = 0
    next
  }
  /^## / { close_section(); open = 0; next }
  open && NF { body = 1 }
  END {
    close_section()
    if (last != stated) { printf "%d of %d sections are recorded\n", last, stated; bad = 1 }
    exit bad
  }
' "$record" || fail "$record does not cover every section"

unread="$(awk 'tolower($0) ~ /not read|unread/ { print FILENAME ":" NR; exit }' "$record")"
[ -z "$unread" ] || fail "$unread says something was not read"

awk '
  /^## Conclusion$/ { inside = 1; next }
  /^## / { inside = 0 }
  inside && NF { found = 1 }
  END { exit !found }
' "$record" || fail "$record has no conclusion"

awk -v want="$record" 'index($0, want) { found = 1 } END { exit !found }' "$DESIGN" ||
  fail "$DESIGN does not point at $record"

echo "check-research: $slug: every one of $stated sections is recorded, with a conclusion"
