#!/bin/sh
# Holds each crate's public items equal to what docs/contracts/FACADES declares.
# A line there reads "<crate> <kind> <item>": a facade is an entry with a
# contract; legacy is an export that predates the contracts and may only go.
#   check-facades.sh           every export is declared; a legacy line whose export is gone is stale
#   check-facades.sh --built   also: every declared facade is exported, and every test builds
#   check-facades.sh --list    prints what the crates export now
set -eu
cd "$(dirname "$0")/.."

DECLARED=docs/contracts/FACADES
mode="${1:-}"

exports() {
  for manifest in crates/*/Cargo.toml; do
    crate="$(basename "$(dirname "$manifest")")"
    lib="crates/$crate/src/lib.rs"
    [ -f "crates/$crate/src/main.rs" ] && echo "$crate main"
    [ -f "$lib" ] || continue
    awk -v crate="$crate" '
      { sub(/\/\/.*/, ""); text = text " " $0 }
      END {
        count = split(text, statements, ";")
        for (i = 1; i <= count; i++) {
          s = statements[i]; gsub(/[ \t]+/, " ", s); sub(/^ /, "", s)
          if (s ~ /^pub use /) {
            sub(/^pub use /, "", s)
            if (s ~ /\{/) { sub(/^.*\{/, "", s); sub(/\}.*$/, "", s) }
            parts = split(s, names, ",")
            for (j = 1; j <= parts; j++) {
              n = names[j]; gsub(/^ +| +$/, "", n)
              if (n == "") continue
              if (n ~ / as /) sub(/^.* as /, "", n)
              sub(/^.*::/, "", n)
              print crate, n
            }
          } else if (s ~ /^pub (mod|fn|struct|enum|trait|const|static|type) /) {
            split(s, words, " "); n = words[3]; sub(/[^A-Za-z0-9_].*$/, "", n)
            print crate, n
          }
        }
      }' "$lib"
  done | sort -u
}

if [ "$mode" = "--list" ]; then exports; exit 0; fi

# --has <crate> <item>: that one declared facade is exported and its crate builds.
if [ "$mode" = "--has" ]; then
  crate="$2"; item="$3"
  grep -qx "$crate facade $item" "$DECLARED" || { echo "check-facades: $crate $item is not declared as a facade"; exit 1; }
  exports | grep -qx "$crate $item" || { echo "check-facades: $crate does not export $item yet"; exit 1; }
  cargo build -p "$crate" --quiet || { echo "check-facades: $crate does not build"; exit 1; }
  echo "check-facades: $crate exports the facade $item"
  exit 0
fi
[ -f "$DECLARED" ] || { echo "check-facades: $DECLARED is not written"; exit 1; }

failed=0
mkdir -p target
work="$(mktemp -d)" # two builds may run this at once
exports > "$work/facades-exported.txt"
grep -v -e '^#' -e '^$' "$DECLARED" | awk '{ print $1, $3 }' | sort -u > "$work/facades-declared.txt"
grep -v -e '^#' -e '^$' "$DECLARED" | awk '$2 == "legacy" { print $1, $3 }' | sort -u > "$work/facades-legacy.txt"
grep -v -e '^#' -e '^$' "$DECLARED" | awk '$2 == "facade" { print $1, $3 }' | sort -u > "$work/facades-owed.txt"

undeclared="$(comm -23 "$work/facades-exported.txt" "$work/facades-declared.txt")"
if [ -n "$undeclared" ]; then
  echo "check-facades: exported but not declared (a new export is a facade with a contract, or it is private):"
  echo "$undeclared"
  failed=1
fi

stale="$(comm -23 "$work/facades-legacy.txt" "$work/facades-exported.txt")"
if [ -n "$stale" ]; then
  echo "check-facades: declared legacy but no longer exported (remove the line):"
  echo "$stale"
  failed=1
fi

if [ "$mode" = "--built" ]; then
  owed="$(comm -23 "$work/facades-owed.txt" "$work/facades-exported.txt")"
  if [ -n "$owed" ]; then
    echo "check-facades: declared as a facade but not exported yet:"
    echo "$owed"
    failed=1
  fi
  if ! cargo test --workspace --no-run > target/facades-build.log 2>&1; then
    echo "check-facades: the tests do not build; see target/facades-build.log"
    failed=1
  fi
fi

[ "$failed" -eq 0 ] && echo "check-facades: green"
rm -rf "$work" # not in a trap: with one, sh ends a broken script with 0
exit "$failed"
