#!/bin/sh
# Holds the owner's approval of the printed screens to the page approved.
#
# docs/design/APPROVED carries the owner's own words and the digest of
# docs/design/screens.md as it was when they approved it. A screen that
# changes afterwards changes the page, so the approval no longer names it
# and this check fails until the owner approves again.
#
#   sh scripts/check-approval.sh            fails without an approval of this page
#   sh scripts/check-approval.sh --digest   prints the digest an approval must name
set -eu

cd "$(dirname "$0")/.."
page=docs/design/screens.md
approval=docs/design/APPROVED

digest=$(shasum -a 256 "$page" | cut -d ' ' -f 1)

if [ "${1:-}" = "--digest" ]; then
    echo "$digest"
    exit 0
fi

if [ ! -s "$approval" ]; then
    echo "check-approval: the owner has not approved the screens: $approval is empty or missing" >&2
    exit 1
fi

if grep -q "$digest" "$approval"; then
    echo "check-approval: green, the owner approved the page $digest"
    exit 0
fi

echo "check-approval: $approval does not name the page as it is now ($digest); the screens changed since the approval" >&2
exit 1
