#!/bin/sh
# The command as a user gets it: installed from this tree into a folder outside
# the repository, it answers its version and plans the golden import there, and
# the release workflow packages it under its own name.
set -eu
cd "$(dirname "$0")/.."
REPO="$(pwd)"
GOLDEN="$REPO/fixtures/golden/polymaker-ht-pla-pro-h2c/Polymaker-HT-PLA-Pro.bbsflmt"
version="$(cargo metadata --no-deps --format-version 1 | jq -r '.packages[] | select(.name == "bamboozle-cli") | .version')"
[ "$version" != "0.0.0" ] || { echo "release-probe: the release has been given no version"; exit 1; }

OUT="$(mktemp -d)"
cargo install --quiet --locked --path crates/bamboozle-cli --root "$OUT"
mkdir -p "$OUT/studio"
cd "$OUT"

said="$(./bin/bamboozle --version)"
[ "$said" = "bamboozle $version" ] || { echo "release-probe: the installed command says '$said', not 'bamboozle $version'"; exit 1; }

plan="$(./bin/bamboozle import filament "$GOLDEN" --studio-dir "$OUT/studio" --system-dir "$REPO/fixtures/studio-system" --dry-run)"
case "$plan" in
  *'would '*) ;;
  *) echo "release-probe: the dry run printed no plan: $plan"; exit 1 ;;
esac

for target in aarch64-apple-darwin x86_64-apple-darwin x86_64-pc-windows-msvc x86_64-unknown-linux-gnu; do
  grep -qF "$target" "$REPO/.github/workflows/release.yml" || { echo "release-probe: the release workflow builds no package for $target"; exit 1; }
done

echo "release-probe: $said, installed outside the repository, plans the golden import; packages for four targets"
