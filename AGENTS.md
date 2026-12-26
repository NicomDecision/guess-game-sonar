# AGENTS.md

Guidance for AI agents. Existing code is the source of truth for current behavior, not visual acceptance. For UI, the approved НЕБОЩИТ design handoff supersedes old Sonar appearance.

**If you get stuck, always ask the user. Do not guess or silently pick a direction.**

Always use `rg` (ripgrep) for searching files, if available.

## Skills

Read and follow the matching `.agents/skills/<name>/SKILL.md` before touching code. Use the skill tool to load it.

- `skyshield-conventions` — code and UI conventions for writing, reviewing, refactoring, or localizing code: naming, comments, error handling, UI modules, localization, tests.

## Subagents

Use subagents for independent work with non-overlapping write scopes: research, test or build investigations, isolated modules, and platform-specific files. Prefer parallel subagents when tasks have disjoint files.

Do not run parallel agents on the same files, worktree, or git index; shared files such as `crates/skyshield-core/src/app.rs` overlap by definition. Keep one agent responsible for staging and commits, and never reset, amend, or commit work produced by another agent without coordination.

## Project

Sky Shield (`NicomUA/neboshchyt`) is a radar-themed number-guessing game with one core and three frontends:

- **Desktop GUI** (GPUI Kit) — default.
- **CLI** (Ratatui + crossterm) — `--cli`.
- **Mobile touch UI** — `crates/skyshield-mobile/`, hosted by Android and iOS.

Mission presets are defined in crates/skyshield-core/src/game/mission.rs and covered by preset tests. Easy: 1–10 / 1 target / unlimited / no time limit; Medium: 1–50 / 3 targets / 24 shared attempts / 180 s; Hard: 1–100 / 5 targets / 15 attempts / 120 s; Extreme: 1–250 / 10 targets / 20 attempts / 90 s. Preserve these unless specifically requested to rebalance. Custom capacity: 48.

GUI and mobile show a fixed 10 choices per turn for Easy, 20 for Medium/Hard/Extreme, and for custom missions 10 or 20 when the range spans at least 50, sampled from the original mission range; the secret is always included. Wrong guesses reshuffle the same count instead of narrowing forever. A repeated wrong guess costs an extra attempt on Hard and Extreme. History resets per target. The active-range indicator does not filter choices. The CLI accepts any typed number in range. Preserve existing legacy CLI interface and interactive mission mode.

There is no Mission Intro screen, phase or timer. Selecting a mission enters Playing immediately; the mission clock starts after the first rendered active gameplay frame. Splash appears only on app cold start. Regular screen transitions last 190 ms (fades) or 170 ms (panels); the restored Home ↔ Gameplay radar morph lasts 600 ms. Transitions must not block interaction.

Rust 2024 edition.

## Crates

One Cargo workspace (single `Cargo.lock`) with `[workspace.package]` holding the shared `version` and `edition = "2024"`:

- `crates/skyshield-core` — pure game logic (`game/`, `app/`, `settings/`, `audio/`). No `gpui`/`gpui-kit`/`ratatui`/`crossterm` deps.
- `crates/skyshield-locales` — localization: `Lang`, `apply`, the `t!` re-export, and `locales/*.yml`. Owns the one `rust_i18n::i18n!` call.
- `crates/skyshield-components` — shared GPUI components (`gui_theme`, `mission_assets`, `volume`) reused by desktop and mobile.
- `crates/skyshield-cli` — terminal UI (`ratatui` + `crossterm`), depends only on core + locales.
- `crates/skyshield-desktop` — thin binary `skyshield-game` (GPUI window + `--cli` flag).
- `crates/skyshield-mobile` — Android/iOS entry points + `mobile_gui/`, `haptics`, `safe_area`; no symlinks.

Downstream crates that use `t!` call `rust_i18n::i18n!("", backend = skyshield_locales::shared_backend())` so the YAML compiles once, in `skyshield-locales`.

## Layout

```
crates/skyshield-core/       game, app, settings, audio (pure logic)
crates/skyshield-locales/    i18n + locales/*.yml
crates/skyshield-components/ gui_theme, mission_assets, volume (shared GPUI)
crates/skyshield-cli/        terminal UI
crates/skyshield-desktop/    desktop GUI (main.rs, gui/)
crates/skyshield-mobile/     Android/iOS entry points + mobile_gui/
android/ ios/                platform hosts
packaging/ script/           desktop packaging and helper scripts
```

## Commands

```bash
cargo build --workspace
cargo run -p skyshield-desktop                    # desktop GUI
cargo run -p skyshield-desktop -- --cli
cargo run -p skyshield-desktop -- --level hard    # easy | medium | hard | extreme

cargo test --workspace
cargo test -p skyshield-game-android --features test-support

cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check

# Android (arm64 only): compile check without packaging
(cd crates/skyshield-mobile && RUST_FONTCONFIG_DLOPEN=on cargo ndk -t arm64-v8a --platform 26 check --lib --locked)

# Android APK (use --profile android-release: it keeps Rust debug symbols, which
# AGP strips from the shipped .so and bundles into release AABs for Google Play)
(cd crates/skyshield-mobile && RUST_FONTCONFIG_DLOPEN=on cargo ndk -t arm64-v8a -o ../../android/app/src/main/jniLibs --platform 26 build --lib --profile android-release)
./android/gradlew -p android :app:assembleDebug

# iOS (macOS)
(cd ios && xcodegen generate --spec project.yml)
xcodebuild -project ios/SkyShield.xcodeproj -scheme SkyShield -destination 'generic/platform=iOS' CODE_SIGNING_ALLOWED=NO build
```

