#!/bin/sh
# The README presents the film as the demo of ONE use case: it sits under a
# "Use cases" section, inside the filament-import entry, never above it.
set -eu
cd "$(dirname "$0")/.."
fail() { echo "readme-use-cases: $1" >&2; exit 1; }
line() { grep -n -m 1 "$1" README.md | cut -d: -f1; }
section=$(line '^## Use cases')
entry=$(line '^### Import vendor filament profiles')
film=$(line 'assets/demo-filament-import.webp')
[ -n "$section" ] || fail "no 'Use cases' section"
[ -n "$entry" ] || fail "no 'Import vendor filament profiles' entry"
[ -n "$film" ] || fail "the film is not embedded"
[ "$section" -lt "$entry" ] || fail "the entry is not under the section"
[ "$entry" -lt "$film" ] || fail "the film sits above its use case"
! grep -q 'demo-fast.gif' README.md || fail "the superseded clip is still referenced"
! grep -q 'Download a file for each filament and each printer' README.md || fail "the overstated manual-download row is still there"
grep -q 'More use cases will follow' README.md || fail "the README does not say more use cases follow"
echo "readme-use-cases: the film sits under its own use case"
