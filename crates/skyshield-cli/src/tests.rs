use super::*;
use ratatui::{Terminal, backend::TestBackend, style::Modifier};
use skyshield_core::game::mission::{Feedback, MissionLimits, MissionState, Movement};

fn playing(config: MissionConfig) -> Screen {
  let mut state = MissionState::seeded(config, MissionLimits::bundled(), 45, 1).unwrap();
  state.start(Instant::now());
  Screen::Mission(Box::new(Mission::from_state(state)))
}

fn state(screen: &Screen) -> &MissionState {
  let Screen::Mission(mission) = screen else {
    unreachable!()
  };
  &mission.state
}

fn test_key(screen: &mut Screen, stats: &mut MissionStats, code: KeyCode) -> KeyAction {
  handle_key(screen, stats, &mut Settings::default(), None, None, code)
}

fn type_and_enter(screen: &mut Screen, stats: &mut MissionStats, n: u8) -> KeyAction {
  for ch in n.to_string().chars() {
    test_key(screen, stats, KeyCode::Char(ch));
  }
  test_key(screen, stats, KeyCode::Enter)
}

fn draw_screen(screen: &Screen, mode: DisplayMode, width: u16, height: u16) -> TestBackend {
  let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
  terminal
    .draw(|frame| {
      draw(
        frame,
        screen,
        &MissionStats::default(),
        &Settings::default(),
        mode,
        false,
      )
    })
    .unwrap();
  terminal.backend().clone()
}

fn rows(backend: &TestBackend) -> Vec<String> {
  let buffer = backend.buffer();
  (0..buffer.area.height)
    .map(|y| {
      (0..buffer.area.width)
        .map(|x| buffer[(x, y)].symbol())
        .collect()
    })
    .collect()
}

#[test]
fn typed_guess_outside_choices_is_accepted() {
  let mut screen = playing(MissionConfig::preset(Level::Medium));
  let mut stats = MissionStats::default();
  let round = state(&screen).round();
  let guess = (round.min_bound..=round.max_bound)
    .find(|n| !round.current_buttons().contains(n))
    .unwrap();
  type_and_enter(&mut screen, &mut stats, guess);
  assert_eq!(state(&screen).history()[0].number, guess);
  assert_eq!(state(&screen).attempts_remaining(), Some(34));
}

#[test]
fn invalid_input_and_hint_key_do_not_consume_attempts() {
  let mut screen = playing(MissionConfig::preset(Level::Medium));
  let mut stats = MissionStats::default();
  test_key(&mut screen, &mut stats, KeyCode::Char('x'));
  test_key(&mut screen, &mut stats, KeyCode::Enter);
  test_key(&mut screen, &mut stats, KeyCode::Char('h'));
  type_and_enter(&mut screen, &mut stats, 100);
  assert!(state(&screen).history().is_empty());
  let round = state(&screen).round();
  let guess = if round.secret > round.min {
    round.min
  } else {
    round.max
  };
  let miss = if guess < round.secret {
    Cue::Low
  } else {
    Cue::High
  };
  assert!(
    matches!(type_and_enter(&mut screen, &mut stats, guess), KeyAction::Play(cue) if cue == miss)
  );
  assert!(matches!(
    type_and_enter(&mut screen, &mut stats, guess),
    KeyAction::Play(cue) if cue == miss
  ));
  assert_eq!(state(&screen).history().len(), 2);
  assert_eq!(state(&screen).attempts_remaining(), Some(33));
}

