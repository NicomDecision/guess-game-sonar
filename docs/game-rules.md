# Game rules

Rules live in `src/game.rs` and are tested there. No frontend reimplements them.

## Levels

| Level | Range | Tries | Choices per turn |
| --- | --- | --- | --- |
| Easy | 1–10 | unlimited | all 10 |
| Medium | 1–50 | 10 | 10 random |
| Hard | 1–100 | 10 | 20 random |
| Extreme | 1–250 | 5 | 20 random |
| Custom | any bounds in 1–255 | 1–50 or unlimited | 10, or 20 when the span is at least 50 |

`--level` skips the menu.

## Choices

- Span below 10 numbers: every number, and it stays offered.
- Otherwise 10 choices, or 20 when the span is at least 50.
- The secret is always offered; guessed numbers never come back; choices are shuffled and shown sorted.

## Guessing

| Input | Result | Counts as a try |
| --- | --- | --- |
| outside the range | `OutOfRange` | no |
| already guessed | previous direction, or `Won` | no |
| the secret | `Won { attempts }` | yes |
| wrong, limit not reached | `TooHigh` / `TooLow` | yes |
| wrong, limit reached | `Lost { secret, attempts }` | yes |

A correct guess on the last try wins. Unlimited levels never lose. A wrong guess narrows the bounds.

## Proximity

distance = |secret - last guess|, width = range width (at least 1). The number line and `narrowed_pct` use the narrowed bounds.

| Condition | Proximity |
| --- | --- |
| distance 0 | `Win` |
| distance ≤ 2, or distance / width ≤ 0.05 | `Hot` |
| distance / width ≤ 0.18 | `Warm` |
| otherwise | `Cold` |

## Hint

One per round, free: whether the secret is even or odd.

## Custom mode

Defaults: 1, 100, 10 tries. Shared step functions keep the frontends in step:

| Field | Down | Up |
| --- | --- | --- |
| Min | -5, at least 1 | +5, at most `max - 1` |
| Max | -10, at least `min + 1` | +10, up to 255 |
| Tries | 50…1, then unlimited | unlimited → 1, else +1 up to 50 |

Custom rounds count under the stats key `Custom`.

## Stats

`PlayerStats` keeps the current and best streak plus per-level played, won and best attempts. A win adds, a loss resets the streak, and the UI can reset everything.
