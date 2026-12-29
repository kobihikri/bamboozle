#!/bin/sh
# Installs bamboozle from its newest release on macOS or Linux.
#   curl -fsSL https://raw.githubusercontent.com/kobihikri/bamboozle/main/install.sh | sh
# BAMBOOZLE_DIR names another folder to install into; BAMBOOZLE_VERSION another release tag.
set -eu
repository=kobihikri/bamboozle
case "$(uname -s)-$(uname -m)" in
  Darwin-arm64) target=aarch64-apple-darwin ;;
  Darwin-x86_64) target=x86_64-apple-darwin ;;
  Linux-x86_64) target=x86_64-unknown-linux-gnu ;;
  *) echo "bamboozle: no package for $(uname -s) on $(uname -m)" >&2; exit 1 ;;
esac
newest() {
  curl -fsSL -o /dev/null -w '%{url_effective}' "https://github.com/$repository/releases/latest" | sed 's#.*/##'
}
tag=${BAMBOOZLE_VERSION:-$(newest)}
into=${BAMBOOZLE_DIR:-$HOME/.local/bin}
name=bamboozle-$tag-$target
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
curl -fsSL "https://github.com/$repository/releases/download/$tag/$name.tar.gz" | tar -xz -C "$scratch"
mkdir -p "$into"
install -m 755 "$scratch/$name/bamboozle" "$into/bamboozle"
echo "installed $("$into/bamboozle" --version) into $into"
case ":$PATH:" in
  *":$into:"*) echo "run it with: bamboozle" ;;
  *) echo "$into is not on your PATH; run it with: $into/bamboozle" ;;
esac