#[test]
fn hits_advance_immediately_and_share_the_attempt_budget() {
  let mut screen = playing(MissionConfig::preset(Level::Medium));
  let mut stats = MissionStats::default();
  let first = state(&screen).round().secret;
  assert!(matches!(
    type_and_enter(&mut screen, &mut stats, first),
    KeyAction::Play(Cue::Hit)
  ));
  assert_eq!(state(&screen).phase(), Phase::Playing);
  assert_eq!(state(&screen).target_index(), 1);
  assert_eq!(state(&screen).hits(), 1);
  assert_eq!(state(&screen).attempts_remaining(), Some(34));
  assert_eq!(state(&screen).history()[0].feedback, Feedback::Hit);
  assert_eq!(stats.totals(None).completed(), 0);
  for cue in [Cue::Hit, Cue::Win] {
    let secret = state(&screen).round().secret;
    assert!(
      matches!(type_and_enter(&mut screen, &mut stats, secret), KeyAction::Play(actual) if actual == cue)
    );
  }
  assert_eq!(state(&screen).phase(), Phase::Finished(Outcome::Won));
  assert_eq!(stats.totals(Some("Medium")).won, 1);
  assert!(!stats.record(state(&screen)));
  test_key(&mut screen, &mut stats, KeyCode::Enter);
  assert_eq!(state(&screen).phase(), Phase::Playing);
  assert_eq!(state(&screen).config().stat_key(), "Medium");
  assert_eq!(state(&screen).attempts_remaining(), Some(35));
}

#[test]
fn partial_loss_is_rendered_recorded_once_and_retries_same_config() {
  let config = MissionConfig {
    level: None,
    min: 17,
    max: 19,
    target_count: 2,
    attempt_budget: Some(1),
    time_limit: Some(Duration::from_secs(60)),
    movement: Movement::OnMiss,
  };
  let mut screen = playing(config);
  let mut stats = MissionStats::default();
  let secret = state(&screen).round().secret;
  type_and_enter(&mut screen, &mut stats, secret);
  assert_eq!(
    state(&screen).phase(),
    Phase::Finished(Outcome::AttemptsExhausted)
  );
  assert_eq!(stats.totals(Some(CUSTOM_KEY)).best_hits, Some((1, 2)));
  assert_eq!(stats.totals(None).lost, 1);
  assert!(!stats.record(state(&screen)));
  let rendered = rows(&draw_screen(&screen, DisplayMode::for_test(false), 80, 24)).join("\n");
  assert!(rendered.contains(t!("mission.targets_hit", hits = 1, total = 2).as_ref()));
  assert!(rendered.contains("[X] [.]"));
  assert!(!rendered.contains("[>]"));

  test_key(&mut screen, &mut stats, KeyCode::Char('y'));
  let retry = state(&screen).config();
  assert_eq!(retry.stat_key(), CUSTOM_KEY);
  assert_eq!((retry.min, retry.max), (config.min, config.max));
  assert_eq!(retry.target_count, config.target_count);
  assert_eq!(retry.attempt_budget, config.attempt_budget);
  assert_eq!(retry.time_limit, config.time_limit);
  assert_eq!(retry.movement, config.movement);
  assert!(state(&screen).history().is_empty());
}

#[test]
fn expired_timer_does_not_accept_a_typed_hit() {
  let mut config = MissionConfig::preset(Level::Medium);
  config.time_limit = Some(Duration::from_secs(1));
  let start = Instant::now() - Duration::from_secs(2);
  let mut mission = Mission::new(config);
  mission.state.start(start);
  let mut screen = Screen::Mission(Box::new(mission));
  let mut stats = MissionStats::default();
  let secret = state(&screen).round().secret;
  assert!(matches!(
    type_and_enter(&mut screen, &mut stats, secret),
    KeyAction::Play(Cue::Fail)
  ));
  assert_eq!(
    state(&screen).phase(),
    Phase::Finished(Outcome::TimeExpired)
  );
  let rendered = rows(&draw_screen(&screen, DisplayMode::for_test(false), 80, 24)).join("\n");
  assert!(rendered.contains(t!("mission.time_expired").as_ref()));
  assert!(rendered.contains(t!("mission.time_remaining", time = "00:00").as_ref()));
  assert_eq!(stats.totals(None).lost, 1);
  assert!(state(&screen).history().is_empty());
}

