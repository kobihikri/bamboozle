#!/bin/sh
# Holds the md-5 skill's measurable rules: every manifest naming the crate turns
# its default features off, and only the identity module calls it.
set -eu
cd "$(dirname "$0")/.."

SEAM='^crates/bamboozle-preset/src/identity[^/]*\.rs:'
failed=0

for manifest in $(git ls-files -co --exclude-standard -- '*Cargo.toml'); do
  line="$(grep -E '^md-5[[:space:]]*=' "$manifest" || :)" # wait-exempt: no-capability an absent match is the common case, not an error
  [ -n "$line" ] || continue
  case "$line" in
    *'default-features = false'*) ;;
    *) echo "check-md5: $manifest names md-5 with its default features on"; failed=1 ;;
  esac
done

outside="$(git grep -nI --untracked -e 'md5::' -- 'crates/**/*.rs' | grep -Ev "$SEAM" || :)" # wait-exempt: no-capability an absent match is the green case
if [ -n "$outside" ]; then
  echo "check-md5: md5:: is named outside the identity module:"
  echo "$outside"
  failed=1
fi

[ "$failed" -eq 0 ] && echo "check-md5: green"
exit "$failed"
