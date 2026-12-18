use rand::RngExt;
use rand::seq::SliceRandom;
use rust_i18n::t;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

// Custom-range setup: every frontend steps through these so they cannot drift.
pub const CUSTOM_DEFAULT_MIN: u8 = 1;
pub const CUSTOM_DEFAULT_MAX: u8 = 100;
pub const CUSTOM_DEFAULT_ATTEMPTS: Option<usize> = Some(10);

#[derive(Clone, Copy)]
pub enum Step {
  Down,
  Up,
}

pub fn step_min(min: u8, max: u8, step: Step) -> u8 {
  match step {
    Step::Down => min.saturating_sub(5).max(1),
    Step::Up => min.saturating_add(5).min(max.saturating_sub(1)),
  }
}

pub fn step_max(min: u8, max: u8, step: Step) -> u8 {
  match step {
    Step::Down => max.saturating_sub(10).max(min.saturating_add(1)),
    Step::Up => max.saturating_add(10),
  }
}

pub fn step_attempts(attempts: Option<usize>, step: Step) -> Option<usize> {
  match step {
    Step::Down => match attempts {
      Some(n) if n > 1 => Some(n - 1),
      Some(_) => None,
      None => Some(20),
    },
    Step::Up => match attempts {
      Some(n) => Some((n + 1).min(50)),
      None => Some(1),
    },
  }
}

// Stats key for custom rounds; persisted like `Level::stat_key`, never localized.
pub const CUSTOM_KEY: &str = "Custom";

#[derive(Clone, Copy)]
pub enum Level {
  Easy,
  Medium,
  Hard,
  Extreme,
}

impl Level {
  pub const ALL: [Level; 4] = [Level::Easy, Level::Medium, Level::Hard, Level::Extreme];

  pub fn min(self) -> u8 {
    1
  }

  pub fn max(self) -> u8 {
    match self {
      Level::Easy => 10,
      Level::Medium => 50,
      Level::Hard => 100,
      Level::Extreme => 250,
    }
  }

  // Wrong guesses allowed before the round is lost. None means unlimited.
  pub fn max_attempts(self) -> Option<usize> {
    match self {
      Level::Easy => None,
      Level::Medium => Some(10),
      Level::Hard => Some(10),
      Level::Extreme => Some(5),
    }
  }

  // Canonical English key used for persisted stats. Never localize this.
  pub fn stat_key(self) -> &'static str {
    match self {
      Level::Easy => "Easy",
      Level::Medium => "Medium",
      Level::Hard => "Hard",
      Level::Extreme => "Extreme",
    }
  }

  pub fn label(self) -> String {
    match self {
      Level::Easy => t!("level.easy").to_string(),
      Level::Medium => t!("level.medium").to_string(),
      Level::Hard => t!("level.hard").to_string(),
      Level::Extreme => t!("level.extreme").to_string(),
    }
  }

  pub fn difficulty_meta(self) -> String {
    match self {
      Level::Easy => t!("level.easy_meta").to_string(),
      Level::Medium => t!("level.medium_meta").to_string(),
      Level::Hard => t!("level.hard_meta").to_string(),
      Level::Extreme => t!("level.extreme_meta").to_string(),
    }
  }

  pub fn pill_label(self) -> String {
    match self {
      Level::Easy => t!("level.easy_pill").to_string(),
      Level::Medium => t!("level.medium_pill").to_string(),
      Level::Hard => t!("level.hard_pill").to_string(),
      Level::Extreme => t!("level.extreme_pill").to_string(),
    }
  }
}

