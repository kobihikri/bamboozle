#!/bin/sh
# Holds the strategy pattern over the production sources.
#   1. A strategy is a type that implements a port of the run. Every port so
#      implemented is declared as a facade in docs/contracts/FACADES.
#   2. A strategy is constructed only at the composition site, or in the file
#      that declares it. Tests are not read: a contract suite builds the
#      strategy it runs against.
#   3. No strategy measures or logs for itself: time and bytes are measured,
#      and records written, by the one wrapper the run composes every call
#      under. The clock's own strategy is the one that may read time; a date
#      written into a file is data, not a measurement, and is left alone.
# check-strategies.sh --list prints each strategy as "<port> <type> <file>".
set -eu
cd "$(dirname "$0")/.."

DECLARED=docs/contracts/FACADES
PORTS_OF=bamboozle-run
SITE='crates/bamboozle-cli/src/chosen.rs crates/bamboozle-cli/src/compose.rs'
MEASURES='Instant|\.elapsed\(|println!|eprintln!|dbg!|log::'
READS_TIME=Clock

work="$(mktemp -d)" # two builds may run this at once
git ls-files -co --exclude-standard -- 'crates/*/src/*.rs' > "$work/strategies-sources.txt"
ports="$(grep -hoE '^pub trait [A-Za-z]+' crates/$PORTS_OF/src/*.rs | awk '{ print $3 }' | tr '\n' '|' | sed 's/|$//')"

# "<port> <type> <file>" for every implementation of a port of the run.
xargs grep -nE "^impl(<[^>]*>)? ($ports) for [A-Za-z]+" < "$work/strategies-sources.txt" \
  | sed -E "s/^([^:]+):[0-9]+:impl(<[^>]*>)? ($ports) for ([A-Za-z]+).*/\3 \4 \1/" \
  | sort -u > "$work/strategies.txt"

if [ "${1:-}" = "--list" ]; then cat "$work/strategies.txt"; rm -rf "$work"; exit 0; fi

failed=0
[ -s "$work/strategies.txt" ] || { echo "check-strategies: no strategy was found"; exit 1; }

while read -r port type file; do
  if ! grep -qx "$PORTS_OF facade $port" "$DECLARED"; then
    echo "check-strategies: $type in $file implements $port, which is not a declared facade"
    failed=1
  fi
  for source in $(grep -v -x -e "$file" "$work/strategies-sources.txt"); do
    case " $SITE " in *" $source "*) continue ;; esac
    built="$(grep -nE "(^|[^A-Za-z0-9_])$type(::[a-z_]+\(| \{|\()" "$source" | grep -vE '^[0-9]+:[[:space:]]*(//|impl|pub struct|struct|pub use|use) ' || :)" # wait-exempt: no-capability no construction found is the green case
    [ -z "$built" ] && continue
    echo "check-strategies: $type is constructed outside the composition site, in $source:"
    echo "$built"
    failed=1
  done
  [ "$port" = "$READS_TIME" ] && continue
  measured="$(grep -nE "$MEASURES" "$file" | grep -vE '^[0-9]+:[[:space:]]*//' || :)" # wait-exempt: no-capability no measuring found is the green case
  [ -z "$measured" ] && continue
  echo "check-strategies: $type measures or logs for itself, in $file:"
  echo "$measured"
  failed=1
done < "$work/strategies.txt"

[ "$failed" -eq 0 ] && echo "check-strategies: green, $(grep -c . "$work/strategies.txt") strategies of $(awk '{ print $1 }' "$work/strategies.txt" | sort -u | grep -c .) ports"
rm -rf "$work" # not in a trap: with one, sh ends a broken script with 0
exit "$failed"
