#!/bin/sh
# Holds the ureq skill's measurable rules: every manifest naming the crate turns
# its default features off and asks for rustls alone, only the site module calls
# it, and that module sets a total time limit and a body limit and never takes
# an unlimited reader.
set -eu
cd "$(dirname "$0")/.."

SEAM_GLOB='crates/bamboozle-catalogue/src/site*.rs'
SEAM='^crates/bamboozle-catalogue/src/site[^/]*\.rs:'
failed=0

for manifest in $(git ls-files -co --exclude-standard -- '*Cargo.toml'); do
  line="$(grep -E '^ureq[[:space:]]*=' "$manifest" || :)" # wait-exempt: no-capability an absent match is the common case, not an error
  [ -n "$line" ] || continue
  case "$line" in
    *'default-features = false'*'features = ["rustls"]'*) ;;
    *) echo "check-ureq: $manifest does not name ureq with default features off and rustls alone"; failed=1 ;;
  esac
done

outside="$(git grep -nI --untracked -e 'ureq::' -- 'crates/**/*.rs' | grep -Ev "$SEAM" || :)" # wait-exempt: no-capability an absent match is the green case
if [ -n "$outside" ]; then
  echo "check-ureq: ureq:: is named outside the site module:"
  echo "$outside"
  failed=1
fi

called="$(git grep -lI --untracked -e 'ureq::' -- "$SEAM_GLOB" || :)" # wait-exempt: no-capability an absent match means nothing calls the crate yet
for file in $called; do
  for owed in 'timeout_global(Some(' '.limit(' 'https_only('; do
    grep -qF "$owed" "$file" && continue
    echo "check-ureq: $file calls ureq without $owed"
    failed=1
  done
  for barred in 'as_reader' 'into_reader'; do
    grep -qF "$barred" "$file" || continue
    echo "check-ureq: $file takes an unlimited reader through $barred"
    failed=1
  done
done

[ "$failed" -eq 0 ] && echo "check-ureq: green"
exit "$failed"
