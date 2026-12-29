#!/bin/sh
# Proves the one-line installer: run from this tree into a scratch folder, it
# leaves a bamboozle there that answers the version of the newest release.
set -eu
cd "$(dirname "$0")/.."
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
BAMBOOZLE_DIR="$scratch/bin" sh install.sh > "$scratch/said.txt" 2>&1 || { cat "$scratch/said.txt"; exit 1; }
answered=$("$scratch/bin/bamboozle" --version)
case "$answered" in
  "bamboozle "[0-9]*) ;;
  *) echo "install-probe: the installed command answered '$answered'"; exit 1 ;;
esac
grep -q 'irm https://raw.githubusercontent.com/kobihikri/bamboozle/main/install.ps1' README.md || { echo "install-probe: the README does not give the Windows one-liner"; exit 1; }
grep -q 'curl -fsSL https://raw.githubusercontent.com/kobihikri/bamboozle/main/install.sh | sh' README.md || { echo "install-probe: the README does not give the macOS and Linux one-liner"; exit 1; }
test -f install.ps1 || { echo "install-probe: install.ps1 is missing"; exit 1; }
echo "install-probe: $answered installed by install.sh into a scratch folder; both one-liners are in the README"
