use super::*;

fn state_with(secret: u8, min: u8, max: u8) -> GameState {
  let mut state = GameState {
    secret,
    min,
    max,
    min_bound: min,
    max_bound: max,
    attempts: 0,
    guesses: Vec::new(),
    max_attempts: None,
    hint_used: false,
    hint_text: None,
    buttons: Vec::new(),
  };
  state.buttons = state.build_buttons();
  state
}

fn limited_state(secret: u8, min: u8, max: u8, limit: usize) -> GameState {
  let mut state = state_with(secret, min, max);
  state.max_attempts = Some(limit);
  state
}

#[test]
fn max_attempts_per_level() {
  assert_eq!(Level::Easy.max_attempts(), None);
  assert_eq!(Level::Medium.max_attempts(), Some(10));
  assert_eq!(Level::Hard.max_attempts(), Some(10));
  assert_eq!(Level::Extreme.max_attempts(), Some(5));
}

#[test]
fn restart_keeps_custom_bounds_and_attempts() {
  let mut state = limited_state(50, 20, 80, 3);
  state.guess(40);
  state.guess(50);
  let fresh = state.restart();
  assert_eq!((fresh.min, fresh.max), (20, 80));
  assert_eq!(fresh.max_attempts, Some(3));
  assert!(fresh.attempts == 0 && fresh.guesses.is_empty());
  assert!((20..=80).contains(&fresh.secret));
}

#[test]
fn lost_on_final_wrong_guess() {
  let mut state = limited_state(50, 1, 100, 2);
  assert_eq!(state.guess(10), GuessResult::TooLow);
  assert!(!state.lost());
  assert_eq!(
    state.guess(90),
    GuessResult::Lost {
      secret: 50,
      attempts: 2
    }
  );
  assert!(state.lost());
  assert!(!state.won());
}

#[test]
fn won_on_final_try_is_a_win() {
  let mut state = limited_state(50, 1, 100, 2);
  assert_eq!(state.guess(10), GuessResult::TooLow);
  assert_eq!(state.guess(50), GuessResult::Won { attempts: 2 });
  assert!(state.won());
  assert!(!state.lost());
}

#[test]
fn unlimited_level_never_loses() {
  let mut state = state_with(50, 1, 100);
  for n in 1..=100u8 {
    let result = state.guess(n);
    assert!(!matches!(result, GuessResult::Lost { .. }));
  }
  assert!(!state.lost());
}

#[test]
fn duplicate_guess_does_not_consume_try() {
  let mut state = limited_state(50, 1, 100, 2);
  state.guess(10);
  state.guess(10);
  assert_eq!(state.attempts, 1);
  assert!(!state.lost());
}

#[test]
fn new_state_carries_level_limit() {
  assert_eq!(GameState::new(Level::Medium).max_attempts, Some(10));
  assert_eq!(GameState::new(Level::Hard).max_attempts, Some(10));
  assert_eq!(GameState::new(Level::Extreme).max_attempts, Some(5));
  assert_eq!(GameState::new(Level::Easy).max_attempts, None);
}

#[test]
fn guess_out_of_range_does_not_change_state() {
  let mut state = state_with(5, 1, 10);
  assert_eq!(state.guess(0), GuessResult::OutOfRange);
  assert_eq!(state.guess(11), GuessResult::OutOfRange);
  assert_eq!(state.attempts, 0);
  assert!(state.guesses.is_empty());
}

#[test]
fn guess_too_high_records_attempt() {
  let mut state = state_with(5, 1, 10);
  assert_eq!(state.guess(8), GuessResult::TooHigh);
  assert_eq!(state.attempts, 1);
  assert_eq!(state.guesses, vec![8]);
}

#[test]
fn guess_too_low_records_attempt() {
  let mut state = state_with(5, 1, 10);
  assert_eq!(state.guess(3), GuessResult::TooLow);
  assert_eq!(state.attempts, 1);
  assert_eq!(state.guesses, vec![3]);
}

#[test]
fn guesses_are_newest_first() {
  let mut state = state_with(10, 1, 20);
  state.guess(3);
  state.guess(5);
  assert_eq!(state.guesses, vec![5, 3]);
}

#[test]
fn guess_won_reports_attempt_count() {
  let mut state = state_with(5, 1, 10);
  assert_eq!(state.guess(5), GuessResult::Won { attempts: 1 });
  assert_eq!(state.attempts, 1);
}