#[test]
fn choices_render_in_five_columns_with_sprite_badges() {
  let screen = playing(MissionConfig::preset(Level::Hard));
  let rendered = rows(&draw_screen(&screen, DisplayMode::for_test(true), 80, 24));
  for group in state(&screen).round().current_buttons().chunks(5) {
    let expected = group
      .iter()
      .map(|n| format!("{n:>3}"))
      .collect::<Vec<_>>()
      .join(" ");
    assert!(rendered.iter().any(|row| row.contains(&expected)));
  }
  assert!(rendered.iter().any(|row| row.contains(['▀', '▄'])));
}

#[test]
fn narrow_ascii_layout_keeps_choices_and_input_without_color() {
  let mut screen = playing(MissionConfig::preset(Level::Medium));
  test_key(
    &mut screen,
    &mut MissionStats::default(),
    KeyCode::Char('7'),
  );
  let backend = draw_screen(&screen, DisplayMode::for_test(false), 18, 20);
  let rendered = rows(&backend);
  assert!(rendered.iter().any(|row| row.contains("[>]")));
  assert!(rendered[18].contains("> 7_"));
  for group in state(&screen).round().current_buttons().chunks(4) {
    let expected = group
      .iter()
      .map(|n| format!("{n:>3}"))
      .collect::<Vec<_>>()
      .join(" ");
    assert!(rendered.iter().any(|row| row.contains(&expected)));
  }
  assert!(
    backend
      .buffer()
      .content
      .iter()
      .all(|cell| cell.fg == Color::Reset && cell.bg == Color::Reset)
  );
}

#[test]
fn custom_fields_start_a_timed_multi_target_mission_with_equal_bounds_and_no_budget() {
  let mut screen = Screen::Splash {
    selected: Level::ALL.len(),
    link: None,
  };
  let mut stats = MissionStats::default();
  test_key(&mut screen, &mut stats, KeyCode::Enter);
  for _ in 0..100 {
    test_key(&mut screen, &mut stats, KeyCode::Right);
  }
  for (direction, count) in [
    (KeyCode::Left, 1),
    (KeyCode::Right, MissionLimits::bundled().target_capacity()),
    (KeyCode::Left, 10),
    (KeyCode::Right, 2),
    (KeyCode::Right, 1),
  ] {
    test_key(&mut screen, &mut stats, KeyCode::Down);
    for _ in 0..count {
      test_key(&mut screen, &mut stats, direction);
    }
  }
  test_key(&mut screen, &mut stats, KeyCode::Enter);
  let mission = state(&screen);
  let config = mission.config();
  assert_eq!((config.min, config.max), (100, 100));
  assert_eq!(
    config.target_count,
    MissionLimits::bundled().target_capacity()
  );
  assert_eq!(config.attempt_budget, None);
  assert_eq!(config.movement, Movement::OnMiss);
  assert_eq!(config.time_limit, Some(Duration::from_secs(5)));
  assert_eq!(mission.round().current_buttons(), &[100]);
}

#[test]
fn settings_popup_shows_all_options_and_keyboard_help() {
  let screen = Screen::Settings { selected: 0 };
  let rendered = rows(&draw_screen(&screen, DisplayMode::for_test(false), 80, 24)).join("\n");
  assert!(rendered.contains(t!("settings.ambient_sound").as_ref()));
  for line in t!("cli.settings_help").lines() {
    let normalized = line.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(rendered.contains(&normalized), "missing help: {line}");
  }
}

#[test]
fn compact_settings_keeps_selected_option_and_wrapped_help_visible() {
  let screen = Screen::Settings {
    selected: AMBIENT_SETTING,
  };
  let rendered = rows(&draw_screen(&screen, DisplayMode::for_test(false), 40, 10)).join("\n");
  assert!(rendered.contains(t!("settings.ambient_sound").as_ref()));
  for word in t!("cli.settings_help").split_whitespace() {
    assert!(rendered.contains(word), "missing help word: {word}");
  }
}

