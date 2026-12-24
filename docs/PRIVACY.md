# Sky Shield — Privacy Policy

**Last updated:** 2026-12-24

Sky Shield (Ukrainian: **НЕБОЩИТ**) is a radar-themed number-guessing game
developed by NicomDecision. This policy explains what data the game handles on
desktop, terminal (CLI), Android, and iOS.

In short: **Sky Shield does not collect, transmit, sell, or share any personal
data.** The game works entirely on your device.

## Data we collect

**None.** The game has no accounts, no analytics, no telemetry, no advertising
SDK, and no crash reporting. It does not ask for your name, email address,
location, contacts, or any other personal information.

## Data stored on your device

To remember your preferences and progress, the game writes two small local
files:

- `settings.json` — language, appearance and theme, audio and vibration
  toggles, ambient track and volume, reduced-motion preference.
- `missions.json` — per-mission results and aggregate statistics (missions
  played, wins and losses, attempts, best results).

Where they live:

- **Desktop / CLI (Linux, macOS):** `~/.skyshield-game/`, or
  `$XDG_DATA_HOME/skyshield-game/` if `XDG_DATA_HOME` is set. On first launch
  after an upgrade, files from the earlier `guess-game-sonar` or `guess-game`
  directories are moved here once.
- **Android / iOS:** the app's private data directory inside the app sandbox.
  Other apps cannot read it.

These files never leave your device and are never uploaded. You can delete
them at any time to reset the game:

```bash
rm -rf ~/.skyshield-game          # desktop / CLI
adb uninstall ua.com.nicom.skyshield   # Android
```

On iOS, deleting the app removes its data.

## Network access

The game itself makes no network requests. It contains no analytics or
updates-over-the-network code.

Some screens show optional links (developer site, Ukrainian support
fundraisers, a YouTube channel, and a bug-report form). These open in your
system browser **only when you tap them**. Once opened, the destination site's
own privacy policy applies; the game sends nothing along with the link.

Installing or updating the game (the install script, Homebrew, GitHub Releases,
Google Play, or the App Store) is handled by those services under their own
policies.

## Permissions

- **Android:** the app requests only `VIBRATE`, used for optional haptic
  feedback when vibration is enabled in settings.
- **iOS:** no special permissions are requested.
- **Desktop / CLI:** no special permissions are requested.

## Children's privacy

The game does not collect data from anyone, including children under 13, so it
does not knowingly collect personal information from children.

## Third-party services

The game uses no third-party analytics, advertising, or tracking services. The
only third parties involved are the app stores and download hosts that deliver
the game, and the websites behind the optional links listed above.

## Changes to this policy

If this policy changes, the updated version will appear in the project
repository with a new "Last updated" date.

## Contact

Questions about privacy: open an issue at
[NicomUA/neboshchyt](https://github.com/NicomUA/neboshchyt/issues), use the
in-app bug-report link.
