#!/bin/sh
# Holds the contracts under docs/contracts/ to the tests and to the ledger.
# A clause reads "- **RUN-3** (step-id[, step-id]) text".
#   check-contracts.sh          every facade's contract is written, every clause id is
#                               unique, and every clause is cited by a test or still
#                               owed by a ledger step that is not done
#   check-contracts.sh --tests  also: every test file cites a clause, the build runs
#                               this very mode, and no export
#                               that predates the contracts is left
set -eu
cd "$(dirname "$0")/.."

mode="${1:-}"

# --legacy-free <crate>[,<crate>]: nothing of those crates is left on the lists
# of tests and exports that predate the contracts.
if [ "$mode" = "--legacy-free" ]; then
  left=0
  for crate in $(echo "${2:?name the crates}" | tr ',' ' '); do
    tests="$(grep -c "^crates/$crate/" docs/contracts/LEGACY-TESTS || :)" # wait-exempt: no-capability a count of zero is the green case
    exports="$(grep -c "^$crate legacy " docs/contracts/FACADES || :)" # wait-exempt: no-capability a count of zero is the green case
    [ "$tests" -eq 0 ] && [ "$exports" -eq 0 ] && continue
    echo "check-contracts: $crate still has $tests test file(s) and $exports export(s) that predate the contracts"
    left=1
  done
  [ "$left" -eq 0 ] && echo "check-contracts: nothing of ${2} predates the contracts"
  exit "$left"
fi
DIR=docs/contracts
OWED='command run studio-locator catalogue acquisition preset-writer recorder face screen clock-and-glyphs'
LEDGER="$(jq -r '.ledger.path' .claude/harness.json)"
failed=0
mkdir -p target
work="$(mktemp -d)" # two builds may run this at once
: > "$work/contract-failed.txt"

for name in $OWED; do
  [ -f "$DIR/$name.md" ] && continue
  echo "check-contracts: $DIR/$name.md is not written"
  failed=1
done

grep -hE '^- \*\*[A-Z]+-[0-9]+\*\* \(' "$DIR"/*.md > "$work/contract-clauses.txt" || : # wait-exempt: no-capability no clause at all is reported just below
[ -s "$work/contract-clauses.txt" ] || { echo "check-contracts: no clause is written"; exit 1; }

twice="$(sed -E 's/^- \*\*([A-Z]+-[0-9]+)\*\*.*/\1/' "$work/contract-clauses.txt" | sort | uniq -d)"
if [ -n "$twice" ]; then
  echo "check-contracts: clause ids written twice:"
  echo "$twice"
  failed=1
fi

jq -r '.steps[] | select(.status == "done") | .id' "$LEDGER" > "$work/contract-done.txt"
while IFS= read -r clause; do
  id="$(echo "$clause" | sed -E 's/^- \*\*([A-Z]+-[0-9]+)\*\*.*/\1/')"
  git grep -qI --untracked -w -e "$id" -- 'crates/*/tests/*' && continue
  open=0
  for step in $(echo "$clause" | sed -E 's/^[^(]*\(([^)]*)\).*/\1/' | tr -d ','); do
    grep -qx "$step" "$work/contract-done.txt" || open=1
  done
  [ "$open" -eq 1 ] && continue
  echo "check-contracts: $id is cited by no test, and every step that owed it is done"
  failed=1
done < "$work/contract-clauses.txt"

sed -E 's/^- \*\*([A-Z]+-[0-9]+)\*\*.*/\1/' "$work/contract-clauses.txt" | sort -u > "$work/contract-ids.txt"

# A facade that exists says which contract it answers to, where it is declared:
# a doc line "Contract: docs/contracts/<name>.md" naming a contract that is written.
sh scripts/check-facades.sh --list > "$work/contract-exports.txt"
grep -v -e '^#' -e '^$' "$DIR/FACADES" | awk '$2 == "facade" { print $1, $3 }' | while read -r crate item; do
  grep -qx "$crate $item" "$work/contract-exports.txt" || continue
  named="$(git grep -hI --untracked -B12 -E -e "(pub )?(trait|fn|struct|enum|type|const) $item([^A-Za-z0-9_]|\$)" -- "crates/$crate/src" \
    | grep -oE 'Contract: docs/contracts/[a-z-]+\.md' | sed 's/^Contract: //' | sort -u || :)" # wait-exempt: no-capability an absent annotation is reported just below
  if [ -z "$named" ]; then
    echo "check-contracts: $crate $item is a facade with no \"Contract: docs/contracts/<name>.md\" line above it"
    echo fail >> "$work/contract-failed.txt"
    continue
  fi
  for doc in $named; do
    [ -f "$doc" ] && continue
    echo "check-contracts: $crate $item names $doc, which is not written"
    echo fail >> "$work/contract-failed.txt"
  done
