use super::{CUSTOM_KEY, GameState, GuessResult, Level};
use rand::{RngExt, SeedableRng, rngs::StdRng, seq::index::sample};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const TARGET_MODELS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Movement {
  Still,
  Slow,
  OnMiss,
  Continuous,
}

#[derive(Clone, Copy)]
pub struct MissionConfig {
  pub level: Option<Level>,
  pub min: u8,
  pub max: u8,
  pub target_count: usize,
  pub attempt_budget: Option<usize>,
  pub movement: Movement,
  pub time_limit: Option<Duration>,
}

impl MissionConfig {
  pub fn preset(level: Level) -> Self {
    let (target_count, attempt_budget, movement, time_limit) = match level {
      Level::Easy => (1, None, Movement::Still, None),
      Level::Medium => (3, Some(24), Movement::Slow, Some(Duration::from_secs(180))),
      Level::Hard => (
        5,
        Some(15),
        Movement::OnMiss,
        Some(Duration::from_secs(120)),
      ),
      Level::Extreme => (
        10,
        Some(20),
        Movement::Continuous,
        Some(Duration::from_secs(90)),
      ),
    };
    Self {
      level: Some(level),
      min: level.min(),
      max: level.max(),
      target_count,
      attempt_budget,
      movement,
      time_limit,
    }
  }

  pub fn stat_key(self) -> &'static str {
    self.level.map_or(CUSTOM_KEY, Level::stat_key)
  }
}

#[derive(Clone, Copy)]
pub struct MissionLimits {
  pub max_targets: usize,
  pub damage_variants: usize,
}

impl Default for MissionLimits {
  fn default() -> Self {
    Self::bundled()
  }
}

impl MissionLimits {
  pub fn bundled() -> Self {
    static LIMITS: std::sync::OnceLock<MissionLimits> = std::sync::OnceLock::new();
    *LIMITS.get_or_init(|| {
      let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../../assets/neboshchyt/manifest.json"))
          .unwrap_or_default();
      let damage_variants = manifest["targets"]["damage"].as_array().map_or(0, Vec::len);
      let max_targets = manifest["max_custom_targets"]
        .as_u64()
        .and_then(|limit| usize::try_from(limit).ok())
        .unwrap_or(damage_variants);
      Self {
        max_targets,
        damage_variants,
      }
    })
  }

  pub fn target_capacity(self) -> usize {
    self.max_targets.min(self.damage_variants)
  }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
  Range,
  TargetCount,
  AttemptBudget,
  TimeLimit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
  Won,
  AttemptsExhausted,
  TimeExpired,
  Abandoned,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
  Playing,
  HitFeedback,
  Finished(Outcome),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feedback {
  Higher,
  Lower,
  Hit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MissionGuess {
  pub target_index: usize,
  pub number: u8,
  pub feedback: Feedback,
  pub penalty: bool,
}

#[derive(Clone)]
struct Target {
  secret: u8,
  model: usize,
  damage: Option<usize>,
}

pub struct MissionState {
  id: u128,
  config: MissionConfig,
  targets: Vec<Target>,
  damage_deck: Vec<usize>,
  target_index: usize,
  round: GameState,
  history: Vec<MissionGuess>,
  attempts_spent: usize,
  phase: Phase,
  rng: StdRng,
  running_since: Option<Instant>,
  elapsed: Duration,
  tutorial: bool,
}

impl MissionState {
  pub fn new(config: MissionConfig, limits: MissionLimits) -> Result<Self, ConfigError> {
    Self::seeded(config, limits, rand::random(), rand::random())
  }

  pub fn tutorial(config: MissionConfig, limits: MissionLimits) -> Result<Self, ConfigError> {
    let mut mission = Self::new(config, limits)?;
    mission.tutorial = true;
    Ok(mission)
  }

  pub fn seeded(
    config: MissionConfig,
    limits: MissionLimits,
    id: u128,
    seed: u64,
  ) -> Result<Self, ConfigError> {
    if config.min > config.max {
      return Err(ConfigError::Range);
    }
    if config.target_count == 0 || config.target_count > limits.target_capacity() {
      return Err(ConfigError::TargetCount);
    }
    if config.attempt_budget == Some(0) {
      return Err(ConfigError::AttemptBudget);
    }
    if config.time_limit == Some(Duration::ZERO) {
      return Err(ConfigError::TimeLimit);
    }
    let mut rng = StdRng::seed_from_u64(seed);
    let secrets: Vec<u8> = (0..config.target_count)
      .map(|_| rng.random_range(config.min..=config.max))
      .collect();
    let round = GameState::with_secret(config.min, config.max, secrets[0], None);
    // The visual pool must not change candidate numbers for the same gameplay seed.
    let damage_deck = sample(
      &mut StdRng::seed_from_u64(seed ^ 1),
      limits.damage_variants,
      config.target_count,
    )
    .into_vec();
    let variants_per_model = limits.damage_variants.div_ceil(TARGET_MODELS).max(1);
    let targets: Vec<_> = secrets
      .into_iter()
      .zip(damage_deck.iter().rev())
      .map(|(secret, &id)| Target {
        secret,
        model: (id / variants_per_model).min(TARGET_MODELS - 1),
        damage: None,
      })
      .collect();
    let mut mission = Self {
      id,
      config,
      targets,
      damage_deck,
      target_index: 0,
      round,
      history: Vec::new(),
      attempts_spent: 0,
      phase: Phase::Playing,
      rng,
      running_since: None,
      elapsed: Duration::ZERO,
      tutorial: false,
    };
    mission.refresh_choices();
    Ok(mission)
  }

  pub fn id(&self) -> u128 {
    self.id
  }

  pub fn config(&self) -> MissionConfig {
    self.config
  }

  pub fn is_tutorial(&self) -> bool {
    self.tutorial
  }

  pub fn phase(&self) -> Phase {
    self.phase
  }

  pub fn round(&self) -> &GameState {
    &self.round
  }

  pub fn target_index(&self) -> usize {
    self.target_index
  }

  pub fn damage_ids(&self) -> impl ExactSizeIterator<Item = Option<usize>> + '_ {
    self.targets.iter().map(|target| target.damage)
  }

  pub fn target_models(&self) -> impl ExactSizeIterator<Item = usize> + '_ {
    self.targets.iter().map(|target| target.model)
  }

