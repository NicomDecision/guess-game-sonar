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
    assert_eq!(mission.guess(number, now), Some(feedback));
    let round = mission.round();
    assert!((round.min_bound..=round.max_bound).contains(&secret));
    let choices = round.current_buttons();
    assert!(choices.contains(&secret));
    assert!(choices.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(choices.len(), 20);
    assert!(choices.iter().all(|n| (round.min..=round.max).contains(n)));
  }
  assert_eq!(mission.round().current_buttons().len(), 20);
  assert_eq!(mission.guess(secret, now), Some(Feedback::Hit));
  mission.complete_hit(now);
  assert_eq!(mission.target_index(), 1);
  assert_eq!(
    (mission.round().min_bound, mission.round().max_bound),
    (0, 255)
  );
  assert!(mission.round().guesses.is_empty());
  assert_eq!(mission.history().len(), 5);
  assert_eq!(mission.attempts_remaining(), None);
}

#[test]
fn clock_starts_paused_and_rejects_input_at_deadline() {
  let second = Duration::from_secs(1);
  let config = MissionConfig {
    time_limit: Some(second),
    ..exact(1, None)
  };
  let start = Instant::now() + second;
  let mut mission = MissionState::seeded(config, LIMITS, 3, 0).unwrap();
  mission.tick(start);
  assert_eq!(mission.phase(), Phase::Playing);
  assert_eq!(mission.elapsed(start), Duration::ZERO);
  assert_eq!(mission.time_remaining(start), Some(second));
  assert_eq!(mission.guess(255, start), None);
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
  let mut models = [0usize; TARGET_MODELS];
  for (damage, model) in mission.damage_ids().zip(mission.target_models()) {
    let damage = damage.expect("all targets hit");
    assert_eq!(model, damage / (48 / TARGET_MODELS));
    models[model] += 1;
  }
  assert_eq!(models, [48 / TARGET_MODELS; TARGET_MODELS]);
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
fn seeded_preset_balance_simulation() {
  let now = Instant::now();
  for level in Level::ALL {
    let config = MissionConfig::preset(level);
    let mut wins = 0;
    let mut total_attempts = 0;
    for seed in 0..1_000 {
      let mut mission = MissionState::seeded(config, LIMITS, 3, seed).unwrap();
      mission.start(now);
      while mission.phase() == Phase::Playing {
        let round = mission.round();
        let midpoint = u16::from(round.min_bound) + u16::from(round.max_bound);
        let number = *round
          .current_buttons()
          .iter()
          .filter(|&&n| (round.min_bound..=round.max_bound).contains(&n))
          .min_by_key(|&&n| (2 * u16::from(n)).abs_diff(midpoint))
          .unwrap();
        if mission.guess(number, now) == Some(Feedback::Hit) {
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
  }
}

#[test]
fn preset_limits_match_requested_balance() {
  for (level, targets, budget, seconds) in [
    (Level::Easy, 1, None, None),
    (Level::Medium, 3, Some(24), Some(180)),
    (Level::Hard, 5, Some(15), Some(120)),
    (Level::Extreme, 10, Some(20), Some(90)),
  ] {
    let config = MissionConfig::preset(level);
    assert_eq!(config.target_count, targets);
    assert_eq!(config.attempt_budget, budget);
    assert_eq!(config.time_limit, seconds.map(Duration::from_secs));
    let mut mission = MissionState::seeded(config, LIMITS, 0, 4).unwrap();
    let now = Instant::now();
    mission.start(now);
    let count = if matches!(level, Level::Easy) { 10 } else { 20 };
    for _ in 0..3 {
      let round = mission.round();
      assert_eq!(round.current_buttons().len(), count);
      assert!(round.current_buttons().contains(&round.secret));
      let wrong = if round.secret == config.min {
        config.max
      } else {
        config.min
      };
      assert!(mission.guess(wrong, now).is_some());
    }
  }
}

#[test]
fn repeated_wrong_guesses_cost_extra_only_on_hard_and_extreme_and_reset_per_target() {
  let now = Instant::now();
  for level in Level::ALL {
    let config = MissionConfig {
      min: 1,
      max: 2,
      target_count: 2,
      attempt_budget: Some(10),
      time_limit: None,
      ..MissionConfig::preset(level)
    };
    let mut mission = MissionState::seeded(config, LIMITS, 0, 4).unwrap();
    mission.start(now);
    let wrong = if mission.round().secret == 1 { 2 } else { 1 };
    assert_ne!(mission.guess(wrong, now), None);
    assert!(!mission.history().last().unwrap().penalty);
    assert_ne!(mission.guess(wrong, now), None);
    let extra = usize::from(matches!(level, Level::Hard | Level::Extreme));
    assert_eq!(mission.history().last().unwrap().penalty, extra == 1);
    assert_eq!(mission.attempts_remaining(), Some(8 - extra));
    assert_eq!(mission.round().guesses, vec![wrong, wrong]);
    let secret = mission.round().secret;
    mission.guess(secret, now);
    mission.complete_hit(now);
    let wrong = if mission.round().secret == 1 { 2 } else { 1 };
    mission.guess(wrong, now);
    assert!(!mission.history().last().unwrap().penalty);
    assert_eq!(mission.attempts_remaining(), Some(6 - extra));
  }
}

#[test]
fn repeated_penalty_saturates_remaining_budget() {
  let now = Instant::now();
  let config = MissionConfig {
    min: 1,
    max: 2,
    target_count: 1,
    attempt_budget: Some(2),
    time_limit: None,
    ..MissionConfig::preset(Level::Hard)
  };
  let mut mission = MissionState::seeded(config, LIMITS, 0, 4).unwrap();
  mission.start(now);
  let wrong = if mission.round().secret == 1 { 2 } else { 1 };
  mission.guess(wrong, now);
  mission.guess(wrong, now);
  assert_eq!(mission.attempts_remaining(), Some(0));
  assert_eq!(mission.phase(), Phase::Finished(Outcome::AttemptsExhausted));
}
