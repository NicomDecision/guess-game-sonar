# НЕБОЩИТ · Sky Shield

A radar-themed number-guessing game. Track targets, narrow the range with each miss, and finish the mission before the shared attempt budget or timer runs out. Play in the desktop GUI, keyboard-driven terminal UI, or touch interface on Android and iOS.

## Screenshots

Home, Night Watch, and Settings, captured from the Android debug build running on an ARM64 emulator.

|                      [Home](docs/screenshots/android-home.png)                      |                         [Gameplay](docs/screenshots/android-gameplay.png)                          |                                  [Settings](docs/screenshots/android-settings.png)                                  |
| :---------------------------------------------------------------------------------: | :------------------------------------------------------------------------------------------------: | :-----------------------------------------------------------------------------------------------------------------: |
| ![Home screen with radar and four mission cards](docs/screenshots/android-home.png) | ![Night Watch with radar, countdown, and 20 number buttons](docs/screenshots/android-gameplay.png) | ![Settings with language, appearance, theme, and independent audio controls](docs/screenshots/android-settings.png) |

## Install and play

Get desktop builds, the Android APK, or the Apple Silicon iOS simulator build from [GitHub Releases](https://github.com/NicomUA/neboshchyt/releases).

**Linux (x86_64 and arm64) and macOS (Apple Silicon):**

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/NicomUA/neboshchyt/HEAD/script/install.sh)"
```

The installer verifies downloads against the release checksums. Restart your shell if it adds `~/.local/bin` to your `PATH`. Use `-- --prefix DIR` to set a different install location or `-- --uninstall` to remove the application while keeping settings and stats.

**Homebrew (Apple Silicon):**

```bash
brew tap NicomUA/tap
brew trust --cask NicomUA/tap/neboshchyt  # if Homebrew requires explicit trust
brew install --cask NicomUA/tap/neboshchyt
```

The unsigned macOS bundle is still named `Sonar - Guess the Number.app`. If Gatekeeper blocks the cask build, see [macOS packaging notes](docs/platforms.md#desktop).

```bash
guess-game-sonar                     # desktop GUI
guess-game-sonar --cli               # terminal UI
guess-game-sonar --level hard        # start Night Watch directly
```

In the interactive CLI, use arrow keys to navigate, Enter to confirm, Esc to go back, and type a number followed by Enter to guess. In Settings, use Left/Right to adjust audio volume.

## Missions

| Mission     | Flag      | Range | Targets | Shared attempts | Clock     | Number buttons |
| ----------- | --------- | ----- | ------: | --------------: | --------- | -------------: |
| Training    | `easy`    | 1–10  |       1 |       Unlimited | Stopwatch |             10 |
| Patrol      | `medium`  | 1–50  |       3 |              35 | 3:00      |             20 |
| Night Watch | `hard`    | 1–100 |       5 |              25 | 2:00      |             20 |
| Last Line   | `extreme` | 1–250 |      10 |              15 | 1:30      |             20 |

- Candidates are sampled from the original mission range and always include the target. Misses narrow the displayed active range, not the candidate pool. The CLI also accepts typed guesses within the original mission range.
- A repeated incorrect guess against the same target costs two attempts in Night Watch and Last Line. Repeat tracking resets when you hit a target; the attempt budget and timer do not.
- Custom missions let you choose the range, target count, shared attempts, target movement, and time limit.
- Settings offer system or manual language selection (English, Ukrainian, French, Spanish, Polish), appearance and color themes, reduced motion, and separate controls for retrowave background music and sound effects. Music and sound effects are enabled by default, at 20% and 70% volume respectively.
- Desktop settings and mission stats live in `~/.guess-game-sonar/` or `$XDG_DATA_HOME/guess-game-sonar/`. Mission records use `missions.json`; legacy aggregates are not imported.

## Build from source

Use stable Rust. Linux desktop builds need `libfontconfig1-dev`, `libxcb1-dev`, `libxkbcommon-dev`, and `libxkbcommon-x11-dev`.

```bash
cargo run --locked                   # desktop GUI
cargo run --locked -- --cli          # terminal UI
cargo build --locked --release       # target/release/neboshchyt
```

### Android

Install Android SDK 35, Build Tools 35.0.0, NDK 27.3.13750724, platform-tools, and the Android emulator with an ARM64 system image. The Java build targets JDK 17; the Gradle wrapper requests a JDK 25 daemon.

```bash
rustup target add aarch64-linux-android
cargo install cargo-ndk --locked
script/run-android-emulator.sh --debug
```

The helper builds, installs, and launches `ua.com.nicom.neboshchyt`. For a connected ARM64 device:

```bash
(cd mobile-rust && RUST_FONTCONFIG_DLOPEN=on cargo ndk -t arm64-v8a -o ../android/app/src/main/jniLibs --platform 26 build --lib --locked)
./android/gradlew -p android :app:installDebug
adb shell monkey -p ua.com.nicom.neboshchyt 1
```

Release APKs are debug-signed. Do not rely on them for in-place updates across CI runs.

### iOS

Use macOS with Xcode 15+, XcodeGen, and an Apple Silicon simulator or iOS 16+ device.

```bash
brew install xcodegen
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
script/run-ios-sim.sh
```

For a physical device, generate the project with `xcodegen generate --spec ios/project.yml`, then configure signing in Xcode. The bundle ID is `ua.com.nicom.neboshchyt`.

### Tests

```bash
cargo test --locked
cargo test --manifest-path mobile-rust/Cargo.toml --locked --features test-support
./android/gradlew -p android :app:testDebugUnitTest
```

## Repository guide

- [`src/`](src/) — shared mission rules and state, GPUI desktop UI, and Ratatui CLI.
- [`mobile-rust/`](mobile-rust/) — touch frontend and native Rust entry points. [`android/`](android/) and [`ios/`](ios/) contain the platform hosts.
- [`locales/`](locales/) — translation catalogs. [`assets/neboshchyt/`](assets/neboshchyt/) — pixel art, fonts, and audio.
- [`docs/`](docs/README.md) — architecture, [platforms and releases](docs/platforms.md), and [design handoff](docs/design/DESIGN_HANDOFF.md).
