# Frontends

One rule set, three frontends. Rules come from `src/game.rs`; each frontend draws and forwards input.

| Frontend | Entry | Shares |
| --- | --- | --- |
| Desktop GUI | `cargo run` | `AppState`, `GameState`, `GuiPalette`, locales |
| Terminal CLI | `cargo run -- --cli` | `GameState`, `PlayerStats`, `Settings`, locales; own screens |
| Mobile UI | Android / iOS host | the desktop code, through the symlinked modules |

## Desktop GUI (`src/gui.rs`, `src/gui/`)

480×750 window with a custom title bar: `SONAR` wordmark, difficulty pill, settings gear. Screens: menu, playing (radar ring tinted by proximity, choice chips, number line, hint), win/loss modal, stats, custom setup, settings.

| Where | Keys |
| --- | --- |
| Menu | `1`–`4` start a level, `↑`/`k`, `↓`/`j`, `Enter` |
| Playing | `h` hint, `r` new scan, `Esc` back to the menu, digits when the range has at most 10 numbers |
| Finished round | `y`/`r` new scan, `n` quit, `Enter` on the selected button, `Tab` switches buttons |
| Anywhere | `Esc` quits (from Playing it goes back first), `Cmd-Q` / `Ctrl-Q` |

Animations check `cx.reduce_motion()`. The theme follows the OS until pinned.

## CLI (`src/cli.rs`)

Typed numbers, any number in range, no choice list. Own screen enum: `Splash`, `Playing`, `Won`, `Lost`, `Stats`, `CustomSetup`, `Settings`.

| Screen | Keys |
| --- | --- |
| Splash | `↑`/`k`, `↓`/`j`, `Enter` |
| Playing | digits, `Backspace`, `Enter`, `h` hint |
| Won | `y`/`Enter` menu, `n` exit |
| Lost | `y`/`Enter` restart, `n` menu |
| Stats | `r` resets stats |
| Custom setup | `↑`/`↓` field, `←`/`→` adjust, `Enter` start |
| Settings | `↑`/`↓`, `Enter` apply |
| Stats, custom, settings | `Esc` back |
| Splash, playing | `Esc` asks to quit |

Bad input costs no try. Settings cover the language only; colours come from the terminal.

## Mobile (`mobile-rust/src/mobile_gui.rs`, `mobile_gui/`)

- Same screens as desktop; a guess is always a tap on a chip, no keyboard.
- Difficulty and settings pills on top, hint pill with the controls.
- Keeps clear of the status bar and the bottom gesture area.
- iOS forwards dark mode and reduce motion from Swift.
