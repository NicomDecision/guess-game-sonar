# Documentation

| Document                           | Covers                                                      |
| ---------------------------------- | ----------------------------------------------------------- |
| [architecture.md](architecture.md) | Packages, layering, screens, persistence, languages, themes |
| [game-rules.md](game-rules.md)     | Missions, choices, guessing, proximity, custom mode, stats  |
| [frontends.md](frontends.md)       | Desktop, CLI and mobile: screens and keys                   |
| [platforms.md](platforms.md)       | Linux, macOS, Android, iOS, CI, releases                    |
| [PRIVACY.md](PRIVACY.md)           | Privacy policy: data stored locally, no collection          |

## Screenshots and branding

Screenshots, store banners and Google Play listing images live under `media/`,
grouped by locale:

- `media/en/` — English README banner, store banner, desktop/CLI/Android screenshots, and Google Play screenshots.
- `media/uk/` — Ukrainian equivalents of the above.
- `media/{en,uk}/play-pc/` — Google Play Games on PC listing assets: `logo.png` (600×400 transparent, game name), `feature.png` (1920×1080 16:9 cover, no text), and `screenshot-1..4.png` (16:9 captures).
- `media/{en,uk}/screenshots/` — full desktop captures (`menu/play/stats/settings.png`) and their 16:9 crops (`*-16x9.png`).

Locale is encoded by the folder, so filenames keep no locale suffix. `script/make-play-pc.py` writes the Play PC assets into `media/{en,uk}/play-pc/` from the 16:9 captures in `media/{en,uk}/screenshots/`.

The code is the source of truth. If a document disagrees with it, the code wins and the document should be fixed in the same change. Commands, code style and platform rules live in [AGENTS.md](../AGENTS.md) and the [project README](../README.md); these pages explain how the system works.
