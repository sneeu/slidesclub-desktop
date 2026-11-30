#!/bin/sh
# Release the app: build it (ad-hoc signed), zip it, and draft a GitHub Release v<version> with
# the zip. The version is Cargo.toml's. Then it prints the cask's new version and sha256 for
# sneeu/homebrew-tap (Casks/slides-club.rb; homebrew/ here holds a copy). Apple silicon only.
# Publish the draft (and push the cask) once checked; Homebrew needs the repo public.
set -eu
cd "$(dirname "$0")/.."

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' src-tauri/Cargo.toml | head -1)
tag="v$version"
zip="dist/slides.club-$version-arm64.zip"

if gh release view "$tag" >/dev/null 2>&1; then
  echo "$tag is already released: bump the version in src-tauri/Cargo.toml first." >&2
  exit 1
fi

bun run test
bun run build
rm -rf dist && mkdir dist
ditto -c -k --keepParent src-tauri/target/release/bundle/macos/slides.club.app "$zip"
sha=$(shasum -a 256 "$zip" | cut -d' ' -f1)

gh release create "$tag" "$zip" --draft --title "slides.club $version" \
  --notes "Install or update: \`brew install --cask sneeu/tap/slides-club\` (or \`brew upgrade\`). See the README for the one-time Open Anyway step."

echo
echo "Drafted $tag. Publish it: gh release edit $tag --draft=false"
echo "Then in sneeu/homebrew-tap, Casks/slides-club.rb:"
echo "  version \"$version\""
echo "  sha256 \"$sha\""
