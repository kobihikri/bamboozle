#!/bin/sh
# Holds the ratatui skill's measurable rules: every manifest naming the crate pins
# 0.30.2 with default features off and the crossterm 0.29 backend alone, only the
# bamboozle-tui crate calls it, and a file that enters the screen also restores it and
# acts on key presses alone.
set -eu
cd "$(dirname "$0")/.."

SEAM='^crates/bamboozle-tui/'
failed=0

for manifest in $(git ls-files -co --exclude-standard -- '*Cargo.toml'); do
  line="$(grep -E '^ratatui[[:space:]]*=' "$manifest" || :)" # wait-exempt: no-capability an absent match is the common case, not an error
  [ -n "$line" ] || continue
  case "$line" in
    *'"=0.30.2"'*'default-features = false'*'features = ["crossterm_0_29"]'*) ;;
    *) echo "check-ratatui: $manifest does not pin ratatui =0.30.2 with default features off and crossterm_0_29 alone"; failed=1 ;;
  esac
done

outside="$(git grep -nI --untracked -e 'ratatui::' -- 'crates/**/*.rs' | grep -Ev "$SEAM" || :)" # wait-exempt: no-capability an absent match is the green case
if [ -n "$outside" ]; then
  echo "check-ratatui: ratatui:: is named outside crates/bamboozle-tui:"
  echo "$outside"
  failed=1
fi

entered="$(git grep -lI --untracked -E -e 'ratatui::(init|run)\(' -- 'crates/bamboozle-tui/**/*.rs' || :)" # wait-exempt: no-capability an absent match means nothing enters the screen yet
for file in $entered; do
  for owed in 'KeyEventKind::Press' 'restore'; do
    grep -qF "$owed" "$file" && continue
    echo "check-ratatui: $file enters the screen without $owed"
    failed=1
  done
done

[ "$failed" -eq 0 ] && echo "check-ratatui: green"
exit "$failed"
