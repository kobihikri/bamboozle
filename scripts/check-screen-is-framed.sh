#!/bin/sh
# The terminal screen draws the framed checkbox screen: the banner carries
# the tool's own version, and the bare rows are no longer what it draws.
set -eu

screen=crates/bamboozle-cli/src/terminal.rs

fail() {
    echo "screen-is-framed: $1"
    exit 1
}

grep -q 'screen\.frame(' "$screen" || fail "$screen does not draw the frame"
grep -q 'CARGO_PKG_VERSION' "$screen" || fail "$screen's banner lacks the version"
if grep -q 'screen\.lines(' "$screen"; then
    fail "$screen still draws the bare rows"
fi
echo "screen-is-framed: ok"
