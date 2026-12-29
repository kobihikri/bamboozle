#!/bin/sh
# Writes the reference from a project Studio saved with the golden preset as
# its only filament: the project's value at every key Studio's standalone
# filament states, and nothing else of the project.
# usage: sh scripts/oracle-capture.sh <project>.3mf
set -eu
dir=fixtures/golden/polymaker-ht-pla-pro-h2c
unzip -p "$1" Metadata/project_settings.config > "$dir/.project.json"
jq -S --slurpfile keys "$dir/studio-resolved-parent.json" 'with_entries(select(.key as $key | $keys[0] | has($key))) | del(.name, .from, .version)' "$dir/.project.json" > "$dir/studio-resolved.json"
rm "$dir/.project.json"
echo "oracle-capture: wrote $dir/studio-resolved.json"
