# Sky Shield

English · [Українська](README.uk.md)

A radar-themed number-guessing game for desktop, terminal, and mobile. Track targets on a radar, narrow the range with higher/lower feedback, and finish each mission before the shared attempt budget or timer runs out. Play in the desktop GUI, the keyboard-driven terminal UI, or the touch interface on Android and iOS.

## Screenshots

Home, Night Watch, and Settings, captured from the Android build running on an ARM64 emulator.

|                      [Home](docs/screenshots/android-home.png)                      |                         [Gameplay](docs/screenshots/android-gameplay.png)                          |                                  [Settings](docs/screenshots/android-settings.png)                                  |
| :---------------------------------------------------------------------------------: | :------------------------------------------------------------------------------------------------: | :-----------------------------------------------------------------------------------------------------------------: |
| ![Home screen with radar and four mission cards](docs/screenshots/android-home.png) | ![Night Watch with radar, countdown, and 20 number buttons](docs/screenshots/android-gameplay.png) | ![Settings with language, appearance, theme, and independent audio controls](docs/screenshots/android-settings.png) |

## Install and play

Linux (x86_64 and arm64) and macOS (Apple Silicon):

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/NicomUA/neboshchyt/HEAD/script/install.sh)"
```

The installer verifies every download against the release's `SHA256SUMS` and sets up desktop integration: a localized application entry and icon on Linux, and `Sky Shield.app` in `~/Applications` on macOS. It installs `skyshield-game` into `~/.local/bin` (or `--prefix DIR` / `PREFIX`) and adds that directory to your shell profile when needed; restart your shell after the first install. Use `-- --uninstall` to remove the app while keeping settings and stats.

```bash
skyshield-game                 # desktop GUI
skyshield-game --cli           # terminal UI
skyshield-game --level hard    # start Night Watch directly
```

In the interactive CLI, use arrow keys to navigate, Enter to confirm, Esc to go back, and type a number followed by Enter to guess. In the desktop GUI, pick a number button or type a number when the range is small. In Settings, use Left/Right to adjust volume.

### Homebrew (macOS)

The cask is published from the project's tap and installs `Sky Shield.app` (displayed as НЕБОЩИТ in Ukrainian) into `/Applications`, linking `skyshield-game` onto your `PATH`:

```bash
brew tap NicomUA/tap
brew install --cask NicomUA/tap/neboshchyt
```

If you already use `NicomUA/tap`, skip the first command. The build is not signed or notarized; if Gatekeeper blocks the first launch, clear the quarantine flag and retry:

```bash
xattr -dr com.apple.quarantine "/Applications/Sky Shield.app"
```

Update with `brew upgrade --cask neboshchyt` and remove with `brew uninstall --cask neboshchyt`.

## Missions

| Mission     | Flag      | Range | Targets | Shared attempts | Clock     | Number buttons |
| ----------- | --------- | ----- | ------: | --------------: | --------- | -------------: |
| Training    | `easy`    | 1–10  |       1 |       Unlimited | Stopwatch |             10 |
| Patrol      | `medium`  | 1–50  |       3 |              35 | 3:00      |             20 |
| Night Watch | `hard`    | 1–100 |       5 |              25 | 2:00      |             20 |
| Last Line   | `extreme` | 1–250 |      10 |              15 | 1:30      |             20 |

- Candidates are sampled from the original mission range and always include the target. Misses narrow the displayed active range, not the candidate pool; wrong-guess histories reset per target.
- Each valid guess costs one attempt. A repeated incorrect guess against the same target costs one extra attempt in Night Watch and Last Line.
- On a hit the next target starts with the original range; shared attempts and the clock continue across targets.
- The CLI also accepts any typed guess within the original mission range.
- Custom missions let you choose the range, target count (up to 48), shared attempts, target movement, and time limit.
- The mission clock starts on the first active gameplay frame (in the CLI it starts immediately), pauses outside gameplay, and stops on win or loss.

## Settings and data

- Languages: English, Ukrainian, French, Spanish, Polish. By default the game follows the OS locale and falls back to English.
- Appearance: Auto (follow the OS), Dark, or Light, with four theme pairs.
- Separate controls for retrowave background music and sound effects, plus vibration on mobile and reduced motion. Music and effects default to 20% and 70% volume; audio and vibration are enabled by default.
- Desktop settings and mission stats live in `~/.skyshield-game/` or `$XDG_DATA_HOME/skyshield-game/`: `settings.json` and `missions.json`. Existing files are migrated once from the previous `guess-game-sonar` or legacy `guess-game` folder; legacy `stats.json` aggregates are not imported.

The `PATH` line the installer added to your shell profile stays behind; delete the `# Added by the skyshield-game installer` block if you added it only for this app. Settings and stats in `~/.skyshield-game/` (or `$XDG_DATA_HOME/skyshield-game`) are kept; delete that folder to remove them too.

