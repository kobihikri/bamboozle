#!/bin/sh
# Shows the guided screen as it is right now, and again each time its source
# changes: run it in a terminal of your own and leave it open.
#
#   sh scripts/watch-screens.sh            every state, one below another
#   sh scripts/watch-screens.sh Choosing   one state, filling the window
#   sh scripts/watch-screens.sh play       every state in turn, Enter for the next
#
# The screens are drawn with made-up data; nothing is fetched or written.
set -eu

cd "$(dirname "$0")/.."
only="${1:-}"

show() {
    cargo run --quiet -p bamboozle-tui --example gallery -- \
        "$(tput cols)" "$(($(tput lines) - 2))" "$1"
}

if [ "$only" = "play" ]; then
    states="Looking Choosing Reviewing WaitingForStudio Applying Verifying Done PartlyDone Failed Left"
    while :; do
        for state in $states; do
            clear
            show "$state"
            printf '%s' "Enter for the next screen, Ctrl-C to stop "
            read -r _
        done
    done
fi

command -v watchexec >/dev/null 2>&1 || {
    echo "watch-screens: watchexec is not installed; showing the screens once" >&2
    show "$only"
    exit 0
}

exec watchexec --clear --watch crates/bamboozle-tui --watch crates/bamboozle-run --exts rs -- \
    "cargo run --quiet -p bamboozle-tui --example gallery -- \$(tput cols) \$((\$(tput lines) - 2)) $only"
