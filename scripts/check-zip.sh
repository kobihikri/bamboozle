#!/bin/sh
# Holds the zip skill's measurable rules: the crate's default features stay off
# wherever a manifest names it, and only the bundle reader calls it.
set -eu
cd "$(dirname "$0")/.."

SEAM='^crates/bamboozle-preset/src/bundle[^/]*\.rs:'
failed=0

for manifest in $(git ls-files -co --exclude-standard -- '*Cargo.toml'); do
  line="$(grep -E '^zip[[:space:]]*=' "$manifest" || :)" # wait-exempt: no-capability an absent match is the common case, not an error
  [ -n "$line" ] || continue
  case "$line" in
    *'default-features = false'*) ;;
    *) echo "check-zip: $manifest enables zip's default features"; failed=1 ;;
  esac
done

outside="$(git grep -nI --untracked -e 'zip::' -- 'crates/**/*.rs' | grep -Ev "$SEAM" || :)" # wait-exempt: no-capability an absent match is the green case
if [ -n "$outside" ]; then
  echo "check-zip: zip:: is named outside the bundle reader:"
  echo "$outside"
  failed=1
fi

[ "$failed" -eq 0 ] && echo "check-zip: green"
exit "$failed"
