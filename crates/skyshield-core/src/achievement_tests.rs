use super::*;
use crate::game::Level;
use crate::game::mission::{MissionConfig, MissionLimits};

fn winning_mission(id: u128) -> MissionState {
  let mut mission = MissionState::seeded(
    MissionConfig::preset(Level::Easy),
    MissionLimits::bundled(),
    id,
    42,
  )
  .unwrap();
  let now = Instant::now();
  mission.start(now);
  mission.guess(mission.round().secret, now);
  mission.complete_hit(now);
  mission
}

#[test]
fn mission_observations_are_idempotent_and_survive_reload() {
  let dir = std::env::temp_dir().join(format!(
    "skyshield-game-achievements-observe-{}",
    std::process::id()
  ));
  let _ = std::fs::remove_dir_all(&dir);
  let path = dir.join("achievements.json");
  let stats = MissionStats::default();
  let mission = winning_mission(1);
  let mut achievements = Achievements::new(Some(path.clone()), &stats);
  achievements.observe_mission(&mission);
  achievements.observe_mission(&mission);
  assert_eq!(achievements.targets_destroyed(), 1);
  assert_eq!(achievements.victories(), 1);
  assert!(achievements.is_unlocked(AchievementId::FlawlessVictory));
  assert!(achievements.is_unlocked(AchievementId::FirstAttemptTarget));
  let mut reloaded = Achievements::new(Some(path), &stats);
  reloaded.observe_mission(&mission);
  assert_eq!(reloaded.targets_destroyed(), 1);
  assert_eq!(reloaded.victories(), 1);
  let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn five_new_completed_missions_count_wins_and_defeats_once_across_reload() {
  let dir = std::env::temp_dir().join(format!(
    "skyshield-game-achievements-five-missions-{}",
    std::process::id()
  ));
  let _ = std::fs::remove_dir_all(&dir);
  let path = dir.join("achievements.json");
  let mut stats = MissionStats::default();
  for id in 100..105 {
    assert!(stats.record(&winning_mission(id)));
  }
  let mut achievements = Achievements::new(Some(path.clone()), &stats);
  assert!(!achievements.is_unlocked(AchievementId::MissionsCompleted5));
  achievements.observe_mission(&winning_mission(100));

  let now = Instant::now();
  let mut tutorial =
    MissionState::tutorial(MissionConfig::preset(Level::Easy), MissionLimits::bundled()).unwrap();
  tutorial.start(now);
  tutorial.guess(tutorial.round().secret, now);
  tutorial.complete_hit(now);
  achievements.observe_mission(&tutorial);

  let mut abandoned = MissionState::seeded(
    MissionConfig::preset(Level::Easy),
    MissionLimits::bundled(),
    200,
    42,
  )
  .unwrap();
  abandoned.abandon(now);
  achievements.observe_mission(&abandoned);

  let config = MissionConfig {
    attempt_budget: Some(1),
    ..MissionConfig::preset(Level::Easy)
  };
  let mut defeated = MissionState::seeded(config, MissionLimits::bundled(), 201, 42).unwrap();
  defeated.start(now);
  let wrong = if defeated.round().secret == 1 { 2 } else { 1 };
  defeated.guess(wrong, now);
  assert_eq!(
    defeated.phase(),
    Phase::Finished(Outcome::AttemptsExhausted)
  );
  achievements.observe_mission(&defeated);
  achievements.observe_mission(&defeated);
  for id in 202..205 {
    achievements.observe_mission(&winning_mission(id));
  }
  assert!(!achievements.is_unlocked(AchievementId::MissionsCompleted5));
  drop(achievements);

  let mut achievements = Achievements::new(Some(path.clone()), &stats);
  achievements.observe_mission(&defeated);
  assert!(!achievements.is_unlocked(AchievementId::MissionsCompleted5));
  achievements.observe_mission(&winning_mission(205));
  assert!(achievements.is_unlocked(AchievementId::MissionsCompleted5));
  drop(achievements);
  let mut achievements = Achievements::new(Some(path), &stats);
  assert!(achievements.is_unlocked(AchievementId::MissionsCompleted5));
  achievements.reset();
  assert!(!achievements.is_unlocked(AchievementId::MissionsCompleted5));
  achievements.observe_mission(&winning_mission(206));
  assert!(!achievements.is_unlocked(AchievementId::MissionsCompleted5));
  let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn duplicate_events_notify_provider_only_once_across_reload() {
  use std::sync::{Arc, Mutex};

  struct Provider(Arc<Mutex<Vec<AchievementId>>>);
  impl AchievementProvider for Provider {
    fn unlock(&mut self, id: AchievementId) {
      self.0.lock().unwrap().push(id);
    }
  }

  let dir = std::env::temp_dir().join(format!(
    "skyshield-game-achievements-provider-{}",
    std::process::id()
  ));
  let _ = std::fs::remove_dir_all(&dir);
  let path = dir.join("achievements.json");
  let stats = MissionStats::default();
  let events = Arc::new(Mutex::new(Vec::new()));
  let mission = winning_mission(4);
  let mut achievements = Achievements::new(Some(path.clone()), &stats);
  achievements.set_provider(Box::new(Provider(events.clone())));
  achievements.observe_mission(&mission);
  let first = events.lock().unwrap().clone();
  achievements.observe_mission(&mission);
  let mut reloaded = Achievements::new(Some(path), &stats);
  reloaded.set_provider(Box::new(Provider(events.clone())));
  reloaded.observe_mission(&mission);
  assert!(!first.is_empty());
  assert_eq!(*events.lock().unwrap(), first);
  let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn migration_uses_recorded_totals_without_notifications_or_duplicates() {
  let mut stats = MissionStats::default();
  let mission = winning_mission(2);
  assert!(stats.record(&mission));
  let mut achievements = Achievements::new(None, &stats);
  assert!(achievements.is_unlocked(AchievementId::FirstVictory));
  assert!(!achievements.is_unlocked(AchievementId::FlawlessVictory));
  assert!(!achievements.is_unlocked(AchievementId::FirstAttemptTarget));
  assert_eq!(achievements.notification(Instant::now()), None);
  achievements.observe_mission(&mission);
  assert_eq!(achievements.victories(), 1);
  assert_eq!(achievements.targets_destroyed(), 1);
}

#[test]
fn reconciles_unseen_stats_once_without_inventing_history() {
  let dir = std::env::temp_dir().join(format!(
    "skyshield-game-achievements-reconcile-{}",
    std::process::id()
  ));
  let _ = std::fs::remove_dir_all(&dir);
  let path = dir.join("achievements.json");
  let mut stats = MissionStats::default();
  let achievements = Achievements::new(Some(path.clone()), &stats);
  let mut mission = MissionState::seeded(
    MissionConfig::preset(Level::Easy),
    MissionLimits::bundled(),
    51,
    42,
  )
  .unwrap();
  let now = Instant::now();
  mission.start(now);
  mission.guess(mission.round().secret, now);
  mission.complete_hit(now);
  stats.record(&mission);
  drop(achievements);

  let mut recovered = Achievements::new(Some(path.clone()), &stats);
  assert_eq!(recovered.targets_destroyed(), 1);
  assert_eq!(recovered.victories(), 1);
  assert_eq!(recovered.victory_streak(), 0);
  assert!(!recovered.is_unlocked(AchievementId::MissionsCompleted5));
  assert!(recovered.is_unlocked(AchievementId::FirstVictory));
  assert!(!recovered.is_unlocked(AchievementId::FlawlessVictory));
  assert!(!recovered.is_unlocked(AchievementId::LastAttemptVictory));
  assert_eq!(recovered.notification(now), None);
  recovered.observe_mission(&mission);
  drop(recovered);
  let recovered = Achievements::new(Some(path), &stats);
  assert_eq!(recovered.targets_destroyed(), 1);
  assert_eq!(recovered.victories(), 1);
  let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn reset_does_not_reimport_old_stats_after_restart() {
  let dir = std::env::temp_dir().join(format!(
    "skyshield-game-achievements-reset-reconcile-{}",
    std::process::id()
  ));
  let _ = std::fs::remove_dir_all(&dir);
  let path = dir.join("achievements.json");
  let mut stats = MissionStats::default();
  stats.record(&winning_mission(61));
  let mut achievements = Achievements::new(Some(path.clone()), &stats);
  achievements.reset();
  let mut recovered = Achievements::new(Some(path.clone()), &stats);
  assert_eq!(recovered.victories(), 0);
  assert!(!recovered.is_unlocked(AchievementId::FirstVictory));
  stats.record(&winning_mission(62));
  recovered = Achievements::new(Some(path), &stats);
  assert_eq!(recovered.victories(), 1);
  assert_eq!(recovered.targets_destroyed(), 1);
  let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn explicit_abandonment_resets_streak_once_and_persists() {
  let dir = std::env::temp_dir().join(format!(
    "skyshield-game-achievements-abandon-{}",
    std::process::id()
  ));
  let _ = std::fs::remove_dir_all(&dir);
  let path = dir.join("achievements.json");
  let stats = MissionStats::default();
  let mut achievements = Achievements::new(Some(path.clone()), &stats);
  achievements.observe_mission(&winning_mission(10));
  let mut abandoned = MissionState::seeded(
    MissionConfig::preset(Level::Easy),
    MissionLimits::bundled(),
    11,
    42,
  )
  .unwrap();
  abandoned.abandon(Instant::now());
  achievements.observe_mission(&abandoned);
  assert_eq!(achievements.victory_streak(), 0);
  achievements.observe_mission(&winning_mission(12));
  achievements.observe_mission(&abandoned);
  assert_eq!(achievements.victory_streak(), 1);
  let reloaded = Achievements::new(Some(path), &stats);
  assert_eq!(reloaded.victory_streak(), 1);
  let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn launch_notification_and_reset_are_explicit() {
  let mut achievements = Achievements::new(None, &MissionStats::default());
  for _ in 0..100 {
    achievements.record_launch();
  }
  let now = Instant::now();
  assert_eq!(
    achievements.notification(now),
    Some(AchievementId::GameLaunched100)
  );
  assert_eq!(
    achievements.notification(now + Duration::from_secs(4)),
    Some(AchievementId::GameLaunched100)
  );
  assert_eq!(
    achievements.notification(now + Duration::from_secs(5)),
    None
  );
  achievements.reset();
  assert_eq!(achievements.launches(), 0);
  assert!(!achievements.is_unlocked(AchievementId::GameLaunched100));
}

#[test]
fn android_launch_identity_and_count_survive_reload_and_reset() {
  let dir = std::env::temp_dir().join(format!(
    "skyshield-game-achievements-android-launch-{}",
    std::process::id()
  ));
  let _ = std::fs::remove_dir_all(&dir);
  let path = dir.join("achievements.json");
  let stats = MissionStats::default();
  let mut achievements = Achievements::new(Some(path.clone()), &stats);
  achievements.record_android_launch(1);
  achievements.record_android_launch(1);
  assert_eq!(achievements.launches(), 1);
  drop(achievements);

  let mut achievements = Achievements::new(Some(path.clone()), &stats);
  achievements.record_android_launch(1);
  assert_eq!(achievements.launches(), 1);
  achievements.record_android_launch(2);
  assert_eq!(achievements.launches(), 2);
  achievements.reset();
  drop(achievements);

  let mut achievements = Achievements::new(Some(path), &stats);
  achievements.record_android_launch(2);
  assert_eq!(achievements.launches(), 0);
  achievements.record_android_launch(3);
  assert_eq!(achievements.launches(), 1);
  let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn notifications_are_shown_sequentially() {
  let mut achievements = Achievements::new(None, &MissionStats::default());
  achievements.observe_mission(&winning_mission(3));
  let now = Instant::now();
  assert_eq!(
    achievements.notification(now),
    Some(AchievementId::FirstContact)
  );
  assert_eq!(
    achievements.notification(now + NOTIFICATION_DURATION),
    Some(AchievementId::FirstAttemptTarget)
  );
  assert_eq!(
    achievements.notification(now + NOTIFICATION_DURATION * 2),
    Some(AchievementId::FirstVictory)
  );
}