#[test]
fn interactive_audio_preferences_start_enabled_and_toggle_independently() {
  let mut settings = Settings::default();
  let mut stats = MissionStats::default();
  let mut screen = Screen::Settings {
    selected: EFFECTS_SETTING,
  };
  assert!(settings.audio_enabled && settings.ambient_sound);
  let mut key = |settings: &mut Settings, code| {
    handle_key(&mut screen, &mut stats, settings, None, None, code);
  };
  key(&mut settings, KeyCode::Enter);
  assert!(!settings.audio_enabled && settings.ambient_sound);
  key(&mut settings, KeyCode::Down);
  key(&mut settings, KeyCode::Enter);
  assert!(!settings.audio_enabled && !settings.ambient_sound);
  key(&mut settings, KeyCode::Up);
  key(&mut settings, KeyCode::Enter);
  assert!(settings.audio_enabled && !settings.ambient_sound);
  assert!(matches!(
    screen,
    Screen::Settings {
      selected: EFFECTS_SETTING
    }
  ));
}

#[test]
fn interactive_ambient_track_cycles_with_keys() {
  let mut settings = Settings::default();
  let mut stats = MissionStats::default();
  let mut screen = Screen::Settings {
    selected: AMBIENT_TRACK_SETTING,
  };
  let mut key = |settings: &mut Settings, code| {
    handle_key(&mut screen, &mut stats, settings, None, None, code);
  };
  key(&mut settings, KeyCode::Right);
  assert_eq!(
    settings.ambient_track,
    skyshield_core::settings::AmbientTrack::FallNoMore
  );
  key(&mut settings, KeyCode::Left);
  assert_eq!(
    settings.ambient_track,
    skyshield_core::settings::AmbientTrack::Original
  );
  key(&mut settings, KeyCode::Left);
  assert_eq!(
    settings.ambient_track,
    skyshield_core::settings::AmbientTrack::Phantom
  );
  key(&mut settings, KeyCode::Enter);
  assert_eq!(
    settings.ambient_track,
    skyshield_core::settings::AmbientTrack::Original
  );
}

#[test]
fn version_badge_sits_in_the_bottom_right_corner() {
  let screen = Screen::Splash {
    selected: 0,
    link: None,
  };
  let rendered = rows(&draw_screen(&screen, DisplayMode::for_test(true), 80, 24));
  assert!(rendered[22].trim_end().ends_with(VERSION_LABEL));
}

#[test]
fn loading_screen_shows_brand_and_progress() {
  let screen = Screen::Loading(Instant::now());
  let rendered = rows(&draw_screen(&screen, DisplayMode::for_test(true), 40, 12));
  let joined = rendered.join("\n");
  assert!(joined.contains(t!("menu.brand").as_ref()));
  assert!(joined.contains(t!("cli.loading").as_ref()));
  assert!(joined.contains('['));
}

#[test]
fn home_links_sit_in_the_bottom_left_corner_and_carry_hyperlinks() {
  let screen = Screen::Splash {
    selected: 0,
    link: None,
  };
  let rendered = rows(&draw_screen(&screen, DisplayMode::for_test(true), 80, 24));
  let row = &rendered[22];
  assert!(row.contains("\x1b]8;;https://nicom.com.ua/\x1b\\@NicomUA\x1b]8;;\x1b\\"));
  assert!(row.contains("\x1b]8;;https://savelife.in.ua/\x1b\\<3\x1b]8;;\x1b\\"));
  assert!(row.contains("\x1b]8;;https://u24.gov.ua/uk\x1b\\U24\x1b]8;;\x1b\\"));
  assert!(row.contains("\x1b]8;;https://www.youtube.com/@oldboiua\x1b\\OLD\x1b]8;;\x1b\\"));
}

