# Sky Shield architecture

Two packages, no workspace:

| Package                  | Path           | Output                                      |
| ------------------------ | -------------- | ------------------------------------------- |
| `skyshield-game`         | repo root      | `skyshield-game` binary (desktop GUI + CLI) |
| `skyshield-game-android` | `crates/skyshield-mobile/` | `cdylib` + `staticlib` for Android and iOS  |

`crates/skyshield-mobile/src/{game,app,audio,gui_theme,i18n,settings}.rs` and the `game`, `app`, `audio`, `gui_theme` directories are symlinks into the root crate, as is `crates/skyshield-mobile/locales`. Edit the root files; never replace a symlink with a copy.

## Layering

`src/game.rs` owns the round rules; `src/game/mission.rs` owns missions, shared attempt/timer budgets, movement, target damage and `MissionStats`. `src/app.rs` owns `AppState`, screen flow, settings and audio availability, and stays platform-agnostic. Frontends render and delegate; no rules in a UI module. The CLI keeps its own `Screen` enum and `Mission` wrapper, but runs the shared `MissionState` and `CustomField` stepping. `src/main.rs` selects GUI or `--cli`; `crates/skyshield-mobile/src/lib.rs` holds Android/iOS entry points.

## Flow

```mermaid
stateDiagram-v2
  [*] --> Splash
  Splash --> Menu
  Menu --> Playing: level or --level
  Menu --> CustomSetup
  CustomSetup --> Playing
  Menu --> Stats
  Menu --> Settings
  Settings --> Menu: back
  Playing --> Playing: new scan
  Playing --> Menu: back or Esc
  Stats --> Menu: back
  CustomSetup --> Menu: back
```

`Screen` is `Splash`, `Menu { selected }`, `Playing`, `Stats`, `CustomSetup(MissionConfig)`, `Settings`. A mission result stays inside `Playing` as a win/loss modal; `Phase` is `Playing`, `HitFeedback` or `Finished(Outcome)`.

`AppState.transition` keeps the target screen so the UI animates from the current one. Regular transitions use 190 ms fades or 170 ms panel pushes; Home ↔ Gameplay uses the restored 600 ms radar morph (`MORPH_DURATION`), where the logo radar moves and scales into the gameplay ring while content fades out over the first 60% and in over the last 40%. Splash holds for at least 700 ms after the first rendered frame (`SPLASH_DURATION`) and uses its own 1000 ms logo-flight/reveal transition. Reduced motion skips animations and transitions. `settings_return` remembers where Settings was opened.

There is no Mission Intro screen, phase or timer. A mission clock starts after the first rendered active gameplay frame, pauses outside Playing/background, and ends on win, exhaustion, timeout or abandonment.

## Persistence

Data directory: `$XDG_DATA_HOME/skyshield-game`, else `~/.skyshield-game`.

| File            | Content                                                                                                                                                                               |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `settings.json` | language (`null` follows the system), theme pair (`null` uses Abyss / Arctic), appearance (`auto`/`dark`/`light`), audio and vibration toggles, music/effects volumes, reduced motion |
| `missions.json` | `MissionStats`: one record per completed mission id with level key, hits, targets, attempts and outcome                                                                               |

- `src/settings.rs` and `MissionStats` save through a per-process temp file, then rename.
- An unreadable file is renamed `*.json.corrupt` and defaults are used.
- Missing files are migrated once from the previous `guess-game-sonar` and legacy `guess-game` data directories. Old `stats.json` aggregates are not imported.

## Localization, themes, version

- `en`, `uk`, `fr`, `es`, `pl`: flat dotted keys in `locales/*.yml`, `%{name}` interpolation.
- Saved language, else OS locale (`sys-locale`, primary subtag), else English.
- A test fails unless all five files have the same key set.
- Persisted ids stay canonical English: `Level::stat_key()`, `"Custom"`, theme ids.

Four `ThemePref` pairs reuse the eight palettes in `GuiPalette`: Abyss/Arctic, Magma/Solstice, Voltaic/Blossom, Cypress/Glacier. Auto follows the OS appearance; Dark and Light override it independently of the selected pair. Legacy palette ids still load as their corresponding pair. Contrast tests cover both appearances.

## Version badge

`VERSION_LABEL` in `src/app.rs` is `v` plus the compiling crate's version, drawn bottom-right by every frontend. Versions are bumped by `release.yml`, not by hand.
