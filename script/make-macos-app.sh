#!/usr/bin/env bash
# Bundle a skyshield-game executable into a macOS .app zip.
#
#   script/make-macos-app.sh BINARY OUTPUT.zip [VERSION]
#
# VERSION defaults to the version in Cargo.toml. Requires macOS tooling
# (ditto); the icon and Info.plist live under packaging/.
set -euo pipefail

if [ $# -lt 2 ]; then
  echo "usage: $0 BINARY OUTPUT.zip [VERSION]" >&2
  exit 2
fi

binary="$1"
output="$2"
repo_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
version="${3:-$(grep -m1 '^version = ' "$repo_root/Cargo.toml" | sed -E 's/version = "(.*)"/\1/')}"

[ -f "$binary" ] || {
  echo "binary not found: $binary" >&2
  exit 1
}

work="$(mktemp -d "${TMPDIR:-/tmp}/skyshield-game-app.XXXXXX")"
trap 'rm -rf "$work"' EXIT

app="$work/Sky Shield.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
install -m 755 "$binary" "$app/Contents/MacOS/skyshield-game"
cp "$repo_root/packaging/icons/AppIcon.icns" "$app/Contents/Resources/AppIcon.icns"
cp -R "$repo_root/packaging/macos/uk.lproj" "$app/Contents/Resources/uk.lproj"
sed -e "s/__VERSION__/$version/g" "$repo_root/packaging/macos/Info.plist" > "$app/Contents/Info.plist"
printf 'APPL????' > "$app/Contents/PkgInfo"

rm -f "$output"
ditto -c -k --sequesterRsrc --keepParent "$app" "$output"
echo "wrote $output"
