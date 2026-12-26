---
name: skyshield-conventions
description: >
  Code and UI conventions for the Sky Shield Rust repo. Use when writing,
  reviewing, refactoring, or localizing code here: naming, comments, error
  handling, UI modules, tests.
---

# Sky Shield conventions

Conventions only. Project facts, commands, layout, and platform rules live in `AGENTS.md`; read that first. Where this file is silent, copy the nearest file.

## Rust

- Prefer small focused functions and `match` over chained conditionals for enum dispatch.
- Idioms already in use: `let ... else`, `if let` chains, `Option::is_some_and`, `saturating_*`, `abs_diff`, `is_multiple_of`.
- Localization helpers return owned `String`: `t!("key").to_string()`, `t!("key", name = value).to_string()`.
- Errors are non-fatal by default: `let _ = ...`, `.ok().and_then(...).unwrap_or_default()`. `expect("...")` only for true invariants, with a short lowercase message.
- Persisted JSON uses the shared writer, which serializes to a per-process temporary file and renames it into place; this applies to settings, mission statistics, and achievements.
- Derive order follows the file being edited; usual set `Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize`, plus `Default` where needed.
- Serde: persisted ids never change. Add `#[serde(rename = "...")]` when the Rust name moves (see `ThemePref`).
- `use` groups are per file: `std` separate where the file already does it; GUI files take crate state/types first, then external crates, then `super::*` in submodules.

## Naming

- `UpperCamelCase` types and variants, `snake_case` functions/locals/fields, `SCREAMING_SNAKE_CASE` constants.
- Frontend structs: `SkyShieldApp` (desktop) and `MobileSkyShield` (mobile); each holds an `AppState`.
- Render helpers called from the parent module are `pub(super)`; the rest stay private.
- Domain words: secret, guess, attempts, mission, target, phase, outcome, feedback. Do not restore removed hints.

## Comments

- Sparse and short. Explain intent, constraints, or tradeoffs the code cannot show; never narrate what the line does.
- They commonly mark: layout metric coupling (ring size, title-bar height), platform workarounds, persistence stability, animation timing.
- `///` only on public API where behaviour or a side effect matters (`AppState::load`, `GuiPalette::for_theme`). Not on obvious getters.
- Never delete or shorten an existing comment unless the code it describes is gone.

## UI

- Frontends render and delegate; transitions and persistence go through `AppState`. No desktop-only or mobile-only logic in `app.rs`.
- Home <-> Gameplay keeps the restored base-version 600 ms radar morph (`MORPH_DURATION`): logo radar slot to gameplay radar slot, rings/crosshair/sweep travel, content fades out over the first 60% and in over the last 40%, mirrored in reverse. Do not replace it with a plain fade or add a second radar engine.
- Morph endpoints come from shared geometry (`menu_logo_slot`, `playing_radar_slot`, `PLAY_MODE_ROW_HEIGHT`); keep them coupled to the rendered layout. Regular screen fades stay 190 ms and panel pushes 170 ms.
- Colours come from `GuiPalette`. Raw hex is allowed only for text drawn on an accent fill (win, loss, quit buttons).
- Typography: registered Neboshchyt Pixel for headings and statuses; a legible shared number/body face for controls. Follow the design handoff and logical layout tokens, not legacy Sonar sizing.
- Layout metrics shared between animation and render live in one constant, with a comment on why they must match.
- Check `cx.reduce_motion()` before animating.
- Desktop and mobile may render separate trees for platform compatibility, but must use shared visual tokens and identical hierarchy; share compatible components where possible. Verify screenshots, not only compile success.

## Localization

- Keys are flat dotted names, grouped by prefix: `common`, `menu`, `nav`, `level`, `proximity`, `play`, `stats`, `custom`, `numberline`, `candidates`, `win`, `loss`, `quit`, `settings`, `cli`, `mission`, `tutorial`, and `achievements`. Hint strings use the nested `play.hint` and `play.hint_button` keys. Add keys to the group matching their screen or feature.
- Interpolation is `%{name}`.

## Tests

- Keep short unit test modules inline at the bottom of the file. Move longer suites to the module’s `tests.rs` and declare them with `#[cfg(test)] mod tests;`.
- Names are full snake_case sentences: `worst_guess_does_not_count_twice`, `every_theme_is_readable`.
- Test behaviour through the public API. Use `unreachable!()` for impossible enum branches in tests.
- Temp paths: `std::env::temp_dir().join(format!("skyshield-game-<what>-{}", std::process::id()))`, cleaned up with `let _ = std::fs::remove_dir_all(...)`.
- Never call `AppState::load` in a test: it reads and writes the real user directories. Build state with explicit paths.
- Theme tests assert contrast >= 4.5; localization tests assert key parity across locales.
