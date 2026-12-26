use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::game::mission::{Feedback, MissionState, MissionStats, Outcome, Phase};

pub const NOTIFICATION_DURATION: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AchievementId {
  FirstContact,
  MissionsCompleted5,
  FirstVictory,
  TargetsDestroyed10,
  TargetsDestroyed100,
  FlawlessVictory,
  VictoryStreak10,
  Victories100,
  LastAttemptVictory,
  FirstAttemptTarget,
  GameLaunched100,
}

impl AchievementId {
  pub const ALL: [Self; 11] = [
    Self::FirstContact,
    Self::MissionsCompleted5,
    Self::FirstVictory,
    Self::TargetsDestroyed10,
    Self::TargetsDestroyed100,
    Self::FlawlessVictory,
    Self::VictoryStreak10,
    Self::Victories100,
    Self::LastAttemptVictory,
    Self::FirstAttemptTarget,
    Self::GameLaunched100,
  ];

  pub const fn id(self) -> &'static str {
    match self {
      Self::FirstContact => "first_contact",
      Self::MissionsCompleted5 => "missions_completed_5",
      Self::FirstVictory => "first_victory",
      Self::TargetsDestroyed10 => "targets_destroyed_10",
      Self::TargetsDestroyed100 => "targets_destroyed_100",
      Self::FlawlessVictory => "flawless_victory",
      Self::VictoryStreak10 => "victory_streak_10",
      Self::Victories100 => "victories_100",
      Self::LastAttemptVictory => "last_attempt_victory",
      Self::FirstAttemptTarget => "first_attempt_target",
      Self::GameLaunched100 => "game_launched_100",
    }
  }

  pub const fn is_secret(self) -> bool {
    matches!(self, Self::LastAttemptVictory | Self::FirstAttemptTarget)
  }
}

pub trait AchievementProvider: Send {
  fn unlock(&mut self, id: AchievementId);
}

#[derive(Default)]
pub struct NoOpAchievementProvider;
impl AchievementProvider for NoOpAchievementProvider {
  fn unlock(&mut self, _: AchievementId) {}
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Progress {
  unlocked: HashSet<AchievementId>,
  launches: usize,
  last_android_launch_id: Option<i64>,
  hits: usize,
  victories: usize,
  missions_completed: usize,
  streak: usize,
  mission_hits: HashMap<String, usize>,
  completed: HashSet<String>,
  migrated: bool,
}

pub struct Achievements {
  progress: Progress,
  path: Option<PathBuf>,
  provider: Box<dyn AchievementProvider>,
  queue: VecDeque<AchievementId>,
  displayed: Option<(AchievementId, Instant)>,
}

impl Achievements {
  pub fn new(path: Option<PathBuf>, stats: &MissionStats) -> Self {
    let mut progress: Progress = path
      .as_deref()
      .map(crate::settings::read_json)
      .unwrap_or_default();
    let mut changed = !progress.migrated;
    progress.migrated = true;
    for (id, hits, outcome) in stats.achievement_records() {
      if progress.completed.insert(id.to_owned()) {
        let previous = progress.mission_hits.remove(id).unwrap_or(0);
        progress.hits = progress.hits.saturating_add(hits.saturating_sub(previous));
        if outcome == Outcome::Won {
          progress.victories = progress.victories.saturating_add(1);
        }

        if outcome == Outcome::Won {
          progress.unlocked.insert(AchievementId::FirstVictory);
        }
        changed = true;
      }
    }
    let mut achievements = Self {
      progress,
      path,
      provider: Box::new(NoOpAchievementProvider),
      queue: VecDeque::new(),
      displayed: None,
    };
    if changed {
      if achievements.progress.hits > 0 {
        achievements
          .progress
          .unlocked
          .insert(AchievementId::FirstContact);
      }
      if achievements.progress.hits >= 10 {
        achievements
          .progress
          .unlocked
          .insert(AchievementId::TargetsDestroyed10);
      }
      if achievements.progress.hits >= 100 {
        achievements
          .progress
          .unlocked
          .insert(AchievementId::TargetsDestroyed100);
      }
      if achievements.progress.victories >= 100 {
        achievements
          .progress
          .unlocked
          .insert(AchievementId::Victories100);
      }
      achievements.save();
    }
    achievements
  }

  pub fn set_provider(&mut self, provider: Box<dyn AchievementProvider>) {
    self.provider = provider;
  }
  pub fn is_unlocked(&self, id: AchievementId) -> bool {
    self.progress.unlocked.contains(&id)
  }
  pub fn launches(&self) -> usize {
    self.progress.launches
  }
  pub fn targets_destroyed(&self) -> usize {
    self.progress.hits
  }
  pub fn victories(&self) -> usize {
    self.progress.victories
  }
  pub fn victory_streak(&self) -> usize {
    self.progress.streak
  }

  /// Call once per real application launch, not per state construction.
  pub fn record_launch(&mut self) {
    self.progress.launches = self.progress.launches.saturating_add(1);
    if self.progress.launches >= 100 {
      self.unlock(AchievementId::GameLaunched100);
    }
    self.save();
  }

  /// Record an Android launch once, including across activity or process recreation.
  pub fn record_android_launch(&mut self, id: i64) {
    if self.progress.last_android_launch_id == Some(id) {
      return;
    }
    self.progress.last_android_launch_id = Some(id);
    self.record_launch();
  }

