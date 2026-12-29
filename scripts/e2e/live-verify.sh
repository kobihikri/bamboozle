#!/bin/sh
# Reads the golden import back from the Studio folder of this machine: the
# preset stands as the tool wrote it and Studio's cloud has given it a
# setting id, and the evidence of the launch it survived is on record.
set -eu
bundle=fixtures/golden/polymaker-ht-pla-pro-h2c/Polymaker-HT-PLA-Pro.bbsflmt
evidence=docs/filament-import-path/evidence/live-import.json
cargo run -q --release -p bfi-cli --bin bamboozle -- verify filament "$bundle" --synced
jq -e '.survivedLaunch == true and .synced == true' "$evidence" >/dev/null || { echo "live-verify: $evidence does not record a launch survived and a sync"; exit 1; }
echo "live-verify: the golden import stands in this machine's Studio, synced"
