#!/bin/sh
# Proves the build itself holds the guardrails. It works on a copy of the tree
# under target/, so the tree it judges is never written to: the copy builds as
# it stands, stops building when a guardrail is broken there on purpose, and
# builds again once the plant is taken away.
#   check-build-guard.sh test     plants a test on no contract clause
#   check-build-guard.sh export   plants an export nobody declared
# Crates named after the plant are each built alone; with none named, the
# workspace and every crate alone are, for a build of one crate is a build too.
set -eu
cd "$(dirname "$0")/.."

plant="${1:-}"
[ $# -eq 0 ] || shift
COPY=target/guard-tree
PLANT="$COPY/crates/bamboozle-run/tests/planted_by_the_build_guard.rs"
STRUCK='bamboozle-tui facade draw_page'
DECLARED="$COPY/docs/contracts/FACADES"
LOG="$PWD/target/build-guard.log"

rm -rf "$COPY/crates"
mkdir -p "$COPY"
git ls-files -co --exclude-standard -z | rsync -a --from0 --files-from=- ./ "$COPY/"
[ -d "$COPY/.git" ] || git -C "$COPY" init -q
rm -f "$PLANT"

builds() { (cd "$COPY" && CARGO_TARGET_DIR=target cargo build --quiet "$@") > "$LOG" 2>&1; }
# Whether the build of these crates was refused by a guardrail, and by nothing else.
refused() { ! builds "$@" && grep -q 'refused this build' "$LOG"; }

if [ $# -eq 0 ]; then
  set -- --workspace
  for manifest in crates/*/Cargo.toml; do
    set -- "$@" "$(basename "$(dirname "$manifest")")"
  done
fi

if ! builds --workspace; then
  echo "check-build-guard: the copy does not build as it stands; see target/build-guard.log"
  exit 1
fi

case "$plant" in
  test) printf '#[test]\nfn stands_on_no_contract() {}\n' > "$PLANT" ;;
  export)
    grep -q "^$STRUCK\$" docs/contracts/FACADES || { echo "check-build-guard: $STRUCK is not declared, so there is nothing to strike"; exit 1; }
    grep -v "^$STRUCK\$" docs/contracts/FACADES > "$DECLARED" ;;
  *) echo "check-build-guard: say what to plant: test or export"; exit 2 ;;
esac

failed=0
for built in "$@"; do
  [ "$built" = --workspace ] || built="--package=$built"
  if ! refused "$built"; then
    echo "check-build-guard: cargo build $built was not refused with a broken guardrail planted ($plant)"
    failed=1
  fi
done
rm -f "$PLANT"
cp docs/contracts/FACADES "$DECLARED"
if ! builds --workspace; then
  echo "check-build-guard: the build stays broken after the plant was taken away"
  failed=1
fi

[ "$failed" -eq 0 ] && echo "check-build-guard: green ($plant)"
exit "$failed"
