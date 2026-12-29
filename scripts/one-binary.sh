#!/bin/sh
# The command is built under one name only: bamboozle.
set -eu
built=$(cargo metadata --no-deps --format-version 1 | jq -c '[.packages[].targets[] | select(.kind | index("bin")) | .name]')
[ "$built" = '["bamboozle"]' ] || { echo "one-binary: built as $built, not as bamboozle alone"; exit 1; }
echo "one-binary: the command is built as bamboozle alone"