  /// Observe a mission after each accepted guess and phase change. Repeated observations are safe.
  pub fn observe_mission(&mut self, mission: &MissionState) {
    self.observe(mission, false);
  }

  pub(crate) fn observe_shutdown(&mut self, mission: &MissionState) {
    self.observe(mission, true);
  }

  fn observe(&mut self, mission: &MissionState, shutdown: bool) {
    if mission.is_tutorial() {
      return;
    }
    let id = mission.id().to_string();
    if self.progress.completed.contains(&id) {
      return;
    }
    let previous = self.progress.mission_hits.get(&id).copied().unwrap_or(0);
    let hits = mission.hits();
    let outcome = match mission.phase() {
      Phase::Finished(outcome) => Some(outcome),
      _ => mission
        .hit_outcome()
        .filter(|outcome| *outcome == Outcome::Won),
    };
    if hits <= previous && outcome.is_none() {
      return;
    }
    if hits > previous {
      self.progress.hits = self.progress.hits.saturating_add(hits - previous);
      self.progress.mission_hits.insert(id.clone(), hits);
      self.unlock(AchievementId::FirstContact);
      if self.progress.hits >= 10 {
        self.unlock(AchievementId::TargetsDestroyed10);
      }
      if self.progress.hits >= 100 {
        self.unlock(AchievementId::TargetsDestroyed100);
      }
      if mission.history().iter().any(|g| {
        g.feedback == Feedback::Hit
          && mission
            .history()
            .iter()
            .filter(|other| other.target_index == g.target_index)
            .count()
            == 1
      }) {
        self.unlock(AchievementId::FirstAttemptTarget);
      }
    }
    if let Some(outcome) = outcome {
      self.progress.completed.insert(id.clone());
      if outcome != Outcome::Abandoned {
        self.progress.missions_completed = self.progress.missions_completed.saturating_add(1);
        if self.progress.missions_completed >= 5 {
          self.unlock(AchievementId::MissionsCompleted5);
        }
        if outcome == Outcome::Won {
          self.progress.victories = self.progress.victories.saturating_add(1);
          self.progress.streak = self.progress.streak.saturating_add(1);
          self.unlock(AchievementId::FirstVictory);
          if mission.attempts_spent() == mission.hits() {
            self.unlock(AchievementId::FlawlessVictory);
          }
          if mission.attempts_remaining() == Some(0) {
            self.unlock(AchievementId::LastAttemptVictory);
          }
          if self.progress.streak >= 10 {
            self.unlock(AchievementId::VictoryStreak10);
          }
          if self.progress.victories >= 100 {
            self.unlock(AchievementId::Victories100);
          }
        }
      }
      if outcome != Outcome::Won && !(shutdown && outcome == Outcome::Abandoned) {
        self.progress.streak = 0;
      }
      self.progress.mission_hits.remove(&id);
    }
    self.save();
  }

  /// Returns one notification for five seconds, starting when first polled.
  pub fn notification(&mut self, now: Instant) -> Option<AchievementId> {
    if self
      .displayed
      .is_some_and(|(_, start)| now.saturating_duration_since(start) >= NOTIFICATION_DURATION)
    {
      self.displayed = None;
    }
    if self.displayed.is_none() {
      self.displayed = self.queue.pop_front().map(|id| (id, now));
    }
    self.displayed.map(|(id, _)| id)
  }

  pub fn reset(&mut self) {
    self.reset_for_mission(None, None);
  }

  pub(crate) fn reset_for_mission(
    &mut self,
    mission: Option<&MissionState>,
    stats: Option<&MissionStats>,
  ) {
    let completed = std::mem::take(&mut self.progress.completed);
    let mission_hits = std::mem::take(&mut self.progress.mission_hits);
    self.progress = Progress {
      migrated: true,
      completed,
      mission_hits,
      last_android_launch_id: self.progress.last_android_launch_id,
      ..Progress::default()
    };
    if let Some(stats) = stats {
      self
        .progress
        .completed
        .extend(stats.recorded_ids().map(str::to_owned));
    }
    if let Some(mission) = mission {
      let id = mission.id().to_string();
      if matches!(mission.phase(), Phase::Finished(_))
        || mission.hit_outcome() == Some(Outcome::Won)
      {
        self.progress.completed.insert(id);
      } else {
        self.progress.mission_hits.insert(id, mission.hits());
      }
    }
    self.queue.clear();
    self.displayed = None;
    if let Some(path) = &self.path {
      crate::settings::write_json_reset(path, &self.progress);
    }
  }

  fn unlock(&mut self, id: AchievementId) {
    if self.progress.unlocked.insert(id) {
      self.queue.push_back(id);
      self.provider.unlock(id);
    }
  }

  fn save(&self) {
    if let Some(path) = &self.path {
      crate::settings::write_json(path, &self.progress);
    }
  }
}

pub fn achievements_path() -> Option<PathBuf> {
  Some(crate::settings::data_dir("skyshield-game")?.join("achievements.json"))
}

pub fn path_for_stats(path: &Path) -> PathBuf {
  path.with_file_name("achievements.json")
}

#[cfg(test)]
#[path = "achievement_tests.rs"]
mod tests;