done

# A test that says which clauses it holds must name clauses that are written.
git grep -hI --untracked -E -e '^[[:space:]]*// contract: ' -- 'crates/*/tests/*' \
  | sed -E 's/^[[:space:]]*\/\/ contract: //' | tr ',' '\n' | tr -d ' ' | sort -u > "$work/contract-cited.txt" || : # wait-exempt: no-capability no annotated test yet is the common case
unknown="$(comm -23 "$work/contract-cited.txt" "$work/contract-ids.txt")"
if [ -n "$unknown" ]; then
  echo "check-contracts: tests cite clauses no contract writes:"
  echo "$unknown"
  failed=1
fi

# Every test stands on a contract: the line above it reads "// contract: RUN-3" or
# "// contract: RUN-3, RUN-4". A test with no clause to name is not a test here.
# The files listed in LEGACY-TESTS predate the contracts; the list may only shrink.
LEGACY="$DIR/LEGACY-TESTS"
grep -v -e '^#' -e '^$' "$LEGACY" | sort -u > "$work/contract-legacy.txt"
: > "$work/contract-loose.txt"
: > "$work/contract-holding.txt"
for file in $(git ls-files -co --exclude-standard -- 'crates/*.rs'); do
  loose="$(awk '
    /^[[:space:]]*#\[test\]/ {
      if (above !~ /^[[:space:]]*\/\/ contract: [A-Z]+-[0-9]+(, [A-Z]+-[0-9]+)*$/) print FILENAME ":" FNR
    }
    { if ($0 !~ /^[[:space:]]*#\[/) above = $0 }' "$file")"
  if [ -z "$loose" ]; then echo "$file" >> "$work/contract-holding.txt"; continue; fi
  grep -qx "$file" "$work/contract-legacy.txt" && continue
  echo "$loose" >> "$work/contract-loose.txt"
done
if [ -s "$work/contract-loose.txt" ]; then
  echo "check-contracts: tests that stand on no contract clause (write \"// contract: <ID>\" above each, or do not write the test):"
  sed -n '1,10p' "$work/contract-loose.txt"
  failed=1
fi
sort -u "$work/contract-holding.txt" > "$work/contract-holding-sorted.txt"
stale="$(comm -12 "$work/contract-legacy.txt" "$work/contract-holding-sorted.txt"; for file in $(cat "$work/contract-legacy.txt"); do [ -f "$file" ] || echo "$file"; done)"
if [ -n "$stale" ]; then
  echo "check-contracts: listed in $LEGACY but gone or now on contracts (remove the line):"
  echo "$stale"
  failed=1
fi

if [ "$mode" = "--tests" ]; then
  if ! grep -q "scripts/check-contracts.sh --tests" crates/bamboozle-guard/build.rs; then
    echo "check-contracts: the build does not run this check with --tests, so a new entry on either list would not fail it"
    failed=1
  fi
  if [ -s "$work/contract-legacy.txt" ]; then
    echo "check-contracts: $(grep -c . "$work/contract-legacy.txt") test files that predate the contracts are still listed in $LEGACY"
    failed=1
  fi
  if grep -q ' legacy ' "$DIR/FACADES"; then
    echo "check-contracts: exports that predate the contracts are still declared in $DIR/FACADES"
    failed=1
  fi
fi

[ -s "$work/contract-failed.txt" ] && failed=1
[ "$failed" -eq 0 ] && echo "check-contracts: green, $(grep -c . "$work/contract-clauses.txt") clauses"
rm -rf "$work" # not in a trap: with one, sh ends a broken script with 0
exit "$failed"
