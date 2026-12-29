#!/bin/sh
# Holds the reference Studio wrote for the golden preset: present, recorded in
# the manifest unchanged, and truly Studio's resolution of that preset.
set -eu
dir=fixtures/golden/polymaker-ht-pla-pro-h2c
file=$dir/studio-resolved.json
wanted='Polymaker HT-PLA Pro @Bambu Lab H2C 0.4 nozzle'
[ -f "$file" ] || { echo "oracle-check: $file is missing"; exit 1; }
(cd fixtures && grep -F "  golden/polymaker-ht-pla-pro-h2c/studio-resolved.json" MANIFEST.sha256 | shasum -a 256 -c - >/dev/null) || { echo "oracle-check: $file is not the recorded reference"; exit 1; }
jq -e --arg wanted "$wanted" '.filament_settings_id == [$wanted]' "$file" >/dev/null || { echo "oracle-check: the reference is not Studio's resolution of $wanted"; exit 1; }
jq -e '(.filament_extruder_variant | length) == (.filament_flow_ratio | length)' "$file" >/dev/null || { echo "oracle-check: the reference does not carry one flow ratio per variant"; exit 1; }
echo "oracle-check: $file is Studio's resolution of $wanted"
