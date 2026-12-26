# Sky Shield game rules

Rules live in `crates/skyshield-core/src/game.rs` and `crates/skyshield-core/src/game/mission.rs`; tests live beside them. No frontend reimplements them.

## Missions

| Mission     | Level   | Range | Targets | Shared attempts    | Clock                | Choices per turn                   |
| ----------- | ------- | ----- | ------- | ------------------ | -------------------- | ---------------------------------- |
| Training    | Easy    | 1–10  | 1       | Unlimited          | No limit (stopwatch) | 10                                 |
| Patrol      | Medium  | 1–50  | 3       | 24                 | 3:00                 | 20                                 |
| Night Watch | Hard    | 1–100 | 5       | 15                 | 2:00                 | 20                                 |
| Last Line   | Extreme | 1–250 | 10      | 20                 | 1:30                 | 20                                 |
| Custom      | —       | 1–255 | 1–48    | 1–250 or unlimited | 5–600 s or unlimited | 10, or 20 when span is at least 50 |

`--level` selects a preset and skips the menu. Movement affects the radar presentation, not the secret.

Movement modes: `Still`, `Slow`, `OnMiss` (approach after a miss), `Continuous`. The mission clock starts paused; frontends start it on the first rendered active gameplay frame (CLI starts immediately), pause it in Settings or when the app is inactive, and stop it on finish.

## Choices

- Presets show 10 choices on Easy and 20 on Medium, Hard and Extreme. Custom shows 10, or 20 when `max - min >= 50`.
- Choices sample from the original mission range, always include the target, and are shown sorted.
- A wrong guess reshuffles the same count from the original range; misses narrow the displayed active bounds, not the candidate pool.
- Guess history and narrowed bounds reset for each target; shared attempts and the clock continue across targets.

Guess every target to win. Attempts are shared; each valid guess costs one, including hits and repeats. On Hard and Extreme, a repeated wrong guess on the current target costs one extra attempt. Invalid or out-of-range input costs nothing.

A miss reports higher or lower and narrows the active-range indicator. A hit advances after feedback and resets per-target history and range. A final hit wins even on the last attempt; otherwise exhausting attempts or the time limit loses. No hint.

| Input                             | Result                           | Costs an attempt                          |
| --------------------------------- | -------------------------------- | ----------------------------------------- |
| outside mission range             | rejected                         | no                                        |
| already guessed wrong             | repeated direction feedback      | yes, and an extra attempt on Hard/Extreme |
| the target                        | `Hit`, then target advances      | yes                                       |
| wrong guess                       | `Higher` / `Lower` and reshuffle | yes                                       |
| wrong guess with no attempts left | `AttemptsExhausted`              | yes                                       |

A correct guess on the final attempt wins if it hits the last target. Unlimited missions never run out of attempts. A committed final hit wins even if the timer would expire during the hit effect.

Desktop and mobile start the clock after the first active gameplay frame and pause it in settings. The CLI starts it when the mission opens and pauses it during quit confirmation.

GUI choices are sampled from the original range, not the narrowed indicator: up to 10 numbers, or 20 when `max - min >= 50`. Sorted, always include the secret, and reshuffle after a miss; guessed numbers can return. The CLI shows choices but accepts any number in the original range.

## Feedback and proximity

- Direction feedback: `Higher`, `Lower`, `Hit`.
- Proximity uses the last guess, distance `|secret - guess|`, and the original range width `max - min` (at least 1):
  - distance 0 → `Win`
  - distance ≤ 2 or distance / width ≤ 0.05 → `Hot`
  - distance / width ≤ 0.18 → `Warm`
  - otherwise → `Cold`
  - before any guess → `Ready`
- The active-range indicator and `narrowed_pct` use the narrowed bounds.

There is no hint mechanic in any frontend.

## Custom mode

Defaults: `1–100`, 1 target, 10 attempts, `Still`, no time limit. Shared `CustomField` stepping keeps frontends aligned:

| Field      | Down                                 | Up                            |
| ---------- | ------------------------------------ | ----------------------------- |
| Min        | −1, at least 1                       | +1, at most Max               |
| Max        | −1, at least Min                     | +1, up to 255                 |
| Targets    | −1, at least 1                       | +1, up to bundled capacity 48 |
| Attempts   | −1, `1 → unlimited`, unlimited → 20  | +1, up to 250; unlimited → 1  |
| Movement   | `Still ← OnMiss ← Slow ← Continuous` | cycle forward                 |
| Time limit | −5 s, `5 s → unlimited`              | +5 s, up to 600 s             |

Custom missions use the key `Custom`.

## Stats

`MissionStats` records each completed mission once under its id: level key (`Easy`, `Medium`, `Hard`, `Extreme`, `Custom`), hits, targets, attempts and outcome. Abandoned missions are not recorded. Totals expose hits, wins, losses, completed count, win rate, best attempts and best hits per level key; stats live in `missions.json`, separate from legacy `stats.json`.