#[test]
fn duplicate_guess_does_not_count_twice() {
  let mut state = state_with(5, 1, 10);
  assert_eq!(state.guess(8), GuessResult::TooHigh);
  assert_eq!(state.guess(8), GuessResult::TooHigh);
  assert_eq!(state.attempts, 1);
  assert_eq!(state.guesses, vec![8]);
}

#[test]
fn secret_is_always_in_range() {
  for _ in 0..100 {
    let state = GameState::new(Level::Easy);
    assert!(state.secret >= state.min && state.secret <= state.max);
  }
  for _ in 0..100 {
    let state = GameState::new(Level::Hard);
    assert!(state.secret >= state.min && state.secret <= state.max);
  }
}

#[test]
fn level_ranges_are_expected() {
  assert_eq!(Level::Easy.min(), 1);
  assert_eq!(Level::Easy.max(), 10);
  assert_eq!(Level::Medium.max(), 50);
  assert_eq!(Level::Hard.max(), 100);
}

#[test]
fn easy_buttons_are_fixed_one_to_ten() {
  let state = state_with(5, 1, 10);
  assert_eq!(state.current_buttons(), (1..=10).collect::<Vec<_>>());
}

#[test]
fn wide_buttons_are_ten_unique_in_range_with_secret() {
  for hit in [Level::Medium, Level::Hard] {
    let mut state = GameState::new(hit);
    for _ in 0..50 {
      let buttons = state.current_buttons();
      let expected = if matches!(hit, Level::Hard) { 20 } else { 10 };
      assert_eq!(buttons.len(), expected);
      let mut sorted = buttons.to_vec();
      sorted.sort_unstable();
      sorted.dedup();
      assert_eq!(sorted.len(), expected);
      assert!(buttons.contains(&state.secret));
      assert!(buttons.iter().all(|n| *n >= state.min && *n <= state.max));
      let _ = state.guess(state.secret);
    }
  }
}

#[test]
fn wide_buttons_exclude_guessed_numbers() {
  let mut state = state_with(25, 1, 50);
  let victim = *state
    .current_buttons()
    .iter()
    .find(|n| **n != state.secret)
    .unwrap();
  state.guess(victim);
  assert!(!state.current_buttons().contains(&victim));
}

#[test]
fn easy_buttons_stay_fixed_after_guesses() {
  let mut state = state_with(5, 1, 10);
  state.guess(3);
  state.guess(7);
  assert_eq!(state.current_buttons(), (1..=10).collect::<Vec<_>>());
}

#[test]
fn wide_buttons_stay_valid_after_many_wrong_guesses() {
  let mut state = state_with(50, 1, 100);
  for n in 1..=40u8 {
    state.guess(n);
  }
  let buttons = state.current_buttons();
  assert_eq!(buttons.len(), 20);
  assert!(buttons.contains(&state.secret));
  for n in &state.guesses {
    assert!(!buttons.contains(n), "{n} must not be offered again");
  }
  let mut sorted = buttons.to_vec();
  sorted.sort_unstable();
  sorted.dedup();
  assert_eq!(sorted.len(), buttons.len());
}

#[test]
fn buttons_shrink_when_few_candidates_remain() {
  let mut state = state_with(20, 1, 20);
  for n in 1..=15u8 {
    state.guess(n);
  }
  assert_eq!(state.current_buttons(), vec![16, 17, 18, 19, 20]);
}

#[test]
fn bounds_and_proximity_update_on_guesses() {
  let mut state = state_with(50, 1, 100);
  assert_eq!(state.proximity(), Proximity::Ready);
  assert_eq!((state.min_bound, state.max_bound), (1, 100));
  assert_eq!(state.narrowed_pct(), 0);

  state.guess(20);
  assert_eq!((state.min_bound, state.max_bound), (21, 100));
  assert_eq!(state.proximity(), Proximity::Cold);
  assert_eq!(state.last_direction(), Some(GuessDirection::Low));

  state.guess(60);
  assert_eq!((state.min_bound, state.max_bound), (21, 59));
  assert_eq!(state.proximity(), Proximity::Warm);
  assert_eq!(state.last_direction(), Some(GuessDirection::High));

  state.guess(49);
  assert_eq!((state.min_bound, state.max_bound), (50, 59));
  assert_eq!(state.proximity(), Proximity::Hot);

  state.guess(50);
  assert!(state.won());
  assert_eq!((state.min_bound, state.max_bound), (50, 50));
  assert_eq!(state.proximity(), Proximity::Win);
  assert_eq!(state.narrowed_pct(), 100);
}