#[derive(Debug, PartialEq)]
pub enum GuessResult {
  OutOfRange,
  TooHigh,
  TooLow,
  Won { attempts: usize },
  Lost { secret: u8, attempts: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Proximity {
  Ready,
  Cold,
  Warm,
  Hot,
  Win,
}

impl Proximity {
  pub fn label(self) -> String {
    match self {
      Proximity::Ready => t!("proximity.ready").to_string(),
      Proximity::Cold => t!("proximity.cold").to_string(),
      Proximity::Warm => t!("proximity.warm").to_string(),
      Proximity::Hot => t!("proximity.hot").to_string(),
      Proximity::Win => t!("proximity.win").to_string(),
    }
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuessDirection {
  Low,
  High,
  Win,
}

#[derive(Clone)]
pub struct GameState {
  pub secret: u8,
  pub min: u8,
  pub max: u8,
  pub min_bound: u8,
  pub max_bound: u8,
  pub attempts: usize,
  pub guesses: Vec<u8>,
  pub max_attempts: Option<usize>,
  pub hint_used: bool,
  pub hint_text: Option<String>,
  buttons: Vec<u8>,
}

impl GameState {
  pub fn new(level: Level) -> Self {
    Self::new_custom(level.min(), level.max(), level.max_attempts())
  }

  pub fn new_custom(min: u8, max: u8, max_attempts: Option<usize>) -> Self {
    let min = min.max(1);
    let max = max.max(min.saturating_add(1));
    let max_attempts = max_attempts.map(|a| a.max(1));
    let secret = rand::rng().random_range(min..=max);
    let mut state = Self {
      secret,
      min,
      max,
      min_bound: min,
      max_bound: max,
      attempts: 0,
      guesses: Vec::new(),
      max_attempts,
      hint_used: false,
      hint_text: None,
      buttons: Vec::new(),
    };
    state.buttons = state.build_buttons();
    state
  }

  // Fresh game with the same bounds and attempt limit (used for replay).
  pub fn restart(&self) -> Self {
    Self::new_custom(self.min, self.max, self.max_attempts)
  }

  pub fn use_hint(&mut self) -> Option<&str> {
    if self.hint_used {
      return None;
    }
    self.hint_used = true;
    let parity = if self.secret.is_multiple_of(2) {
      t!("hint.even").to_string()
    } else {
      t!("hint.odd").to_string()
    };
    self.hint_text = Some(t!("hint.text", parity = parity).to_string());
    self.hint_text.as_deref()
  }

  // Hard (max > 50) offers 20 choices per turn, other wide levels 10.
  fn button_count(&self) -> usize {
    if self.max.saturating_sub(self.min) >= 50 {
      20
    } else {
      10
    }
  }

  // Buttons the player may pick this turn. Small ranges (<= 10) show all
  // numbers; wider levels show a random subset with the secret always included.
  fn build_buttons(&self) -> Vec<u8> {
    if self.max.saturating_sub(self.min) < 10 {
      return (self.min..=self.max).collect();
    }
    let count = self.button_count();
    let mut candidates: Vec<u8> = (self.min..=self.max)
      .filter(|n| *n != self.secret && !self.guesses.contains(n))
      .collect();
    candidates.shuffle(&mut rand::rng());
    let mut buttons = Vec::with_capacity(count);
    buttons.push(self.secret);
    buttons.extend(candidates.into_iter().take(count - 1));
    buttons.sort_unstable();
    buttons
  }

  pub fn current_buttons(&self) -> &[u8] {
    &self.buttons
  }

  pub fn guess(&mut self, n: u8) -> GuessResult {
    if n < self.min || n > self.max {
      return GuessResult::OutOfRange;
    }
    if self.guesses.contains(&n) {
      return if n == self.secret {
        GuessResult::Won {
          attempts: self.attempts,
        }
      } else if n > self.secret {
        GuessResult::TooHigh
      } else {
        GuessResult::TooLow
      };
    }
    self.attempts += 1;
    self.guesses.insert(0, n);
    if n == self.secret {
      self.min_bound = n;
      self.max_bound = n;
      GuessResult::Won {
        attempts: self.attempts,
      }
    } else {
      if n < self.secret {
        self.min_bound = self.min_bound.max(n.saturating_add(1));
      } else {
        self.max_bound = self.max_bound.min(n.saturating_sub(1));
      }
      self.buttons = self.build_buttons();
      if self
        .max_attempts
        .is_some_and(|limit| self.attempts >= limit)
      {
        GuessResult::Lost {
          secret: self.secret,
          attempts: self.attempts,
        }
      } else if n > self.secret {
        GuessResult::TooHigh
      } else {
        GuessResult::TooLow
      }
    }
  }

  pub fn won(&self) -> bool {
    self.guesses.first() == Some(&self.secret)
  }

  pub fn lost(&self) -> bool {
    !self.won()
      && self
        .max_attempts
        .is_some_and(|limit| self.attempts >= limit)
  }

  pub fn proximity(&self) -> Proximity {
    let Some(&last) = self.guesses.first() else {
      return Proximity::Ready;
    };
    let diff = self.secret.abs_diff(last);
    if diff == 0 {
      return Proximity::Win;
    }
    let ratio = f32::from(diff) / f32::from(self.max.saturating_sub(self.min).max(1));
    if diff <= 2 || ratio <= 0.05 {
      Proximity::Hot
    } else if ratio <= 0.18 {
      Proximity::Warm
    } else {
      Proximity::Cold
    }
  }

  pub fn last_direction(&self) -> Option<GuessDirection> {
    self.guesses.first().map(|&n| self.direction_of(n))
  }

  pub fn direction_of(&self, guess: u8) -> GuessDirection {
    if guess == self.secret {
      GuessDirection::Win
    } else if guess < self.secret {
      GuessDirection::Low
    } else {
      GuessDirection::High
    }
  }

  pub fn narrowed_pct(&self) -> u8 {
    if self.won() {
      return 100;
    }
    let total = f32::from(self.max.saturating_sub(self.min).saturating_add(1)).max(1.0);
    let remaining = f32::from(
      self
        .max_bound
        .saturating_sub(self.min_bound)
        .saturating_add(1),
    )
    .max(1.0);
    (((total - remaining) / total) * 100.0)
      .round()
      .clamp(0.0, 100.0) as u8
  }

  // Position on the numberline: 0.0 at `min`, 1.0 at `max`.
  pub fn track_pos(&self, value: u8) -> f32 {
    let span = f32::from(self.max.saturating_sub(self.min).max(1));
    f32::from(value.saturating_sub(self.min)) / span
  }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct LevelStats {
  pub games_played: u32,
  pub games_won: u32,
  pub best_attempts: Option<usize>,
}

impl LevelStats {
  pub fn win_rate_pct(&self) -> u32 {
    if self.games_played == 0 {
      return 0;
    }
    (u64::from(self.games_won) * 100 / u64::from(self.games_played)) as u32
  }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlayerStats {
  pub current_streak: u32,
  pub best_streak: u32,
  pub by_level: HashMap<String, LevelStats>,
}

impl PlayerStats {
  pub fn record_win(&mut self, level_key: &str, attempts: usize) {
    self.current_streak += 1;
    self.best_streak = self.best_streak.max(self.current_streak);
    let entry = self.by_level.entry(level_key.to_string()).or_default();
    entry.games_played += 1;
    entry.games_won += 1;
    entry.best_attempts = Some(match entry.best_attempts {
      Some(best) => best.min(attempts),
      None => attempts,
    });
  }

  pub fn record_loss(&mut self, level_key: &str) {
    self.current_streak = 0;
    let entry = self.by_level.entry(level_key.to_string()).or_default();
    entry.games_played += 1;
  }

  pub fn load(path: &Path) -> Self {
    crate::settings::read_json(path)
  }

  pub fn save(&self, path: &Path) {
    crate::settings::write_json(path, self);
  }
}

pub fn default_stats_path() -> Option<PathBuf> {
  let dir = crate::settings::data_dir("guess-game-sonar")?;
  crate::settings::migrate_legacy_file("stats.json");
  Some(dir.join("stats.json"))
}

#[cfg(test)]
mod tests;
