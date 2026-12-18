use super::*;
use ratatui::{Terminal, backend::TestBackend};

fn playing(level: Level) -> Screen {
  Screen::Playing {
    level_key: level.stat_key().to_string(),
    state: GameState::new(level),
    input: String::new(),
    message: String::new(),
  }
}

fn test_key(screen: &mut Screen, code: KeyCode) -> bool {
  rust_i18n::set_locale("en");
  let mut stats = PlayerStats::default();
  let mut settings = Settings::default();
  handle_key(screen, &mut stats, &mut settings, None, None, code)
}

#[test]
fn typed_guess_outside_choices_is_accepted() {
  let mut screen = playing(Level::Medium);
  let secret = match &screen {
    Screen::Playing { state, .. } => state.secret,
    _ => unreachable!(),
  };
  let guess = if secret == 1 { 2 } else { 1 };
  for ch in guess.to_string().chars() {
    test_key(&mut screen, KeyCode::Char(ch));
  }
  test_key(&mut screen, KeyCode::Enter);

  match &screen {
    Screen::Playing { state, message, .. } => {
      assert_eq!(state.attempts, 1);
      assert!(
        message.as_str() == "Too high!" || message.as_str() == "Too low!",
        "{message}"
      );
    }
    _ => panic!("game should still be in progress"),
  }
}

#[test]
fn out_of_range_input_is_rejected() {
  let mut screen = playing(Level::Medium);
  for ch in "100".chars() {
    test_key(&mut screen, KeyCode::Char(ch));
  }
  test_key(&mut screen, KeyCode::Enter);

  match &screen {
    Screen::Playing { state, message, .. } => {
      assert_eq!(state.attempts, 0);
      assert_eq!(message.as_str(), "Enter a number in range!");
    }
    _ => panic!("game should still be in progress"),
  }
}

#[test]
fn non_numeric_input_is_rejected() {
  let mut screen = playing(Level::Easy);
  test_key(&mut screen, KeyCode::Char('x'));
  test_key(&mut screen, KeyCode::Enter);

  match &screen {
    Screen::Playing { state, message, .. } => {
      assert_eq!(state.attempts, 0);
      assert_eq!(message.as_str(), "Enter a number.");
    }
    _ => panic!("game should still be in progress"),
  }
}

#[test]
fn repeated_guess_shows_already_guessed() {
  let mut screen = playing(Level::Easy);
  let secret = match &screen {
    Screen::Playing { state, .. } => state.secret,
    _ => unreachable!(),
  };
  let n = if secret == 1 { 2 } else { 1 };
  for _ in 0..2 {
    for ch in n.to_string().chars() {
      test_key(&mut screen, KeyCode::Char(ch));
    }
    test_key(&mut screen, KeyCode::Enter);
  }

  match &screen {
    Screen::Playing { state, message, .. } => {
      assert_eq!(state.attempts, 1);
      assert_eq!(message.as_str(), format!("Already guessed {n}!").as_str());
    }
    _ => panic!("game should still be in progress"),
  }
}

fn type_and_enter(screen: &mut Screen, n: u8) {
  for ch in n.to_string().chars() {
    test_key(screen, KeyCode::Char(ch));
  }
  test_key(screen, KeyCode::Enter);
}

// Guess distinct wrong numbers until the Medium limit of 10 is reached.
fn exhaust_medium() -> Screen {
  let mut screen = playing(Level::Medium);
  let secret = match &screen {
    Screen::Playing { state, .. } => state.secret,
    _ => unreachable!(),
  };
  let wrong = (1..=50u8).filter(|n| *n != secret).take(10);
  for n in wrong {
    type_and_enter(&mut screen, n);
  }
  screen
}

#[test]
fn exhausting_attempts_enters_lost_screen() {
  let screen = exhaust_medium();
  match screen {
    Screen::Lost {
      level_key,
      secret,
      attempts,
      ..
    } => {
      assert_eq!(level_key, "Medium");
      assert_eq!(attempts, 10);
      assert!((1..=50).contains(&secret));
    }
    _ => panic!("game should be lost after 10 wrong guesses"),
  }
}

#[test]
fn lost_y_restarts_same_level() {
  let mut screen = exhaust_medium();
  test_key(&mut screen, KeyCode::Char('y'));
  match screen {
    Screen::Playing {
      level_key, state, ..
    } => {
      assert_eq!(level_key, "Medium");
      assert_eq!((state.min, state.max), (1, 50));
      assert_eq!(state.max_attempts, Some(10));
      assert_eq!(state.attempts, 0);
    }
    _ => panic!("y should restart the game"),
  }
}

#[test]
fn lost_custom_y_restarts_the_same_custom_range() {
  let mut screen = Screen::CustomSetup {
    min: 10,
    max: 20,
    max_attempts: Some(3),
    field: 0,
  };
  test_key(&mut screen, KeyCode::Enter);
  let secret = match &screen {
    Screen::Playing { state, .. } => state.secret,
    _ => panic!("Enter should start the custom round"),
  };
  let wrong = (10..=20u8).filter(|n| *n != secret).take(3);
  for n in wrong {
    type_and_enter(&mut screen, n);
  }
  assert!(
    matches!(screen, Screen::Lost { .. }),
    "three wrong guesses should end the custom round"
  );

  test_key(&mut screen, KeyCode::Char('y'));
  match screen {
    Screen::Playing {
      level_key, state, ..
    } => {
      assert_eq!((state.min, state.max), (10, 20));
      assert_eq!(level_key, CUSTOM_KEY);
      assert_eq!(state.max_attempts, Some(3));
      assert_eq!(state.attempts, 0);
      assert_ne!(
        (state.min, state.max),
        (Level::Hard.min(), Level::Hard.max())
      );
    }
    _ => panic!("y should restart the custom round"),
  }
}

#[test]
fn lost_n_returns_to_menu() {
  let mut screen = exhaust_medium();
  test_key(&mut screen, KeyCode::Char('n'));
  assert!(matches!(screen, Screen::Splash { selected: 0 }));
}

#[test]
fn version_badge_sits_in_the_bottom_right_corner() {
  let screen = Screen::Splash { selected: 0 };
  let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("test terminal");
  terminal
    .draw(|frame| {
      draw(
        frame,
        &screen,
        &PlayerStats::default(),
        &Settings::default(),
        0,
        false,
      )
    })
    .expect("draw the splash screen");
  let buffer = terminal.backend().buffer();
  let rows: Vec<String> = (0..buffer.area.height)
    .map(|y| {
      (0..buffer.area.width)
        .map(|x| buffer[(x, y)].symbol())
        .collect()
    })
    .collect();
  let row = rows
    .iter()
    .position(|row| row.contains(VERSION_LABEL))
    .expect("version badge is missing");
  assert_eq!(row as u16, buffer.area.height - 2);
  assert!(rows[row].trim_end().ends_with(VERSION_LABEL));
}
