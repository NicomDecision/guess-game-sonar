---
name: guess-game-style
description: Style and code conventions for the guess-game-sonar Rust repo (desktop GPUI, Ratatui CLI, mobile GPUI). Use when writing, reviewing, refactoring, or localizing code in this project, or when deciding naming, comments, tests, error handling, and UI module structure.
---

# guess-game-sonar style

Derived from the codebase. Follow existing files; this skill records the patterns they already use. `AGENTS.md` describes the repo, but some facts drifted — trust the code and the "Current code facts" section below.

## Hard rules

- Rust 2024 edition, current stable. Two independent crates, not a workspace: root `Cargo.toml` and `mobile-rust/Cargo.toml`. Run cargo in the crate directory or pass `--manifest-path`.
- 2-space indentation (`rustfmt.toml`: `tab_spaces = 2`). Run `cargo fmt --all` before finishing.
- `cargo clippy --all-targets -- -D warnings` must stay clean in both crates.
- Keep `mobile-rust/src/{game,app,gui_theme,i18n,settings}.rs` and `mobile-rust/locales` as symlinks into root. Edit root files only.
- Game rules live in `src/game.rs`. Never reimplement rules in a frontend; call `GameState` / `AppState`.

## Current code facts (code wins over stale docs)

- Levels: `Easy` 1–10 unlimited, `Medium` 1–50 (10 tries), `Hard` 1–100 (10 tries), `Extreme` 1–250 (5 tries). `Level::ALL` has 4 variants.
- Button count: ranges wider than 10 show 10 choices; when `max - min >= 50` show 20. Secret always included; wrong guesses excluded.
- Languages: `en`, `uk`, `fr`, `es`. Same key set in all four `locales/*.yml`; parity test in `src/i18n.rs`.
- Themes: `Abyss` (dark), `Arctic` (light), `Magma`, `Solstice`, `Voltaic`, `Cypress`, `Blossom`. Persisted ids stay lowercase (`dark`, `light`, `magma`, …); display names come from locales.
- Settings/stat files live in `~/.guess-game-sonar/` (or `$XDG_DATA_HOME`); legacy `~/.guess-game/` is migrated once.
- Desktop identity: `com.nicomua.guessgamesonar`, title `Sonar: Guess the Number`.

## Rust style

- Prefer small, focused functions and `match` over chained conditionals for enum dispatch.
- Use modern idioms already present: `let ... else`, `if let` chains, `Option::is_some_and`, `saturating_*`, `abs_diff`, `is_multiple_of`.
- Return owned `String` from localization helpers; call `t!("key").to_string()` or `t!("key", name = value).to_string()`.
- Error handling is non-fatal by default: `let _ = std::fs::write(...)`, `.ok().and_then(...).unwrap_or_default()`. Reserve `expect("...")` for true invariants, with a short lowercase message.
- Avoid new dependencies unless the task justifies them. Respect the pinned `gpui-kit` git rev; moving it means moving the mobile crate too.
- Derive order follows the file you are editing; common set: `Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize` plus `Default` where needed.
- Serde: persisted keys are stable and canonical English. Use `#[serde(rename = "...")]` when a Rust name changes but the saved id must not (see `ThemePref`).
- `use` grouping is per-file, not enforced by rustfmt. Match the nearest file: game/settings group `std` separately; GUI files import crate state/types first, then external crates, then `super::*` in submodules.

## Naming

- Types and enum variants: `UpperCamelCase`; functions, locals, fields: `snake_case`; constants: `SCREAMING_SNAKE_CASE`.
- Level/stat keys stay canonical English: `Level::stat_key()`, `"Custom"` level key, `PlayerStats.by_level` keys. Localize only for display.
- UI modules use `pub(super)` for render helpers called from the parent and private helpers otherwise.
- Frontend structs: desktop `GuessGameSonarApp`, mobile `MobileGuessGameSonar`; both hold an `AppState`.
- Use domain vocabulary consistently: target/secret, echo, proximity (ready/cold/warm/hot/win), sector, scan, signal.

## Comments

- Sparse and short. Explain intent, constraints, or tradeoffs that the code cannot show; do not narrate what the line does.
- Comments commonly mark: layout metric coupling (ring size, title-bar height), platform workarounds (`cfg(target_os = ...)`), persistence stability, and animation timing assumptions.
- Doc comments (`///`) are used on public API where behavior or a side effect matters, e.g. `AppState::load`, `GuiPalette::for_theme`. Not required for obvious getters.
- Never delete or shorten existing comments unless the code they describe is removed.

## UI conventions

- Frontends are thin: render and input handling live in `src/gui/` or `mobile-rust/src/mobile_gui/`; state transitions and persistence go through `AppState`.
- Shared state and transitions are platform-agnostic in `src/app.rs`. Do not add desktop-only or mobile-only logic there.
- Colors come from `GuiPalette`; do not hardcode hex values in render code. Use `with_alpha`, `accent_soft`, `border_subtle`, `border_strong`.
- Typography uses the module `MONO_FONT` constant and GPUI sizing helpers (`px`, `text_xs`, `text_lg`).
- Reuse constants for layout metrics shared between animation and render paths; comment why they must stay in sync.
- Respect `cx.reduce_motion()` before animating.
- Mobile builds: keep `#![allow(dead_code)]` behavior for non-mobile host builds in `mobile-rust/src/lib.rs`; do not remove the guard.
- Desktop and mobile render their own tree; share logic, not widgets.

## Localization

- Every user-visible string goes through `rust_i18n` keys in `locales/*.yml`; no hardcoded UI text.
- Keys are flat dotted names (`play.start_hard`, `cli.stats_row`) grouped by prefix: `common`, `menu`, `level`, `proximity`, `hint`, `play`, `stats`, `custom`, `numberline`, `candidates`, `win`, `loss`, `quit`, `settings`, `cli`.
- When adding a key, add it to `en.yml`, `uk.yml`, `fr.yml`, and `es.yml` in the same change. Interpolation uses `%{name}`.
- Prefer `Label: N` phrasing over inflected sentences; keeps Ukrainian plural handling simple.
- Persisted keys are never translated.

## Tests

- Unit tests live at the bottom of the file in `#[cfg(test)] mod tests { use super::*; ... }`.
- Test names are full snake_case behavior sentences: `worst_guess_does_not_count_twice`, `every_theme_is_readable`, `locale_codes_resolve_with_english_fallback`.
- Test behavior through public API where possible. Use `unreachable!()` for impossible enum branches in tests, with a clear message only if non-obvious.
- Temp files: `std::env::temp_dir().join(format!("guess-game-sonar-<what>-{}", std::process::id()))`, then clean up with `let _ = std::fs::remove_dir_all(...)`.
- Theme tests assert WCAG contrast >= 4.5. Localization tests assert key parity across all locales.
- Run `cargo test` and `cargo test --manifest-path mobile-rust/Cargo.toml` after touching game logic or shared state.

## Commands

```bash
cargo build
cargo run                 # desktop GUI
cargo run -- --cli
cargo run -- --level hard # easy | medium | hard | extreme
cargo test
cargo test --manifest-path mobile-rust/Cargo.toml
cargo clippy --all-targets -- -D warnings
cargo clippy --manifest-path mobile-rust/Cargo.toml --all-targets -- -D warnings
cargo fmt --all
```