Other ways in: Android goes with `adb uninstall ua.com.nicom.skyshield`, iOS by deleting the app. The new mobile ID makes this a separate app, so existing mobile app data is not migrated automatically.

## Build and run

Use stable Rust (2024 edition). Linux desktop builds need `libfontconfig1-dev`, `libxcb1-dev`, `libxkbcommon-dev`, and `libxkbcommon-x11-dev`.

```bash
cargo run --locked                   # desktop GUI
cargo run --locked -- --cli          # terminal UI
cargo build --locked --release       # target/release/skyshield-game
```

The release binary is `target/release/skyshield-game`. To package a macOS `.app` from an existing binary, run `script/make-macos-app.sh target/release/skyshield-game skyshield-game-macos.zip` (the release pipeline uses this).

## Android

Touch-first GPUI frontend in `crates/skyshield-mobile`, packaged by Gradle in `android/`. The app ID is `ua.com.nicom.skyshield`.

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
script/run-android-emulator.sh --debug
```

The helper builds, installs, and launches the app on an emulator. For a connected ARM64 device:

```bash
(cd crates/skyshield-mobile && RUST_FONTCONFIG_DLOPEN=on cargo ndk -t arm64-v8a -o ../android/app/src/main/jniLibs --platform 26 build --lib --locked)
./android/gradlew -p android :app:installDebug
"$ANDROID_HOME/platform-tools/adb" shell monkey -p ua.com.nicom.skyshield 1
```

Release APKs are debug-signed, so do not rely on them for in-place updates across CI runs. GitHub Releases include `skyshield-game-android-arm64.apk`.

## iOS

Requires macOS, Xcode 15+, XcodeGen, and iOS 16+ on the target. The Xcode project runs the Rust static-library build as a pre-build step for device and Apple Silicon simulator targets. Intel simulators are not supported.

```bash
brew install xcodegen
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
script/run-ios-sim.sh
```

`script/run-ios-sim.sh` builds, installs, and launches on a simulator. Pass a simulator name or UDID (or set `SIMULATOR_DEVICE`); when omitted, it shows a picker, or uses the first available simulator when not interactive. `--release` builds the Release configuration and `--logs` streams the app output. For a physical device, generate the project with `xcodegen generate --spec ios/project.yml`, then configure signing in Xcode. The bundle ID is `ua.com.nicom.skyshield`.

GitHub Releases include `skyshield-game-ios-simulator.zip` for Apple Silicon simulators. Unzip it, then:

```bash
xcrun simctl install booted SkyShield.app
xcrun simctl launch booted ua.com.nicom.skyshield
```

Releases also include an unsigned device IPA, which will not install on a simulator. It needs Apple code signing before installing on an iPhone and is not a TestFlight archive. The device IPA build is currently disabled in CI, so releases carry only the simulator zip.

## Testing

```bash
cargo test
cargo test --manifest-path crates/skyshield-mobile/Cargo.toml
cargo test --manifest-path crates/skyshield-mobile/Cargo.toml --features test-support
./android/gradlew -p android :app:testDebugUnitTest
```

## Repository guide

- [`src/`](src/) — shared mission rules and state, GPUI desktop UI, and Ratatui CLI.
- [`crates/skyshield-mobile/`](crates/skyshield-mobile/) — touch frontend and native Rust entry points. [`android/`](android/) and [`ios/`](ios/) contain the platform hosts.
- [`locales/`](locales/) — translation catalogs. [`assets/neboshchyt/`](assets/neboshchyt/) — pixel art, fonts, and audio.
- [`docs/`](docs/README.md) — architecture, [platforms and releases](docs/platforms.md), and [design handoff](docs/design/DESIGN_HANDOFF.md).
