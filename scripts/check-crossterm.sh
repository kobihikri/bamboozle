#!/bin/sh
# Holds the crossterm skill's measurable rules: every manifest naming the crate
# turns its default features off and asks for events and windows alone, only the
# terminal module calls it, and that module undoes raw mode, acts on key presses
# alone and asks whether it has a terminal.
set -eu
cd "$(dirname "$0")/.."

SEAM_GLOB='crates/bamboozle-cli/src/terminal*.rs'
SEAM='^crates/bamboozle-cli/src/terminal[^/]*\.rs:'
failed=0

for manifest in $(git ls-files -co --exclude-standard -- '*Cargo.toml'); do
  line="$(grep -E '^crossterm[[:space:]]*=' "$manifest" || :)" # wait-exempt: no-capability an absent match is the common case, not an error
  [ -n "$line" ] || continue
  case "$line" in
    *'default-features = false'*'features = ["events", "windows"]'*) ;;
    *) echo "check-crossterm: $manifest does not name crossterm with default features off and events and windows alone"; failed=1 ;;
  esac
done

outside="$(git grep -nI --untracked -e 'crossterm::' -- 'crates/**/*.rs' | grep -Ev "$SEAM" || :)" # wait-exempt: no-capability an absent match is the green case
if [ -n "$outside" ]; then
  echo "check-crossterm: crossterm:: is named outside the terminal module:"
  echo "$outside"
  failed=1
fi

called="$(git grep -lI --untracked -e 'enable_raw_mode' -- "$SEAM_GLOB" || :)" # wait-exempt: no-capability an absent match means nothing enters raw mode yet
for file in $called; do
  for owed in 'disable_raw_mode' 'impl Drop for' 'KeyEventKind::Press' 'is_terminal()'; do
    grep -qF "$owed" "$file" && continue
    echo "check-crossterm: $file enters raw mode without $owed"
    failed=1
  done
  if grep -qF 'println!' "$file"; then
    echo "check-crossterm: $file prints a line with println! in raw mode"
    failed=1
  fi
done

[ "$failed" -eq 0 ] && echo "check-crossterm: green"
exit "$failed"
