use rand::RngExt;
use rand::seq::SliceRandom;
use rust_i18n::t;

pub mod mission;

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
    self::mission::MissionConfig::preset(self).attempt_budget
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
      Level::Medium => t!(
        "level.medium_meta",
        attempts = self.max_attempts().unwrap_or_default()
      )
      .to_string(),
      Level::Hard => t!(
        "level.hard_meta",
        attempts = self.max_attempts().unwrap_or_default()
      )
      .to_string(),
      Level::Extreme => t!(
        "level.extreme_meta",
        attempts = self.max_attempts().unwrap_or_default()
      )
      .to_string(),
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
    let mut state = Self::with_secret(min, max, secret, max_attempts);
    state.buttons = state.build_buttons();
    state
  }

  fn with_secret(min: u8, max: u8, secret: u8, max_attempts: Option<usize>) -> Self {
    Self {
      secret,
      min,
      max,
      min_bound: min,
      max_bound: max,
      attempts: 0,
      guesses: Vec::new(),
      max_attempts,
      buttons: Vec::new(),
    }
  }

  // Fresh game with the same bounds and attempt limit (used for replay).
  pub fn restart(&self) -> Self {
    Self::new_custom(self.min, self.max, self.max_attempts)
  }

  // Hard (max > 50) offers 20 choices per turn, other wide levels 10.
  fn button_count(&self) -> usize {
    if self.max.saturating_sub(self.min) >= 50 {
      20
    } else {
      10
    }
  }

  // Sample from the original range, always including the secret.
  fn build_buttons(&self) -> Vec<u8> {
    self.build_buttons_with(self.button_count(), &mut rand::rng())
  }

  fn build_buttons_with(&self, count: usize, rng: &mut impl rand::Rng) -> Vec<u8> {
    let mut candidates: Vec<u8> = (self.min..=self.max)
      .filter(|n| *n != self.secret)
      .collect();
    candidates.shuffle(rng);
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
    let result = self.record_guess(n);
    if !matches!(result, GuessResult::OutOfRange | GuessResult::Won { .. }) && !self.won() {
      self.buttons = self.build_buttons();
    }
    result
  }

  fn record_guess(&mut self, n: u8) -> GuessResult {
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

#[cfg(test)]
mod tests;