#[test]
fn home_links_are_keyboard_navigable_and_highlight_the_focused_link() {
  let mut screen = Screen::Splash {
    selected: 0,
    link: None,
  };
  let mut stats = MissionStats::default();

  // Tab moves focus onto the first link.
  test_key(&mut screen, &mut stats, KeyCode::Tab);
  assert!(matches!(screen, Screen::Splash { link: Some(0), .. }));

  // Right advances across links.
  test_key(&mut screen, &mut stats, KeyCode::Right);
  assert!(matches!(screen, Screen::Splash { link: Some(1), .. }));

  // Tab again returns to the menu from the last link.
  let mut last = Screen::Splash {
    selected: 0,
    link: Some(HOME_LINKS.len() - 1),
  };
  test_key(&mut last, &mut stats, KeyCode::Tab);
  assert!(matches!(last, Screen::Splash { link: None, .. }));

  // The focused link renders reversed.
  let focused = Screen::Splash {
    selected: 0,
    link: Some(0),
  };
  let backend = draw_screen(&focused, DisplayMode::for_test(true), 80, 24);
  let buffer = backend.buffer();
  // First link starts two cells into the bottom row; its style carries REVERSED.
  let cell = &buffer[(2, buffer.area.height - 2)];
  assert!(cell.style().add_modifier.contains(Modifier::REVERSED));
}

#[test]
fn custom_setup_draws_and_starts_a_mission() {
  let mut screen = Screen::CustomSetup(CustomSetup::default());
  let mut stats = MissionStats::default();
  let rendered = rows(&draw_screen(&screen, DisplayMode::for_test(true), 80, 24)).join("\n");
  assert!(rendered.contains(t!("cli.custom_title").as_ref()));

  for key in [
    KeyCode::Up,
    KeyCode::Char('k'),
    KeyCode::Down,
    KeyCode::Char('j'),
    KeyCode::Left,
    KeyCode::Char('h'),
    KeyCode::Right,
    KeyCode::Char('l'),
  ] {
    test_key(&mut screen, &mut stats, key);
  }
  assert!(matches!(
    test_key(&mut screen, &mut stats, KeyCode::Enter),
    KeyAction::Continue
  ));
  assert!(matches!(screen, Screen::Mission(_)));
  let rendered = rows(&draw_screen(&screen, DisplayMode::for_test(false), 80, 24)).join("\n");
  assert!(!rendered.is_empty());
}

