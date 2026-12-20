use super::*;
use std::collections::HashSet;

const LIMITS: MissionLimits = MissionLimits {
  max_targets: 48,
  damage_variants: 48,
};

fn exact(target_count: usize, attempt_budget: Option<usize>) -> MissionConfig {
  MissionConfig {
    level: None,
    min: 255,
    max: 255,
    target_count,
    attempt_budget,
    movement: Movement::Still,
    time_limit: None,
  }
}

#[test]
fn last_attempt_wins_only_when_all_targets_are_hit() {
  let now = Instant::now();
  for (targets, expected) in [(1, Outcome::Won), (2, Outcome::AttemptsExhausted)] {
    let mut mission = MissionState::seeded(exact(targets, Some(1)), LIMITS, 3, 0).unwrap();
    assert_eq!(mission.guess(255, now), None);
    mission.start(now);
    assert_eq!(mission.guess(254, now), None);
    assert_eq!(mission.guess(255, now), Some(Feedback::Hit));
    assert_eq!(mission.guess(255, now), None);
    mission.complete_hit(now);
    assert_eq!(mission.history().len(), 1);
    assert_eq!(mission.hits(), 1);
    assert_eq!(mission.phase(), Phase::Finished(expected));
  }
}

#[test]
fn ranges_and_choices_are_inclusive_and_reset_per_target() {
  let config = MissionConfig {
    min: 0,
    max: 255,
    ..exact(2, None)
  };
  let mut mission = MissionState::seeded(config, LIMITS, 3, 1).unwrap();
  let now = Instant::now();
  mission.start(now);
  let secret = mission.round().secret;
  assert!((1..255).contains(&secret));
  for (number, feedback) in [
    (secret - 1, Feedback::Higher),
    (secret + 1, Feedback::Lower),
  ] {
    assert_eq!(mission.guess(number, now), Some(feedback));
    assert_eq!(mission.guess(number, now), None);
    let round = mission.round();
    assert!((round.min_bound..=round.max_bound).contains(&secret));
    let choices = round.current_buttons();
    assert!(choices.contains(&secret));
    assert!(choices.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(choices.len() <= 20);
    assert!(
      choices
        .iter()
        .all(|n| (round.min_bound..=round.max_bound).contains(n))
    );
  }
  assert_eq!(mission.round().current_buttons(), &[secret]);
  assert_eq!(mission.guess(secret, now), Some(Feedback::Hit));
  mission.complete_hit(now);
  assert_eq!(mission.target_index(), 1);
  assert_eq!(
    (mission.round().min_bound, mission.round().max_bound),
    (0, 255)
  );
  assert!(mission.round().guesses.is_empty());
  assert_eq!(mission.history().len(), 3);
  assert_eq!(mission.attempts_remaining(), None);
}

#[test]
fn clock_starts_after_intro_pauses_and_rejects_input_at_deadline() {
  let second = Duration::from_secs(1);
  let config = MissionConfig {
    time_limit: Some(second),
    ..exact(1, None)
  };
  let start = Instant::now() + second;
  let mut mission = MissionState::seeded(config, LIMITS, 3, 0).unwrap();
  mission.tick(start);
  assert_eq!(mission.phase(), Phase::Intro);
  mission.start(start);
  mission.pause(start + second / 2);
  assert_eq!(mission.guess(255, start + second), None);
  mission.resume(start + second);
  let deadline = start + second + second / 2;
  mission.start(deadline);
  assert_eq!(mission.guess(255, deadline), None);
  mission.complete_hit(deadline);
  assert_eq!(mission.phase(), Phase::Finished(Outcome::TimeExpired));
  assert!(mission.history().is_empty());
}

#[test]
fn a_committed_final_hit_survives_animation_past_deadline() {
  let second = Duration::from_secs(1);
  let config = MissionConfig {
    time_limit: Some(second),
    ..exact(1, Some(1))
  };
  let now = Instant::now();
  let mut mission = MissionState::seeded(config, LIMITS, 3, 0).unwrap();
  mission.start(now);
  assert_eq!(mission.guess(255, now + second / 2), Some(Feedback::Hit));
  mission.tick(now + second);
  mission.complete_hit(now + second);
  mission.abandon(now + second);
  assert_eq!(mission.phase(), Phase::Finished(Outcome::Won));
}

#[test]
fn damage_deck_is_unique_and_capacity_is_configurable() {
  let mut mission = MissionState::seeded(exact(48, None), LIMITS, 3, 0).unwrap();
  let now = Instant::now();
  mission.start(now);
  for _ in 0..48 {
    assert_eq!(mission.guess(255, now), Some(Feedback::Hit));
    mission.complete_hit(now);
  }
  assert_eq!(
    mission.damage_ids().flatten().collect::<HashSet<_>>().len(),
    48
  );
  for limits in [
    MissionLimits {
      max_targets: 8,
      ..LIMITS
    },
    MissionLimits {
      damage_variants: 8,
      ..LIMITS
    },
  ] {
    assert!(matches!(
      MissionState::seeded(exact(9, None), limits, 3, 0),
      Err(ConfigError::TargetCount)
    ));
  }
}

#[test]
fn seeded_presets_are_playable_with_median_candidates() {
  let now = Instant::now();
  for level in Level::ALL {
    let config = MissionConfig::preset(level);
    let mut wins = 0;
    let mut total_attempts = 0;
    for seed in 0..1_000 {
      let mut mission = MissionState::seeded(config, LIMITS, 3, seed).unwrap();
      mission.start(now);
      while mission.phase() == Phase::Playing {
        let choices = mission.round().current_buttons();
        if mission.guess(choices[choices.len() / 2], now) == Some(Feedback::Hit) {
          mission.complete_hit(now);
        }
      }
      wins += usize::from(mission.phase() == Phase::Finished(Outcome::Won));
      total_attempts += mission.history().len();
    }
    println!(
      "{}: {wins}/1000 wins; mean attempts {:.2}",
      level.stat_key(),
      total_attempts as f64 / 1000.0
    );
    assert!(wins >= 900);
  }
}
