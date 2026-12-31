#!/bin/sh
# A release is out, whole, and built from what it says:
#   sh scripts/check-release.sh <tag> [--installed]
#   - the tag names the version this tree's command carries
#   - a trial passed before it, on code that is the same as the tag's
#   - the release workflow passed for that tag, on the commit the tag names:
#     coverage, then the tests on macOS, Windows and Linux
#   - the release is published, and carries a package for each system
# With --installed also: the release is the latest, which is the one the README's
# one line fetches, and on a fresh machine of each kind the README's one line
# installed that release, and the command answered the tag's version.
#   sh scripts/check-release.sh --trial
#   - a trial of the release workflow, started by hand on main, passed on code
#     that is the same as this tree's: coverage, then for each package the
#     tests, the build and the packaging on its own system
set -eu
cd "$(dirname "$0")/.."
TAG=${1:?the tag to check, such as v0.5.0, or --trial}
SMALLEST=100000
MACHINES="macos-latest macos-15-intel windows-latest ubuntu-latest"

fail() { echo "check-release: $1" >&2; exit 1; }

# What a trial is a verdict on: the code, what it is held to, and the workflow.
JUDGED="crates Cargo.toml Cargo.lock docs/contracts scripts/check-coverage.sh .github/workflows/release.yml"

# The newest trial that passed, as its run and its commit.
trial() {
  gh run list --workflow release.yml --branch main --event workflow_dispatch --json databaseId,headSha,conclusion \
    --jq '[.[] | select(.conclusion == "success")][0] | select(.) | "\(.databaseId) \(.headSha)"'
}

if [ "$TAG" = --trial ]; then
  found=$(trial)
  [ -n "$found" ] || fail "no trial of the release workflow has passed"
  run=${found% *}
  commit=${found#* }
  # shellcheck disable=SC2086 # the paths are words
  [ -z "$(git status --porcelain -- $JUDGED)" ] && git diff --quiet "$commit" HEAD -- $JUDGED ||
    fail "the trial $run passed at $commit, whose code is not this tree's"
  jobs=$(gh run view "$run" --json jobs)
  for target in aarch64-apple-darwin x86_64-apple-darwin x86_64-pc-windows-msvc x86_64-unknown-linux-gnu; do
    echo "$jobs" | jq -e --arg target "$target" \
      'any(.jobs[]; (.name | startswith("package (") and contains($target)) and .conclusion == "success")' > /dev/null ||
      fail "the trial $run did not package $target"
  done
  echo "check-release: the trial $run passed at $commit and packaged for 4 targets"
  exit 0
fi

version=$(cargo metadata --no-deps --format-version 1 |
  jq -r '.packages[] | select(.name == "bamboozle-cli") | .version')
[ "v$version" = "$TAG" ] || fail "this tree is version $version, not $TAG"

commit=$(gh api "repos/{owner}/{repo}/commits/$TAG" --jq .sha) ||
  fail "the tag $TAG is not on GitHub"
tried=no
for sha in $(gh run list --workflow release.yml --branch main --event workflow_dispatch \
  --json headSha,conclusion --jq '.[] | select(.conclusion == "success") | .headSha'); do
  # shellcheck disable=SC2086 # the paths are words
  ! git diff --quiet "$sha" "$commit" -- $JUDGED || tried=yes
done
[ "$tried" = yes ] || fail "no trial passed on the code $TAG names, at $commit"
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

latest=$(gh api "repos/{owner}/{repo}/releases/latest" --jq .tag_name)
[ "$latest" = "$TAG" ] || fail "the one-line installers fetch $latest, not $TAG"

run=$(gh run list --workflow release.yml --branch "$TAG" --commit "$commit" \
  --json databaseId,conclusion --jq '[.[] | select(.conclusion == "success")][0].databaseId')
jobs=$(gh run view "$run" --json jobs)
for machine in $MACHINES; do
  echo "$jobs" | jq -e --arg name "installed ($machine)" \
    'any(.jobs[]; .name == $name and .conclusion == "success")' > /dev/null ||
    fail "the release $TAG was not installed on $machine"
done
echo "check-release: $TAG was installed by its one line and answered its version on: $MACHINES"
