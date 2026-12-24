#!/usr/bin/env bash
# Build the release Android App Bundle (.aab) and copy it to ./dist.
#
#   script/build-android-aab.sh
#
# Output: dist/skyshield-game-android-arm64.aab
#
# Env:
#   ANDROID_KEYSTORE_FILE / ANDROID_KEYSTORE_PASSWORD / ANDROID_KEY_ALIAS /
#   ANDROID_KEY_PASSWORD   required upload signing config (loaded from
#                          android/.env.local when present)
#   ANDROID_VERSION_CODE   integer versionCode (default: 1)
#   SKIP_NATIVE=1          reuse the already-built jniLibs instead of running cargo-ndk
#   ABI                    native ABI (default: arm64-v8a)
set -euo pipefail

repo_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
abi="${ABI:-arm64-v8a}"

env_file="$repo_root/android/.env.local"
if [ -f "$env_file" ]; then
  set -a
  # Values come from a local, machine-specific env file.
  # shellcheck source=/dev/null
  . "$env_file"
  set +a
fi

missing=0
for name in ANDROID_KEYSTORE_FILE ANDROID_KEYSTORE_PASSWORD ANDROID_KEY_ALIAS ANDROID_KEY_PASSWORD; do
  if [ -z "${!name:-}" ]; then
    echo "error: $name is not set" >&2
    missing=1
  fi
done
if [ "$missing" -ne 0 ]; then
  echo "error: fill the signing variables in $env_file or export them before running" >&2
  exit 1
fi
if [ ! -f "$ANDROID_KEYSTORE_FILE" ]; then
  echo "error: keystore not found: $ANDROID_KEYSTORE_FILE" >&2
  exit 1
fi

version="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$repo_root/Cargo.toml" | head -n 1)"
version="${version:-0.0.0}"

command -v java >/dev/null || {
  echo "error: java not found; install JDK 17 (and JDK 25 for the Gradle daemon)" >&2
  exit 1
}

if [ "${SKIP_NATIVE:-0}" != 1 ]; then
  command -v cargo >/dev/null || { echo "error: cargo not found" >&2; exit 1; }
  command -v cargo-ndk >/dev/null || {
    echo "error: cargo-ndk not found; install it with 'cargo install cargo-ndk'" >&2
    exit 1
  }
  echo "==> building native library ($abi, android-release)"
  (
    cd "$repo_root/crates/skyshield-mobile"
    # android-release keeps Rust debug symbols; AGP strips the shipped .so and
    # packages the symbols into the AAB for Google Play.
    RUST_FONTCONFIG_DLOPEN=on cargo ndk -t "$abi" \
      -o ../../android/app/src/main/jniLibs --platform 26 \
      build --locked --lib --profile android-release
  )
fi


echo "==> assembling release bundle ($version)"
(
  cd "$repo_root/android"
  APP_VERSION="$version" \
    ANDROID_VERSION_CODE="${ANDROID_VERSION_CODE:-1}" \
    ./gradlew --build-cache :app:bundleRelease
)

aab="$repo_root/android/app/build/outputs/bundle/release/app-release.aab"
[ -s "$aab" ] || {
  echo "error: AAB not found: $aab" >&2
  exit 1
}

mkdir -p "$repo_root/dist"
dest="$repo_root/dist/skyshield-game-android-arm64.aab"
cp "$aab" "$dest"
echo "==> $dest"
