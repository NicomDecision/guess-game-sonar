# Platforms, CI and releases

## Desktop

- **Linux** — needs `libfontconfig1-dev libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev`. Wayland first, X11 fallback. Wayland takes the icon from the desktop entry, so the app id must match `packaging/linux/ua.com.nicom.neboshchyt.desktop`.
- **macOS** — arm64 only; the release ships one Apple Silicon binary, with no Intel build and no `lipo` step. Sets the process name to `НЕБОЩИТ` and the Dock icon itself, so a bare `cargo run` looks right.
- **App bundle** — `script/make-macos-app.sh BINARY OUT.zip [VERSION]`. Not signed or notarized: Gatekeeper needs `xattr -dr com.apple.quarantine` on first launch.

## Android

| Setting                   | Value                                                                    |
| ------------------------- | ------------------------------------------------------------------------ |
| App id                    | `ua.com.nicom.neboshchyt`                                                |
| minSdk / compile / target | 26 / 35 / 35                                                             |
| NDK / ABI                 | 27.3.13750724; `arm64-v8a`, or `-Pabi=x86_64` for emulators and Waydroid |
| Signing                   | release APK is debug-signed; no keystore exists in the repo or CI        |

- Build commands and helper scripts: see the README.
- `android_main` exits the process when the event loop ends, because the GPUI platform cannot be re-initialised for a recreated Activity.
- Back gesture: `OnBackInvokedCallback` from API 33. The first press shows a toast, a second one within two seconds exits.
- Lays out edge to edge; the Rust UI pads itself by the reported inset.

## iOS

- `ios/project.yml` is the source; the `.xcodeproj` and `Info.plist` are generated and gitignored.
- iOS 16+, arm64, portrait. Device and Apple Silicon simulator; Intel simulators are not supported.
- FFI: `guess_game_sonar_ios_register_app`, `set_preferences` (dark mode, reduce motion), `startup_error`. Launch runs in `run_launch_guarded`, so a panic becomes an error screen instead of an abort.
- `os-logging` only for real Apple builds. The device build, and with it the unsigned IPA, is disabled in CI for now.

## CI and releases

| Workflow      | Trigger                                 | Does                                                                                      |
| ------------- | --------------------------------------- | ----------------------------------------------------------------------------------------- |
| `test.yml`    | pull requests, called by release        | Desktop and mobile tests, iOS cross-check on Linux                                        |
| `release.yml` | push to `main`                          | Test, bump patch version, build, create the release                                       |
| `publish.yml` | called by release, or manual with a tag | AUR and the Homebrew cask; skipped when their secrets are unset. Google Play is disabled. |

1. Tests run.
2. `prepare-release` bumps the patch version, refreshes the lockfiles, commits and pushes.
3. Builds run from that commit: Linux x86_64 and arm64, the Apple Silicon macOS `.app` zip, the Android APK, and the iOS simulator zip. The iOS device IPA is commented out for now.
4. `publish-release` writes `SHA256SUMS` and creates the tag and release.

Assets: `guess-game-sonar-linux`, `-linux-arm64`, the `.desktop` file and icon, `-macos.zip`, `-android-arm64.apk`, `-ios-simulator.zip`, `SHA256SUMS`. `script/install.sh` prints the release tag it is about to install, verifies downloads against `SHA256SUMS`, and links to `docs/`; `packaging/` feeds the Homebrew cask and AUR package.
