use super::*;

// Tests write to their own files; never the player's real stats.
fn app() -> AppState {
  AppState::with_paths(
    Screen::Menu { selected: 0 },
    temp_path("settings.json"),
    temp_path("stats.json"),
  )
}

fn temp_path(name: &str) -> Option<PathBuf> {
  let test = std::thread::current().name().unwrap_or("test").to_string();
  let dir = std::env::temp_dir().join(format!("guess-game-sonar-tests-{}", std::process::id()));
  Some(dir.join(format!("{test}-{name}")))
}

#[test]
fn saves_go_to_the_injected_paths() {
  crate::i18n::apply(Some(crate::i18n::Lang::En));
  let mut app = app();
  app.start_game(Level::Easy);
  let secret = match &app.screen {
    Screen::Playing { state, .. } => state.secret,
    _ => unreachable!(),
  };
  app.guess(secret);
  let stats_path = app.stats_path.clone().expect("test paths are injected");
  assert!(stats_path.exists());
  assert_eq!(PlayerStats::load(&stats_path).by_level["Easy"].games_won, 1);

  app.reset_stats();
  assert!(app.stats.by_level.is_empty());
  assert!(PlayerStats::load(&stats_path).by_level.is_empty());
}

#[test]
fn wrong_guess_keeps_round_running_and_reports_feedback() {
  crate::i18n::apply(Some(crate::i18n::Lang::En));
  let mut app = app();
  app.start_game(Level::Medium);
  let secret = match &app.screen {
    Screen::Playing { state, .. } => state.secret,
    _ => unreachable!(),
  };
  let guess = if secret == 1 { 2 } else { 1 };
  assert!(app.guess(guess).is_some());
  let Screen::Playing { state, message, .. } = &app.screen else {
    unreachable!()
  };
  assert_eq!(state.attempts, 1);
  assert!(!message.is_empty());
  assert_ne!(*message, t!("play.start_medium").to_string());
}

#[test]
fn guess_effect_moves_from_previous_bounds_and_resets_on_replay() {
  let mut app = AppState::with_paths(Screen::Menu { selected: 0 }, None, None);
  app.start_game(Level::Easy);
  let Screen::Playing { state, .. } = &mut app.screen else {
    unreachable!()
  };
  state.secret = 5;

  assert!(matches!(app.guess(4), Some(GuessResult::TooLow)));
  assert!(app.guess(4).is_none());
  assert!(matches!(app.guess(0), Some(GuessResult::OutOfRange)));
  let Screen::Playing { state, .. } = &app.screen else {
    unreachable!()
  };
  assert_eq!(app.range_track(state, Some(0.0)), (0.0, 1.0));
  let (left, right) = app.range_track(state, Some(0.25));
  assert!(left > 0.0 && left < state.track_pos(5));
  assert_eq!(right, 1.0);
  assert_eq!(app.range_track(state, None), (state.track_pos(5), 1.0));

  app.guess_effect.as_mut().unwrap().started -= GUESS_EFFECT_DURATION;
  assert!(app.guess_effect_progress(state).is_none());
  app.replay();
  assert!(app.guess_effect.is_none());
}

#[test]
fn rapid_guesses_continue_from_the_displayed_range() {
  let mut app = AppState::with_paths(Screen::Menu { selected: 0 }, None, None);
  app.start_game(Level::Easy);
  let Screen::Playing { state, .. } = &mut app.screen else {
    unreachable!()
  };
  state.secret = 8;
  let now = Instant::now();

  assert!(matches!(app.guess_at(3, now), Some(GuessResult::TooLow)));
  let Screen::Playing { state, .. } = &app.screen else {
    unreachable!()
  };
  let displayed = app.range_track(state, Some(0.25));
  assert!(displayed.0 < state.track_pos(4));

  let next = now + GUESS_EFFECT_DURATION / 4;
  assert!(matches!(app.guess_at(6, next), Some(GuessResult::TooLow)));
  let Screen::Playing { state, .. } = &app.screen else {
    unreachable!()
  };
  assert_eq!(app.range_track(state, Some(0.0)), displayed);
  assert_eq!(app.range_track(state, None), (state.track_pos(7), 1.0));
}

#[test]
fn replay_keeps_custom_level_key() {
  let mut app = app();
  app.start_custom_game(10, 20, Some(3));
  for n in 10..=20 {
    let won = matches!(app.guess(n), Some(GuessResult::Won { .. }));
    if won {
      break;
    }
  }
  app.replay();
  let Screen::Playing {
    level_key, state, ..
  } = &app.screen
  else {
    unreachable!()
  };
  assert_eq!(level_key, CUSTOM_KEY);
  assert_eq!((state.min, state.max), (10, 20));
}

#[test]
fn panel_transitions_reverse_on_back_and_settle_at_the_destination() {
  let transition = |target| Transition {
    started: Instant::now() - PANEL_DURATION,
    target,
  };
  let menu = Screen::Menu { selected: 0 };
  let stats = transition(Screen::Stats);
  assert_eq!(stats.panel_frame(&menu, Duration::ZERO), Some((1.0, 0.0)));
  assert_eq!(
    stats.panel_frame(&menu, PANEL_DURATION / 2),
    Some((1.0, 0.5))
  );
  assert!(stats.is_finished(&menu));
  assert_eq!(
    transition(Screen::Settings).panel_frame(&Screen::Stats, PANEL_DURATION),
    Some((1.0, 1.0))
  );
  assert_eq!(
    stats.panel_frame(&Screen::Settings, PANEL_DURATION * 2),
    Some((-1.0, 1.0))
  );
  let back = transition(menu);
  assert_eq!(
    back.panel_frame(&Screen::Stats, Duration::ZERO),
    Some((-1.0, 0.0))
  );
  assert!(
    back
      .panel_frame(&Screen::Menu { selected: 0 }, Duration::ZERO)
      .is_none()
  );
}

#[test]
fn settings_return_keeps_current_screen_for_the_transition() {
  let mut app = app();
  app.screen = Screen::Stats;
  app.remember_settings_return();
  // The screen must not change yet: the transition animates from it.
  assert!(matches!(app.screen, Screen::Stats));
  assert!(matches!(app.settings_return, Some(Screen::Stats)));
  assert!(matches!(
    app.take_settings_return(Screen::Menu { selected: 0 }),
    Screen::Stats
  ));
  assert!(app.settings_return.is_none());
}

#[test]
fn out_of_range_guess_does_not_count_as_attempt() {
  let mut app = app();
  app.start_game(Level::Medium);
  assert!(app.guess(0).is_some());
  let Screen::Playing { state, .. } = &app.screen else {
    unreachable!()
  };
  assert_eq!(state.attempts, 0);
}