  pub fn hits(&self) -> usize {
    self.damage_ids().flatten().count()
  }

  pub fn history(&self) -> &[MissionGuess] {
    &self.history
  }

  pub fn is_running(&self) -> bool {
    self.running_since.is_some()
  }

  pub fn attempts_spent(&self) -> usize {
    self.attempts_spent
  }

  pub fn attempts_remaining(&self) -> Option<usize> {
    self
      .config
      .attempt_budget
      .map(|budget| budget.saturating_sub(self.attempts_spent))
  }

  pub fn start(&mut self, now: Instant) {
    self.resume(now);
  }

  pub fn elapsed(&self, now: Instant) -> Duration {
    let running = self
      .running_since
      .map_or(Duration::ZERO, |start| now.saturating_duration_since(start));
    self.elapsed.saturating_add(running)
  }

  pub fn time_remaining(&self, now: Instant) -> Option<Duration> {
    self
      .config
      .time_limit
      .map(|limit| limit.saturating_sub(self.elapsed(now)))
  }

  pub fn clock_seconds(&self, now: Instant) -> Option<u64> {
    if let Some(remaining) = self.time_remaining(now) {
      Some(remaining.as_secs() + u64::from(remaining.subsec_nanos() != 0))
    } else if matches!(self.config.level, Some(Level::Easy)) {
      Some(self.elapsed(now).as_secs())
    } else {
      None
    }
  }

  pub fn pause(&mut self, now: Instant) {
    self.tick(now);
    self.stop_clock(now);
  }

  pub fn resume(&mut self, now: Instant) {
    if matches!(self.phase, Phase::Playing | Phase::HitFeedback)
      && self.running_since.is_none()
      && self.hit_outcome().is_none()
    {
      self.running_since = Some(now);
    }
  }

  pub fn abandon(&mut self, now: Instant) {
    self.tick(now);
    if !matches!(self.phase, Phase::Finished(_)) {
      let outcome = self.hit_outcome().unwrap_or(Outcome::Abandoned);
      self.finish(outcome, now);
    }
  }

  pub fn tick(&mut self, now: Instant) {
    if matches!(self.phase, Phase::Playing | Phase::HitFeedback)
      && self.hit_outcome().is_none()
      && self.time_remaining(now) == Some(Duration::ZERO)
    {
      self.finish(Outcome::TimeExpired, now);
    }
  }

  pub fn guess(&mut self, number: u8, now: Instant) -> Option<Feedback> {
    self.tick(now);
    if self.phase != Phase::Playing
      || self.running_since.is_none()
      || !(self.config.min..=self.config.max).contains(&number)
    {
      return None;
    }
    let repeated = self.round.guesses.contains(&number);
    let feedback = match self.round.record_guess(number) {
      GuessResult::TooLow => Feedback::Higher,
      GuessResult::TooHigh => Feedback::Lower,
      GuessResult::Won { .. } => Feedback::Hit,
      GuessResult::OutOfRange | GuessResult::Lost { .. } => return None,
    };
    if repeated {
      self.round.attempts += 1;
      self.round.guesses.insert(0, number);
    }
    let penalty = repeated
      && feedback != Feedback::Hit
      && matches!(self.config.level, Some(Level::Hard | Level::Extreme));
    self.attempts_spent = self.attempts_spent.saturating_add(1 + usize::from(penalty));
    self.history.push(MissionGuess {
      target_index: self.target_index,
      number,
      feedback,
      penalty,
    });
    if feedback == Feedback::Hit {
      self.targets[self.target_index].damage = self.damage_deck.pop();
      self.phase = Phase::HitFeedback;
      // A terminal hit is committed before the effect, even if the timer would expire during it.
      if self.hit_outcome().is_some() {
        self.stop_clock(now);
      }
    } else if self.attempts_remaining() == Some(0) {
      self.finish(Outcome::AttemptsExhausted, now);
    } else {
      self.refresh_choices();
    }
    Some(feedback)
  }

