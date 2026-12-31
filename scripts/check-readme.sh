#!/bin/sh
# The README tells each use case of the guided screen with a film of its own,
# and describes the command that is built here:
#   - each use case has its heading, and its film stands under that heading,
#     before the next one
#   - each film is a WebP animation within its budget, with a still poster
#   - each film's take is recorded: docs/demo/<film>.audit.jsonl is the audit
#     the filmed run wrote, and it did what the film claims
#   - every flag the command takes is told, and no flag or command it lacks
set -eu
cd "$(dirname "$0")/.."
README=README.md
BIGGEST=4194304
SMALLEST=50000

fail() { echo "check-readme: $1" >&2; exit 1; }

line() { grep -n -m 1 -F -- "$1" "$README" | cut -d: -f1; }

# told <heading> <film> <written: some|none>
told() {
  heading=$(line "$1")
  [ -n "$heading" ] || fail "no heading '$1'"
  film=$(line "assets/$2.webp")
  [ -n "$film" ] || fail "the film assets/$2.webp is not shown"
  next=$(awk -v from="$heading" 'NR > from && /^##/ { print NR; exit }' "$README")
  [ "$film" -gt "$heading" ] && [ "$film" -lt "${next:-999999}" ] ||
    fail "the film assets/$2.webp does not stand under '$1'"
  filmed "$2"
  recorded "$2" "$3"
}

filmed() {
  [ -f "assets/$1.webp" ] || fail "assets/$1.webp is missing"
  size=$(wc -c < "assets/$1.webp")
  [ "$size" -le "$BIGGEST" ] || fail "assets/$1.webp is $size bytes, over $BIGGEST"
  [ "$size" -ge "$SMALLEST" ] || fail "assets/$1.webp is $size bytes, too small for a film"
  LC_ALL=C grep -aq ANIM "assets/$1.webp" || fail "assets/$1.webp does not move"
  [ -f "assets/$1-poster.png" ] || fail "assets/$1-poster.png is missing"
}

recorded() {
  audit="docs/demo/$1.audit.jsonl"
  [ -f "$audit" ] || fail "$audit is missing: no record of the filmed run"
  ! grep -q '/Users/' "$audit" || fail "$audit names a person's folder"
  jq -e -s --arg wanted "$2" '
    [.[] | select(.operation == "apply")] as $applied
    | ($applied | length > 0)
      and all($applied[]; .outcome == "answered")
      and (all($applied[]; .strategy == "dry-run") == ($wanted == "none"))
  ' "$audit" > /dev/null || fail "$audit does not record what the film shows"
}

flags() {
  grep -oE -- '--[a-z][a-z-]+' "$1" | sort -u
}

told '#### Import from Polymaker' demo-filament-import some
told '#### Import from eSUN' demo-esun-import some
told '#### Bring a file you downloaded' demo-bring-a-file some
told '#### See what it would do' demo-dry-run none

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
cargo run -q -p bamboozle-cli -- --help > "$WORK/help"
flags "$WORK/help" > "$WORK/taken"
awk '/^## Flags/ { on = 1; next } /^## / { on = 0 } on' "$README" > "$WORK/section"
flags "$WORK/section" > "$WORK/told"
cmp -s "$WORK/taken" "$WORK/told" ||
  fail "the Flags section and the command disagree: $(comm -3 "$WORK/taken" "$WORK/told" | tr '\n\t' '  ')"
for gone in 'catalogue list' 'catalogue choose' 'bamboozle import' 'bamboozle verify' '--restart' '--synced'; do
  ! grep -qF -- "$gone" "$README" || fail "the README still tells of '$gone', which the command lacks"
done
echo "check-readme: green, 4 films under their use cases and every flag told"

# With --pages: the README tells the places a person goes through and no longer
# the questions they replaced, and every film was taken since they stand.
[ "${1:-}" = --pages ] || exit 0
PAGES_STAND=1798725000
for gone in "What shall we do today?" "Add filaments" "Remove filaments" "Use a file I downloaded"; do
  ! grep -qF -- "$gone" "$README" || fail "the README still tells of \"$gone\", which no page asks"
done
for place in Home Filaments Import Installed Printers History; do
  grep -qF -- "**$place**" "$README" || fail "the README does not name the place $place"
done
for film in demo-filament-import demo-esun-import demo-bring-a-file demo-dry-run; do
  jq -e -s --argjson since "$PAGES_STAND" "all(.[]; (.time | tonumber) > \$since)" "docs/demo/$film.audit.jsonl" > /dev/null ||
    fail "the film $film was taken before the pages stood"
done
echo "check-readme: green, the README and its films show the pages"
