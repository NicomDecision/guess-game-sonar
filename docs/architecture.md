# Architecture

Two packages, no workspace:

| Package                    | Path           | Output                                     |
| -------------------------- | -------------- | ------------------------------------------ |
| `neboshchyt`               | repo root      | binary: desktop GUI and CLI                |
| `guess-game-sonar-android` | `mobile-rust/` | `cdylib` + `staticlib` for Android and iOS |

`mobile-rust/src/{game,app,i18n,settings,gui_theme}.rs` and `mobile-rust/locales` are symlinks into the root crate. Edit the root file; never replace a symlink with a copy. The module map is in the README's project structure.

## Layering

`src/game.rs` owns the rules. `src/app.rs` owns `AppState` and the screen flow and stays platform-agnostic. Frontends render and delegate; no rules in a UI module. The CLI keeps its own screen enum, so `AppState` changes do not reach it.

## Screens and transitions

```mermaid
stateDiagram-v2
  [*] --> Menu
  Menu --> Playing: level or --level
  Menu --> CustomSetup
  CustomSetup --> Playing
  Menu --> Stats
  Menu --> Settings
  Settings --> Menu: back
  Playing --> Playing: new scan
  Playing --> Menu: difficulty / Escape
```

`Screen` is `Menu`, `Playing { level, level_key, state, message }`, `Stats`, `CustomSetup { min, max, max_attempts }`, `Settings`. A round's win and loss stay inside `Playing` as modals.

`AppState.transition` holds the target screen so the UI can animate from the current one; `win_started` starts the fanfare; `settings_return` remembers where settings was opened.

## Persistence

Data directory: `$XDG_DATA_HOME/guess-game-sonar`, else `~/.guess-game-sonar`.

| File            | Content                                                                       |
| --------------- | ----------------------------------------------------------------------------- |
| `settings.json` | language (`null` follows the system), theme pair (`null` uses Abyss / Arctic) |
| `stats.json`    | streaks, per-level played/won/best attempts                                   |

- Only `src/settings.rs` writes them: temp file, then rename.
- An unreadable file is renamed `.json.corrupt` and defaults are used.
- Legacy `~/.guess-game` files move over once.

## Languages

- `en`, `uk`, `fr`, `es`: flat dotted keys in `locales/*.yml`, `%{name}` interpolation.
- Saved language, else OS locale (`sys-locale`, primary subtag), else English.
- A test fails unless all four files have the same key set.
- Persisted ids stay English: `Level::stat_key()`, `"Custom"`, theme ids.

## Themes

Four `ThemePref` pairs reuse the eight palettes in `GuiPalette`. Auto follows the OS appearance; Dark and Light override it independently of the selected pair. Legacy palette ids still load as their corresponding pair. Contrast tests cover both appearances.

## Version badge

`VERSION_LABEL` in `src/app.rs` is `v` plus the compiling crate's version, drawn bottom-right by every frontend. Versions are bumped by `release.yml`, not by hand.
