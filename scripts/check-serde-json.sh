#!/bin/sh
# Holds the serde-json skill's measurable rules: every manifest naming the crate
# enables preserve_order, only the preset JSON module calls it, and nothing
# removes a key with the order-breaking remove.
set -eu
cd "$(dirname "$0")/.."

SEAM='^crates/bamboozle-preset/src/preset_json[^/]*\.rs:'
failed=0

for manifest in $(git ls-files -co --exclude-standard -- '*Cargo.toml'); do
  line="$(grep -E '^serde_json[[:space:]]*=' "$manifest" || :)" # wait-exempt: no-capability an absent match is the common case, not an error
  [ -n "$line" ] || continue
  case "$line" in
    *preserve_order*) ;;
    *) echo "check-serde-json: $manifest names serde_json without preserve_order"; failed=1 ;;
  esac
done

outside="$(git grep -nI --untracked -e 'serde_json::' -- 'crates/**/*.rs' | grep -Ev "$SEAM" || :)" # wait-exempt: no-capability an absent match is the green case
if [ -n "$outside" ]; then
  echo "check-serde-json: serde_json:: is named outside the preset JSON module:"
  echo "$outside"
  failed=1
fi

removes="$(git grep -nI --untracked -e '\.remove(' -- 'crates/bamboozle-preset/src/preset_json*.rs' || :)" # wait-exempt: no-capability an absent match is the green case
if [ -n "$removes" ]; then
  echo "check-serde-json: remove breaks key order under preserve_order; use shift_remove:"
  echo "$removes"
  failed=1
fi

[ "$failed" -eq 0 ] && echo "check-serde-json: green"
exit "$failed"