#[test]
fn custom_mode_clamps_and_plays() {
  let state = GameState::new_custom(50, 40, Some(0));
  assert_eq!(state.min, 50);
  assert_eq!(state.max, 51);
  assert_eq!(state.max_attempts, Some(1));
  assert!(state.secret >= 50 && state.secret <= 51);
}

#[test]
fn custom_mode_uses_the_whole_u8_range() {
  let state = GameState::new_custom(200, u8::MAX, Some(3));
  assert_eq!((state.min, state.max), (200, u8::MAX));
  assert!(state.secret >= 200);
}

#[test]
fn custom_mode_handles_a_single_value_range_at_the_top() {
  let mut state = GameState::new_custom(u8::MAX, u8::MAX, None);
  assert_eq!((state.min, state.max), (u8::MAX, u8::MAX));
  assert_eq!(state.current_buttons(), vec![u8::MAX]);
  assert_eq!(state.guess(u8::MAX), GuessResult::Won { attempts: 1 });
  assert!(state.won());
}

#[test]
fn track_pos_is_relative_to_min() {
  let state = state_with(150, 100, 200);
  assert_eq!(state.track_pos(100), 0.0);
  assert_eq!(state.track_pos(200), 1.0);
  assert_eq!(state.track_pos(150), 0.5);
}

#[test]
fn proximity_measures_against_range_width_not_max() {
  // 240..250: a guess 5 away is half the range, not hot.
  let mut state = state_with(245, 240, 250);
  assert_eq!(state.guess(250), GuessResult::TooHigh);
  assert_eq!(state.proximity(), Proximity::Cold);
}

#[test]
fn custom_setup_steps_stay_within_bounds() {
  assert_eq!(step_min(1, 100, Step::Down), 1);
  assert_eq!(step_min(4, 100, Step::Up), 9);
  assert_eq!(step_min(99, 100, Step::Up), 99);
  assert_eq!(step_min(250, u8::MAX, Step::Up), 254);
  assert_eq!(step_max(1, 100, Step::Down), 90);
  assert_eq!(step_max(95, 100, Step::Down), 96);
  assert_eq!(step_max(1, 250, Step::Up), u8::MAX);
  assert_eq!(step_max(1, u8::MAX, Step::Up), u8::MAX);
  assert_eq!(step_attempts(None, Step::Down), Some(20));
  assert_eq!(step_attempts(Some(1), Step::Down), None);
  assert_eq!(step_attempts(Some(3), Step::Down), Some(2));
  assert_eq!(step_attempts(None, Step::Up), Some(1));
  assert_eq!(step_attempts(Some(50), Step::Up), Some(50));
}

#[test]
fn custom_range_narrowing_uses_range_size() {
  let mut state = state_with(58, 50, 59);
  assert_eq!(state.narrowed_pct(), 0);
  state.guess(54);
  assert_eq!(state.narrowed_pct(), 50);
}

#[test]
fn hint_is_free_and_single_use() {
  let mut state = GameState::new(Level::Easy);
  state.secret = 4;
  assert!(!state.hint_used);
  let hint = state.use_hint().unwrap().to_string();
  assert!(hint.contains("EVEN") || hint.contains("парне"));
  assert!(state.hint_used);
  assert_eq!(state.attempts, 0);
  assert_eq!(state.use_hint(), None);
}

#[test]
fn stats_track_streaks_and_roundtrip() {
  let mut stats = PlayerStats::default();
  stats.record_win("Easy", 3);
  stats.record_win("Easy", 2);
  assert_eq!(stats.current_streak, 2);
  assert_eq!(stats.best_streak, 2);
  assert_eq!(stats.by_level["Easy"].best_attempts, Some(2));
  stats.record_loss("Easy");
  assert_eq!(stats.current_streak, 0);
  assert_eq!(stats.best_streak, 2);
  assert_eq!(stats.by_level["Easy"].win_rate_pct(), 66);

  let tmp = std::env::temp_dir().join("guess_game_sonar_test_stats.json");
  stats.save(&tmp);
  let loaded = PlayerStats::load(&tmp);
  assert_eq!(stats, loaded);
  let _ = std::fs::remove_file(tmp);
}
