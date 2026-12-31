#!/bin/sh
# A release is out, whole, and built from what it says:
#   sh scripts/check-release.sh <tag> [--installed]
#   - the tag names the version this tree's command carries
#   - the release workflow passed for that tag, on the commit the tag names:
#     coverage, then the tests on macOS, Windows and Linux
#   - the release is published, and carries a package for each system
# With --installed also: on a fresh machine of each kind the README's one line
# installed that release, and the command answered the tag's version.
set -eu
cd "$(dirname "$0")/.."
TAG=${1:?the tag to check, such as v0.5.0}
SMALLEST=100000
MACHINES="macos-latest macos-15-intel windows-latest ubuntu-latest"

fail() { echo "check-release: $1" >&2; exit 1; }

version=$(cargo metadata --no-deps --format-version 1 |
  jq -r '.packages[] | select(.name == "bamboozle-cli") | .version')
[ "v$version" = "$TAG" ] || fail "this tree is version $version, not $TAG"

commit=$(gh api "repos/{owner}/{repo}/commits/$TAG" --jq .sha) ||
  fail "the tag $TAG is not on GitHub"
passed=$(gh run list --workflow release.yml --branch "$TAG" --commit "$commit" \
  --json conclusion --jq '[.[] | select(.conclusion == "success")] | length')
[ "$passed" -gt 0 ] || fail "no release run passed for $TAG at $commit"

release=$(gh release view "$TAG" --json isDraft,assets) || fail "there is no release $TAG"
[ "$(echo "$release" | jq .isDraft)" = false ] || fail "the release $TAG is still a draft"
for package in aarch64-apple-darwin.tar.gz x86_64-apple-darwin.tar.gz \
  x86_64-pc-windows-msvc.zip x86_64-unknown-linux-gnu.tar.gz; do
  echo "$release" | jq -e --arg name "bamboozle-$TAG-$package" --argjson least "$SMALLEST" \
    'any(.assets[]; .name == $name and .size > $least)' > /dev/null ||
    fail "the release $TAG lacks bamboozle-$TAG-$package"
done
echo "check-release: $TAG passed its gate at $commit and carries its 4 packages"
[ "${2:-}" = --installed ] || exit 0

run=$(gh run list --workflow release.yml --branch "$TAG" --commit "$commit" \
  --json databaseId,conclusion --jq '[.[] | select(.conclusion == "success")][0].databaseId')
jobs=$(gh run view "$run" --json jobs)
for machine in $MACHINES; do
  echo "$jobs" | jq -e --arg name "installed ($machine)" \
    'any(.jobs[]; .name == $name and .conclusion == "success")' > /dev/null ||
    fail "the release $TAG was not installed on $machine"
done
echo "check-release: $TAG was installed by its one line and answered its version on: $MACHINES"