#[test]
fn stats_screen_renders_and_resets_on_r() {
  let dir = std::env::temp_dir().join(format!("skyshield-game-cli-stats-{}", std::process::id()));
  let _ = std::fs::remove_dir_all(&dir);
  let path = dir.join("missions.json");
  let mut screen = Screen::Stats;
  let mut stats = MissionStats::default();
  let rendered = rows(&draw_screen(&screen, DisplayMode::for_test(false), 80, 24)).join("\n");
  assert!(rendered.contains(t!("stats.title").as_ref()));
  let _ = handle_key(
    &mut screen,
    &mut stats,
    &mut Settings::default(),
    Some(&path),
    None,
    KeyCode::Char('R'),
  );
  assert_eq!(stats.totals(None).completed(), 0);
  let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn settings_draws_all_languages_and_confirm_overlay() {
  for language in [None].into_iter().chain(Lang::ALL.into_iter().map(Some)) {
    let settings = Settings {
      language,
      ..Settings::default()
    };
    let screen = Screen::Settings {
      selected: AMBIENT_TRACK_SETTING,
    };
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
      .draw(|frame| {
        draw(
          frame,
          &screen,
          &MissionStats::default(),
          &settings,
          DisplayMode::for_test(true),
          true,
        )
      })
      .unwrap();
  }
  let screen = Screen::Stats;
  let backend = draw_screen(&screen, DisplayMode::for_test(true), 10, 3);
  assert!(!rows(&backend).is_empty());

  let mut screen = Screen::Settings { selected: 0 };
  let mut settings = Settings::default();
  let mut stats = MissionStats::default();
  for key in [
    KeyCode::Up,
    KeyCode::Down,
    KeyCode::Char('j'),
    KeyCode::Char('k'),
  ] {
    let _ = handle_key(&mut screen, &mut stats, &mut settings, None, None, key);
  }
  let _ = handle_key(
    &mut screen,
    &mut stats,
    &mut settings,
    None,
    None,
    KeyCode::Enter,
  );
  assert!(matches!(screen, Screen::Splash { .. }));
}

#[test]
fn mission_input_errors_and_finished_choices_are_handled() {
  let config = MissionConfig::preset(Level::Easy);
  let mut screen = playing(config);
  let mut stats = MissionStats::default();
  for key in [
    KeyCode::Char('9'),
    KeyCode::Backspace,
    KeyCode::Enter,
    KeyCode::Char('3'),
    KeyCode::Char('0'),
    KeyCode::Char('0'),
    KeyCode::Enter,
    KeyCode::Backspace,
  ] {
    let _ = test_key(&mut screen, &mut stats, key);
  }
  let secret = state(&screen).round().secret;
  assert!(matches!(
    type_and_enter(&mut screen, &mut stats, secret),
    KeyAction::Play(Cue::Win)
  ));
  assert!(matches!(
    test_key(&mut screen, &mut stats, KeyCode::Char('n')),
    KeyAction::Quit
  ));

  let mut screen = playing(MissionConfig {
    attempt_budget: Some(1),
    ..MissionConfig::preset(Level::Medium)
  });
  let round = state(&screen).round();
  let wrong = (round.min_bound..=round.max_bound)
    .find(|n| *n != round.secret)
    .unwrap();
  let _ = type_and_enter(&mut screen, &mut stats, wrong);
  let _ = test_key(&mut screen, &mut stats, KeyCode::Enter);
  assert!(matches!(screen, Screen::Mission(_)));

  let mut screen = playing(MissionConfig {
    attempt_budget: Some(1),
    ..MissionConfig::preset(Level::Medium)
  });
  let round = state(&screen).round();
  let wrong = (round.min_bound..=round.max_bound)
    .find(|n| *n != round.secret)
    .unwrap();
  let _ = type_and_enter(&mut screen, &mut stats, wrong);
  let _ = test_key(&mut screen, &mut stats, KeyCode::Char('n'));
  assert!(matches!(screen, Screen::Splash { .. }));
}

#[test]
fn display_mode_helpers_cover_unicode_and_ascii_branches() {
  use crate::mission::TargetStatus;
  use crate::sprites::DisplayMode;

  let rich = DisplayMode::for_test(true);
  assert_eq!(rich.target_symbol(TargetStatus::Hit(0)), "✹");
  assert_eq!(rich.target_symbol(TargetStatus::Active(0)), "▲");
  assert_eq!(rich.target_symbol(TargetStatus::Pending(0)), "△");
  let statuses = [
    TargetStatus::Hit(0),
    TargetStatus::Active(1),
    TargetStatus::Pending(2),
  ];
  assert!(!rich.target_lines(&statuses, 80, 24).is_empty());
  let plain = DisplayMode::for_test(false);
  assert_eq!(plain.target_symbol(TargetStatus::Hit(0)), "[X]");
  assert_eq!(plain.target_symbol(TargetStatus::Active(0)), "[>]");
  assert_eq!(plain.target_symbol(TargetStatus::Pending(0)), "[.]");
  assert!(!plain.target_lines(&statuses, 20, 1).is_empty());
  assert_eq!(plain.border_set().top_left, "+");
  assert_ne!(rich.border_set().top_left, "+");
  let detected = DisplayMode::detect();
  assert!(!detected.target_lines(&statuses, 80, 24).is_empty());
}
