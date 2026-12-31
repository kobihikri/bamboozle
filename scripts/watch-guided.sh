#!/bin/sh
# Runs the real guided screen, and again each time its source changes: run
# it in a terminal of your own and leave it open. The keys are live.
#
#   sh scripts/watch-guided.sh
#
# It lists what the vendors really publish: opening Polymaker fetches its list
# from its own site, and installing fetches the profiles chosen. They are written
# to a throwaway copy of the Studio folder the command's own tests lay out: the
# Studio folder of this machine is never touched. eSUN's file is looked for in
# the throwaway folder alone.
set -eu
# The keyboard of this window, kept for the screen: a program started beside a
# shell is otherwise given none, and /dev/tty cannot be waited on for keys here.
exec 3<&0

cd "$(dirname "$0")/.."
laid="${TMPDIR:-/tmp}/guided-resize"
play="${TMPDIR:-/tmp}/bamboozle-live-view"

if [ "${1:-}" = "once" ]; then
    stty sane
    printf '\033[?1049l\033[?25h'
    cargo build --quiet -p bamboozle-cli
    [ -d "$laid/studio-folder" ] ||
        cargo test --quiet -p bamboozle-cli --test command_contract -- a_resize_redraws_the_same_state
    rm -rf "$play"
    cp -R "$laid" "$play"
    # watchexec stops this shell alone. The screen is stopped with it: one left
    # behind would go on reading the keyboard, take keys from the next and draw
    # over it. The rule stands before the screen starts, so that no moment is
    # left in which this shell can be stopped alone.
    trap 'set +u; [ -z "$!" ] || kill "$!"; exit' TERM INT HUP
    target/debug/bamboozle --studio-dir "$play/studio-folder" \
        --downloads "$play/vendor-folder" <&3 &
    screen=$!
    wait "$screen" || echo "bamboozle left with $?"
    trap - TERM INT HUP
    stty sane
    echo "bamboozle ended; r and Enter runs it again, and any change to the source does too"
    while read -r again; do
        [ "$again" = "r" ] && exec sh "$0" once
    done
    exit 0
fi

command -v watchexec >/dev/null 2>&1 || exec sh "$0" once
exec watchexec --restart --wrap-process=none \
    --watch crates --exts rs,toml -- sh "$0" once