  pub fn complete_hit(&mut self, now: Instant) {
    self.tick(now);
    if self.phase != Phase::HitFeedback {
      return;
    }
    if let Some(outcome) = self.hit_outcome() {
      self.finish(outcome, now);
    } else if self.running_since.is_some() {
      self.target_index += 1;
      self.round = GameState::with_secret(
        self.config.min,
        self.config.max,
        self.targets[self.target_index].secret,
        None,
      );
      self.refresh_choices();
      self.phase = Phase::Playing;
    }
  }

  fn refresh_choices(&mut self) {
    let count = match self.config.level {
      Some(Level::Easy) => 10,
      Some(_) => 20,
      None => self.round.button_count(),
    };
    self.round.buttons = self.round.build_buttons_with(count, &mut self.rng);
  }

  pub(crate) fn hit_outcome(&self) -> Option<Outcome> {
    if self.phase != Phase::HitFeedback {
      return None;
    }
    if self.target_index + 1 == self.targets.len() {
      Some(Outcome::Won)
    } else if self.attempts_remaining() == Some(0) {
      Some(Outcome::AttemptsExhausted)
    } else {
      None
    }
  }

  fn stop_clock(&mut self, now: Instant) {
    if let Some(start) = self.running_since.take() {
      self.elapsed = self
        .elapsed
        .saturating_add(now.saturating_duration_since(start));
    }
  }

  fn finish(&mut self, outcome: Outcome, now: Instant) {
    self.stop_clock(now);
    self.phase = Phase::Finished(outcome);
  }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct MissionRecord {
  level_key: String,
  hits: usize,
  targets: usize,
  attempts: usize,
  outcome: Outcome,
}

#[derive(Default, Serialize, Deserialize)]
pub struct MissionStats {
  records: HashMap<String, MissionRecord>,
}

#[derive(Default)]
pub struct MissionTotals {
  pub hits: usize,
  pub won: usize,
  pub lost: usize,
  pub best_attempts: Option<usize>,
  pub best_hits: Option<(usize, usize)>,
}

impl MissionTotals {
  pub fn completed(&self) -> usize {
    self.won + self.lost
  }

  pub fn win_rate(&self) -> f64 {
    if self.completed() == 0 {
      0.0
    } else {
      100.0 * self.won as f64 / self.completed() as f64
    }
  }
}

impl MissionStats {
  pub fn recorded_ids(&self) -> impl Iterator<Item = &str> {
    self.records.keys().map(String::as_str)
  }

  pub(crate) fn achievement_records(&self) -> impl Iterator<Item = (&str, usize, Outcome)> + '_ {
    self
      .records
      .iter()
      .map(|(id, record)| (id.as_str(), record.hits, record.outcome))
  }

  pub fn record(&mut self, mission: &MissionState) -> bool {
    let Phase::Finished(outcome) = mission.phase() else {
      return false;
    };
    if outcome == Outcome::Abandoned || mission.is_tutorial() {
      return false;
    }
    let id = mission.id().to_string();
    if self.records.contains_key(&id) {
      return false;
    }
    self.records.insert(
      id,
      MissionRecord {
        level_key: mission.config().stat_key().to_owned(),
        hits: mission.hits(),
        targets: mission.config().target_count,
        attempts: mission.attempts_spent(),
        outcome,
      },
    );
    true
  }

  pub fn totals(&self, level_key: Option<&str>) -> MissionTotals {
    let mut totals = MissionTotals::default();
    for record in self
      .records
      .values()
      .filter(|record| level_key.is_none_or(|key| key == record.level_key))
    {
      totals.hits += record.hits;
      if record.outcome == Outcome::Won {
        totals.won += 1;
        totals.best_attempts = Some(
          totals
            .best_attempts
            .map_or(record.attempts, |best| best.min(record.attempts)),
        );
      } else {
        totals.lost += 1;
      }
      if totals
        .best_hits
        .is_none_or(|(hits, targets)| (record.hits, targets) > (hits, record.targets))
      {
        totals.best_hits = Some((record.hits, record.targets));
      }
    }
    totals
  }

  pub fn load(path: &Path) -> Self {
    crate::settings::read_json(path)
  }

  pub fn save(&self, path: &Path) {
    crate::settings::write_json(path, self);
  }
}

pub fn mission_stats_path() -> Option<PathBuf> {
  let dir = crate::settings::data_dir("skyshield-game")?;
  crate::settings::migrate_legacy_file("missions.json");
  Some(dir.join("missions.json"))
}

#[cfg(test)]
#[path = "mission_tests.rs"]
mod tests;
