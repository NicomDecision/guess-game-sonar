# Sonar: Guess the Number

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/NicomDecision/guess-game-sonar/HEAD/script/install.sh)"
```

Run `guess-game-sonar` for the desktop GUI or `guess-game-sonar --cli` for the terminal UI. The installer downloads the latest Linux (x86_64 and arm64) or macOS (Apple Silicon) release and sets up desktop integration: on Linux it installs a `Sonar: Guess the Number` application entry and icon, and on macOS it installs `Sonar - Guess the Number.app` into `~/Applications` and links the CLI into `~/.local/bin`. It adds the CLI directory to your shell profile when needed; restart your shell after the first install. Use `--prefix DIR` or `PREFIX` to change the location. Every download is checked against the release's `SHA256SUMS` before it runs or is installed.

### Homebrew (macOS)

The cask is published from the project's tap and installs the app into `/Applications` on Apple Silicon Macs, linking `guess-game-sonar` onto your `PATH`:

```bash
brew install --cask NicomDecision/sonar-tap/guess-game-sonar
```

The fully-qualified name taps `NicomDecision/homebrew-sonar-tap` automatically, so no separate `brew tap` is needed. The build is not signed or notarized; if Gatekeeper blocks the first launch, clear the quarantine flag and retry:

```bash
xattr -dr com.apple.quarantine "/Applications/Sonar - Guess the Number.app"
```

Update with `brew upgrade --cask guess-game-sonar` and remove with `brew uninstall --cask guess-game-sonar`.

### Uninstall

Run the installer again with `--uninstall`. It removes the binary, the macOS app, the desktop entry and the icon:

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/NicomDecision/guess-game-sonar/HEAD/script/install.sh)" -- --uninstall
```

The `PATH` line it added to your shell profile stays behind; delete the `# Added by the guess-game-sonar installer` block if you added it only for this app. Settings and stats in `~/.guess-game-sonar/` (or `$XDG_DATA_HOME/guess-game-sonar`) are kept; delete that folder to remove them too.

Other ways in: Android goes with `adb uninstall com.nicomua.guessgamesonar`, iOS by deleting the app.

![Desktop GUI and terminal CLI](assets/game.png)

## Game: Neboshchyt

| Mission | Range | Targets | Shared attempts | `--level` |
| --- | --- | ---: | ---: | --- |
| Training | 1–10 | 1 | Unlimited | `easy` |
| Patrol | 1–50 | 3 | 30 | `medium` |
| Night Watch | 1–100 | 5 | 50 | `hard` |
| Last Line | 1–250 | 10 | 75 | `extreme` |

Every accepted guess spends one attempt. A miss narrows the active range; a hit starts the next target with the original range. All three interfaces show up to 20 candidates, including the secret. The interactive CLI also accepts typed numbers elsewhere within the active range. A custom mission can set bounds, target count, shared budget, decorative movement and a time limit.

Mission statistics start fresh in `missions.json`; legacy `stats.json` is not imported or changed. Ambient sound and effects are off by default. Audio plays only when enabled and an output is available. Linux uses PulseAudio or PipeWire’s PulseAudio compatibility layer.

Skip the mission menu with `--level` (`-l`):

```bash
cargo run -- --level hard
cargo run -- --cli --level hard
```

## Requirements

- Rust 1.88+ (2024 edition).
- Linux desktop build: `libfontconfig1-dev libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev`.

## Build and run

```bash
cargo build --release
cargo run                    # GUI
cargo run -- --cli           # CLI
```

Binary: `target/release/guess-game-sonar`. To build a macOS `.app` bundle from an existing binary, run `script/make-macos-app.sh target/release/guess-game-sonar guess-game-sonar-macos.zip` (the release pipeline uses this to package the macOS app).

## Android

Touch-first GPUI frontend in `mobile-rust`, packaged by Gradle in `android/`.

Requires JDK 17, Android SDK 35, Build-Tools 35.0.0, NDK 27.3.13750724, and an ARM64 device or emulator.

Install the SDK packages and tools:

```bash
sdkmanager --licenses
sdkmanager \
  "platform-tools" \
  "platforms;android-35" \
  "build-tools;35.0.0" \
  "ndk;27.3.13750724" \
  "emulator" \
  "system-images;android-35;google_apis;arm64-v8a"

export ANDROID_HOME="$HOME/Android/Sdk"
export ANDROID_SDK_ROOT="$ANDROID_HOME"
export PATH="$PATH:$ANDROID_HOME/platform-tools:$ANDROID_HOME/emulator:$ANDROID_HOME/cmdline-tools/latest/bin"

rustup target add aarch64-linux-android
cargo install cargo-ndk --locked
```

Build, boot an emulator, install, and launch in one step:

```bash
script/run-android-emulator.sh                 # first available AVD, release build
script/run-android-emulator.sh --debug Pixel_10_Pro
script/run-android-emulator.sh --no-build --logs  # reuse running emulator/APK, stream logcat
```

It reuses an already-running emulator, derives the ABI from the device, and picks the AVD from `--avd`/`EMULATOR_AVD` (or the first one). `--debug` builds a debug APK; the default is release.

Build the native library, then install the debug APK:

```bash
(cd mobile-rust && RUST_FONTCONFIG_DLOPEN=on cargo ndk -t arm64-v8a -o ../android/app/src/main/jniLibs --platform 26 build --lib --release)
./android/gradlew -p android :app:installDebug
"$ANDROID_HOME/platform-tools/adb" shell monkey -p com.nicomua.guessgamesonar 1
```

