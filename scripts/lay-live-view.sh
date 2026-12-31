#!/bin/sh
# Lays a throwaway Bambu Studio folder to try the command on.
#   sh scripts/lay-live-view.sh <folder>
# It holds the profiles this machine's Bambu Studio ships with, copied, and a
# printer set up with one nozzle size. Nothing of the person's own is read:
# no preset they made, no account. Studio's own folder is not written to.
set -eu
cd "$(dirname "$0")/.."
play=${1:?the folder to lay}
laid="${TMPDIR:-/tmp}/guided-resize"

case "$(uname -s)" in
  Darwin) studio="$HOME/Library/Application Support/BambuStudio" ;;
  *) studio="${XDG_CONFIG_HOME:-$HOME/.config}/BambuStudio" ;;
esac

[ -d "$laid/studio-folder" ] ||
  cargo test --quiet -p bamboozle-cli --test command_contract -- a_resize_redraws_the_same_state
rm -rf "$play"
mkdir -p "$play/downloads"
cp -R "$laid/studio-folder" "$play/studio-folder"
if [ -d "$studio/system" ]; then
  rm -rf "$play/studio-folder/system"
  cp -R "$studio/system" "$play/studio-folder/system"
else
  echo "lay-live-view: no Bambu Studio here, so only the tests' few profiles install"
fi
