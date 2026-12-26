# Sky Shield frontends

One rule set, three frontends. Rules come from `src/game.rs` and `src/game/mission.rs`; each frontend draws and forwards input.

| Frontend     | Entry                | Shares                                                                                                                                |
| ------------ | -------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| Desktop GUI  | `cargo run`          | `AppState`, `MissionState`, `GuiPalette`, audio, locales, reusable GPUI compositions and helpers from `skyshield_components::screens` |
| Terminal CLI | `cargo run -- --cli` | `MissionState`, `MissionStats`, `Settings`, `CustomField`, locales; own screens                                                       |
| Mobile UI    | Android / iOS host   | reusable GPUI compositions and helpers from `skyshield_components::screens`; platform-specific frontend code                          |

## Desktop GUI (`src/gui.rs`, `src/gui/`)

466×912 window (minimum 320×480) with a title bar showing the localized app name and a settings action outside Splash/Menu. Screens: Splash, Home (radar logo, skyline, four mission cards, Custom Mission / Stats), Playing (back/title/targets header, responsive radar, attempt meter and clock, active-range/history card, 5-column number grid), win/loss modal, Stats, Custom Setup, Settings.

| Where                     | Keys                                                                                                                                               |
| ------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| Splash                    | No gameplay keys                                                                                                                                   |
| Home                      | `1`–`4` start Training/Patrol/Night Watch/Last Line, `↑`/`k`, `↓`/`j`, `Enter`                                                                     |
| Playing                   | `r` new scan, arrows move the candidate selection, `Enter` guesses the selected candidate, digits when the range is at most 10, `Esc` back to Home |
| Finished round            | `Enter` activates the selected modal button, `y`/`r` new scan, `n` quit, `Tab`/`Shift-Tab` switch buttons                                          |
| Custom / Stats / Settings | Pointer and control focus; `Esc` back to Home (Settings returns to its opener)                                                                     |
| Anywhere                  | `Esc` on Home opens quit confirmation; `Cmd-Q` / `Ctrl-Q` opens quit confirmation                                                                  |

Desktop and mobile keep platform-specific outer layouts and wrappers, while reusing compatible inner GPUI compositions and helpers. `screens` provides gameplay, panels, result and stats compositions/helpers, plus the `settings::custom_config` helper; it does not provide a shared Settings screen renderer.

Animations check `cx.reduce_motion()` and the saved Reduce motion setting. Home ↔ Gameplay uses the restored 600 ms radar morph; regular transitions are 190 ms fades / 170 ms panel pushes. Theme follows the OS unless Auto is overridden.

## CLI (`src/cli.rs`)

Interactive terminal UI requiring a TTY; non-TTY exits with `NotConnected`. Typed numbers: any number in the mission range, plus the offered choice list. Own `Screen` enum: `Splash { selected }`, `Mission(Box<Mission>)`, `Stats`, `CustomSetup`, `Settings { selected }`.

| Screen             | Keys                                                                           |
| ------------------ | ------------------------------------------------------------------------------ |
| Splash             | `↑`/`k`, `↓`/`j`, `Enter` choose mission, Custom, Stats or Settings            |
| Playing            | Digits, `Backspace`, `Enter` submit                                            |
| Won                | `y`/`Enter` replay same mission, `n` quit                                      |
| Lost               | `y`/`Enter` replay same mission, `n` back to Splash                            |
| Stats              | `r` resets mission stats                                                       |
| Custom setup       | `↑`/`↓` or `j`/`k` field, `←`/`→` or `h`/`l` adjust, `Enter` start, `Esc` back |
| Settings           | `↑`/`↓` or `j`/`k`, `Enter` toggle/apply, `←`/`→` volume, `Esc` back           |
| Mission and Splash | `Esc` asks to quit                                                             |

Bad input costs no attempt. CLI settings cover language, sound-effects/ambient toggles and volume; colours come from the terminal and the mission uses the shared rules. There is no hint.

## Mobile (`crates/skyshield-mobile/src/mobile_gui.rs`, `mobile_gui/`)

- Same screens and hierarchy as desktop; guesses are taps on the candidate grid, with the same 10/20 choice counts.
- Header back button returns from Playing, Stats, Custom Setup and Settings; safe areas keep content clear of the status bar and bottom gesture area.
- Android system back closes open pickers, the stats-reset confirmation and tutorial offer, or returns from secondary screens. Home and gameplay (including tutorial and result overlays) require a second back press within two seconds to exit.
- Android supplies haptics where available; audio and haptics degrade to no-ops on unsupported hosts.
- iOS forwards dark mode and reduce motion from Swift.