Build and install the release variant:

```bash
(cd mobile-rust && RUST_FONTCONFIG_DLOPEN=on cargo ndk -t arm64-v8a -o ../android/app/src/main/jniLibs --platform 26 build --lib --release)
./android/gradlew -p android :app:assembleRelease
"$ANDROID_HOME/platform-tools/adb" install -r android/app/build/outputs/apk/release/app-release.apk
```

The release APK uses Android's debug signing key. It is not update-compatible across CI runs; configure a private key for distribution. Set `APP_VERSION` to override the Gradle `versionName`.

APKs are written to `android/app/build/outputs/apk/`. The build supports only `arm64-v8a`; x86_64 emulators do not work. GitHub Releases include `guess-game-sonar-android-arm64.apk`.

## iOS

Requires macOS, Xcode 15+, XcodeGen, and iOS 16+ on the target. The Xcode project runs the Rust static-library build as a pre-build step for device and Apple Silicon simulator targets. Intel simulators are not supported.

Set up once:

```bash
brew install xcodegen
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
(cd ios && xcodegen generate --spec project.yml)
```

Build and run in the simulator (one step: generates the project, boots the simulator, builds, installs, launches):

```bash
script/run-ios-sim.sh                 # first available device matching SIMULATOR_DEVICE, default "iPhone 16"
script/run-ios-sim.sh "iPhone 18 Pro"  # or a UDID
script/run-ios-sim.sh --release --logs "iPhone 18 Pro"
```

Equivalent by hand:

```bash
xcodebuild -project ios/GuessGameSonar.xcodeproj \
  -scheme GuessGameSonar \
  -destination 'generic/platform=iOS Simulator' \
  -derivedDataPath ios/build \
  CODE_SIGNING_ALLOWED=NO build
xcrun simctl boot "iPhone 15"   # any available simulator; skip if already booted
# No standalone Simulator.app on Xcode 26+; simctl works headless, or open
# "$(xcode-select -p)/Applications/Simulator.app" where it still exists.
xcrun simctl install booted ios/build/Build/Products/Debug-iphonesimulator/GuessGameSonar.app
xcrun simctl launch booted com.nicomua.guessgamesonar
```

Build for a device (unsigned):

```bash
xcodebuild -project ios/GuessGameSonar.xcodeproj \
  -scheme GuessGameSonar \
  -destination 'generic/platform=iOS' \
  CODE_SIGNING_ALLOWED=NO build
```

To run on a physical iPhone, open `ios/GuessGameSonar.xcodeproj` in Xcode, pick your team under Signing & Capabilities, and run. The project disables signing by default, so enable it there.

Re-run `xcodegen generate` after editing `ios/project.yml`; the generated `.xcodeproj` is derived from it.

Linux can run the mobile tests and cross-check the iOS device target, but cannot package or run the app:

```bash
cargo test --manifest-path mobile-rust/Cargo.toml
cargo check --manifest-path mobile-rust/Cargo.toml \
  --lib --target aarch64-apple-ios
```

GitHub Releases include `guess-game-sonar-ios-simulator.zip` for Apple Silicon simulators. Unzip it, then:

```bash
xcrun simctl install booted GuessGameSonar.app
xcrun simctl launch booted com.nicomua.guessgamesonar
```

Releases also include an unsigned device IPA, which will not install on a simulator. It needs Apple code signing before installing on an iPhone and is not a TestFlight archive. The device IPA build is currently disabled in CI, so releases carry only the simulator zip.

## Testing

```bash
cargo test
cargo test --manifest-path mobile-rust/Cargo.toml
cargo test --manifest-path mobile-rust/Cargo.toml --features test-support
./android/gradlew -p android :app:testDebugUnitTest
```

## Project structure

```
src/
  main.rs            # args; GUI default / --cli dispatch
  lib.rs             # exports cli, game, gui
  game.rs            # game logic + unit tests
  app.rs             # shared frontend state (screens, transitions, stats)
  gui.rs             # GPUI Kit desktop frontend root
  gui/               # per-screen renderers and widgets
  gui_theme.rs       # palette
  cli.rs             # Ratatui frontend
  splash_title.txt   # title art

mobile-rust/
  src/lib.rs         # Android/iOS entry points, fonts, iOS panic guard
  src/mobile_gui.rs  # touch-first mobile frontend root
  src/mobile_gui/    # per-screen renderers and widgets
  src/app.rs         # symlink to ../../src/app.rs
  src/game.rs        # symlink to ../../src/game.rs
  src/gui_theme.rs   # symlink to ../../src/gui_theme.rs
  assets/fonts/      # bundled DejaVu Sans Mono

android/             # Gradle APK host (minSdk 26, target 35)
ios/                 # XcodeGen + UIKit host
packaging/           # AUR/Homebrew templates, Linux .desktop entry, app icons
script/              # installer and local run/package helpers
.github/
  actions/           # setup, build-android, build-ios
  workflows/         # test.yml, release.yml, publish.yml
docs/                # architecture, rules, frontends, platforms, development
```

## Documentation

Deeper notes live in [`docs/`](docs/README.md): [architecture](docs/architecture.md), [game rules](docs/game-rules.md), [frontends](docs/frontends.md), and [platforms, CI and releases](docs/platforms.md).

## Dependencies

- `rand`, `clap`, `crossterm`, `ratatui`
- `gpui-kit` 0.12.0 for desktop
- `mobile-rust`: pinned `gpui-pre`, `gpui-kit`, and `gpui-mobile` versions for the experimental mobile backend