## Style

- Read and follow the [UI style guide](.agents/UI_STYLE_GUIDE.md) when changing or reviewing desktop or mobile UI. It is the authoritative visual contract for all eight GUI states. Read docs/design/DESIGN_HANDOFF.md, inspect docs/design/final/*.png, and use assets/neboshchyt/theme/layout_tokens.json. CLI has its own terminal presentation.
- 2-space indent (`rustfmt.toml`); run `cargo fmt`. Clippy must stay clean in all crates.
- Game rules live in `crates/skyshield-core/src/game.rs`; frontends render and delegate to `AppState`. Never reimplement rules in a UI.
- Shared state in `crates/skyshield-core/src/app.rs` stays platform-agnostic.
- Comments short and sparse: explain intent, constraints, or tradeoffs only.
- Prefer existing patterns and idioms; no new dependencies without need.
- Keep short unit test modules inline at the bottom of the file. Move longer suites to `<module>/tests.rs` (or `src/tests.rs` for a crate root). Use behavioral snake_case names.

## Localization and settings

- Languages: `en`, `uk`, `fr`, `es`, `pl`. Flat dotted keys in `locales/*.yml`; keep all five key sets identical (enforced by a test).
- OS locale via `sys-locale`; unknown locales fall back to English. `rust_i18n` fallback is also `en`.
- Persisted keys stay canonical English (`Level::stat_key()`, `"Custom"`); localize display only.
- Prefer `Label: N` phrasing over inflected sentences so Ukrainian plurals need no special handling.
- Settings and new mission statistics (missions.json, separate from old stats.json; do not import historical aggregates) live in `~/.skyshield-game/` (`$XDG_DATA_HOME` respected); legacy `~/.guess-game/` is migrated once. `language: null` follows the OS locale; `theme: null` uses Abyss / Arctic. Appearance defaults to Auto (follow the OS); Dark and Light are optional overrides.
- All frontends retain their existing settings capabilities; GUI shares the same design. Audio must degrade gracefully on unavailable platforms.
- In-app UI text goes through `rust_i18n` keys; no hardcoded strings.
- OS launcher and package display names use **НЕБОЩИТ** in Ukrainian and **Sky Shield** by default. Keep these localized labels separate from executable names, bundle paths, and app IDs.

## Platform notes

- `gpui-kit` is pinned to a git revision shared with the mobile crate. Moving one pin means moving both.
- Do not remove the dead-code allowance for non-mobile host builds in `crates/skyshield-mobile/src/lib.rs`; the mobile UI modules must compile on Linux.
- Android: JDK 17, minSdk 26, compile/target SDK 36, NDK 27.3.13750724, `arm64-v8a` only, `RUST_FONTCONFIG_DLOPEN=on` for the native build. Gradle 9.6.0 wrapper; its daemon criteria request JDK 25 while CI installs JDK 17.
- Android back gesture requires a second back swipe within 2 seconds to exit (API 33+).
- Release APKs are debug-signed; no keystore exists in the repo or CI. Do not claim update-safe releases.
- iOS requires macOS + Xcode 15+. XcodeGen uses `SkyShield` for the project, scheme, and product (`SkyShield.app`). `os-logging` is only enabled for real Apple builds.
- Preserve mobile app/bundle ID `ua.com.nicom.skyshield`, Android namespace `ua.com.nicom.skyshield`, Linux desktop ID `ua.com.nicom.skyshield`, and macOS desktop ID `ua.com.nicom.skyshield`. Do not change package IDs or native release metadata without an explicit request.
- The in-app version comes from `CARGO_PKG_VERSION` in the Rust crate built for that platform, not from Android or iOS bundle metadata.

## Releases and packaging

- GitHub releases are published to `NicomUA/neboshchyt`. Platform asset filenames use `skyshield-game-*`; keep the workflow, `SHA256SUMS` lookup keys, installers, and package download URLs in sync when renaming assets.
- The macOS ZIP contains `Sky Shield.app` with `Contents/MacOS/skyshield-game`. Keep `script/make-macos-app.sh`, `script/install.sh`, and `packaging/homebrew/neboshchyt.cask.rb` aligned. The bundle filename does not change with locale.
- `publish.yml` publishes the `neboshchyt` cask to `NicomUA/homebrew-tap`. `HOMEBREW_TAP_TOKEN` must have write access to that repository. Install with `brew install --cask NicomUA/tap/neboshchyt`.
- `release.yml` derives the next patch version from `[workspace.package]` in the root `Cargo.toml`, bumps the single `Cargo.lock`, then builds, tags, and publishes. Do not bump versions by hand on `main`.
- `test.yml` runs desktop and mobile tests plus the iOS cross-check on PRs. Host tests with `test-support` exercise headless mobile UI; they do not replace native platform builds or device checks.
