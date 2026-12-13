// Shared state and transitions for the desktop and mobile GPUI frontends.
// Both crates compile this same file, so it must stay platform-agnostic.

use crate::game::{CUSTOM_KEY, GameState, GuessResult, Level, PlayerStats, default_stats_path};
use crate::i18n::{self, Lang};
use crate::settings::{Settings, ThemePref, default_settings_path};
use rust_i18n::t;
use std::path::PathBuf;
use std::time::Instant;

/// Version badge shown by every frontend. Each crate reports its own
/// `Cargo.toml` version, which `release.yml` bumps for both at once.
pub const VERSION_LABEL: &str = concat!("v", env!("CARGO_PKG_VERSION"));

#[derive(Clone)]
pub enum Screen {
  Menu {
    selected: usize,
  },
  Playing {
    level: Level,
    level_key: String,
    state: GameState,
    message: String,
  },
  Stats,
  CustomSetup {
    min: u8,
    max: u8,
    max_attempts: Option<usize>,
  },
  Settings,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScreenFade {
  None,
  Out,
  In,
}

pub struct Transition {
  pub started: Instant,
  pub target: Screen,
}

pub struct AppState {
  pub screen: Screen,
  pub transition: Option<Transition>,
  pub tick: u64,
  pub settings: Settings,
  pub settings_path: Option<std::path::PathBuf>,
  pub settings_return: Option<Screen>,
  pub win_started: Option<Instant>,
  pub stats: PlayerStats,
  pub stats_path: Option<std::path::PathBuf>,
}

fn level_start_message(level: Level) -> String {
  match level {
    Level::Easy => t!("play.start_easy").to_string(),
    Level::Medium => t!("play.start_medium").to_string(),
    Level::Hard => t!("play.start_hard").to_string(),
    Level::Extreme => t!("play.start_extreme").to_string(),
  }
}

impl AppState {
  /// Loads persisted settings/stats and applies the saved language.
  pub fn load(start_screen: Screen) -> Self {
    Self::with_paths(start_screen, default_settings_path(), default_stats_path())
  }

  /// Runs against explicit files. Tests pass their own so they never touch the
  /// player's real data; `None` means "do not persist".
  pub fn with_paths(
    start_screen: Screen,
    settings_path: Option<PathBuf>,
    stats_path: Option<PathBuf>,
  ) -> Self {
    let settings = settings_path
      .as_deref()
      .map(Settings::load)
      .unwrap_or_default();
    i18n::apply(settings.language);

    let stats = stats_path
      .as_deref()
      .map(PlayerStats::load)
      .unwrap_or_default();

    Self {
      screen: start_screen,
      transition: None,
      tick: 0,
      settings,
      settings_path,
      settings_return: None,
      win_started: None,
      stats,
      stats_path,
    }
  }

  pub fn start_game(&mut self, level: Level) {
    self.win_started = None;
    self.screen = Screen::Playing {
      level,
      level_key: level.stat_key().to_string(),
      state: GameState::new(level),
      message: level_start_message(level),
    };
  }

  pub fn replay(&mut self) {
    if let Screen::Playing {
      level,
      level_key,
      state,
      message,
    } = &mut self.screen
    {
      let fresh = state.restart();
      *state = fresh;
      *message = if level_key == CUSTOM_KEY {
        t!("play.start_custom", min = state.min, max = state.max).to_string()
      } else {
        level_start_message(*level)
      };
    }
  }

  pub fn start_custom_game(&mut self, min: u8, max: u8, max_attempts: Option<usize>) {
    self.win_started = None;
    let state = GameState::new_custom(min, max, max_attempts);
    self.screen = Screen::Playing {
      level: Level::Medium,
      level_key: CUSTOM_KEY.to_string(),
      state,
      message: t!("play.start_custom", min = min, max = max).to_string(),
    };
  }

  /// Records the guess and its outcome. Returns `None` when the guess was
  /// ignored (wrong screen, finished round, repeated number).
  pub fn guess(&mut self, number: u8) -> Option<GuessResult> {
    let Screen::Playing {
      level_key,
      state,
      message,
      ..
    } = &mut self.screen
    else {
      return None;
    };
    if state.won() || state.lost() {
      return None;
    }
    if state.max <= 10 && state.guesses.contains(&number) {
      return None;
    }

    let result = state.guess(number);
    match &result {
      GuessResult::Won { attempts } => {
        *message = t!("play.won_msg", number = number).to_string();
        self.stats.record_win(level_key, *attempts);
        self.save_stats();
        self.win_started = Some(Instant::now());
      }
      GuessResult::Lost { .. } => {
        *message = t!("loss.detail", secret = state.secret).to_string();
        self.stats.record_loss(level_key);
        self.save_stats();
      }
      GuessResult::OutOfRange | GuessResult::TooLow | GuessResult::TooHigh => {
        *message = guess_feedback(number, state);
      }
    }
    Some(result)
  }

  pub fn trigger_hint(&mut self) {
    if let Screen::Playing { state, .. } = &mut self.screen
      && !state.won()
      && !state.lost()
    {
      state.use_hint();
    }
  }

  // Settings screen transitions are driven by the frontend: remember where to
  // return, but leave `screen` alone so the transition can animate from it.
  pub fn remember_settings_return(&mut self) {
    if !matches!(self.screen, Screen::Settings) {
      self.settings_return = Some(self.screen.clone());
    }
  }

  pub fn take_settings_return(&mut self, fallback: Screen) -> Screen {
    self.settings_return.take().unwrap_or(fallback)
  }

  pub fn set_language(&mut self, language: Option<Lang>) {
    self.settings.language = language;
    self.persist_settings();
    i18n::apply(language);
  }

  pub fn set_theme(&mut self, theme: Option<ThemePref>) {
    self.settings.theme = theme;
    self.persist_settings();
  }

  pub fn persist_settings(&mut self) {
    if let Some(path) = &self.settings_path {
      self.settings.save(path);
    }
  }

  pub fn save_stats(&mut self) {
    if let Some(path) = &self.stats_path {
      self.stats.save(path);
    }
  }
}

/// Text shown after a wrong guess: either the out-of-range warning or the
/// "TOO LOW ▲ — Warm echo detected." line.
pub fn guess_feedback(number: u8, state: &GameState) -> String {
  use crate::game::Proximity;

  if number < state.min || number > state.max {
    return t!("play.out_of_range").to_string();
  }
  if state.guesses.contains(&number) {
    return t!("cli.already_guessed", number = number).to_string();
  }
  let dir = if number < state.secret {
    t!("play.dir_low").to_string()
  } else {
    t!("play.dir_high").to_string()
  };
  let suffix = match state.proximity() {
    Proximity::Hot => t!("play.hot_suffix").to_string(),
    Proximity::Warm => t!("play.warm_suffix").to_string(),
    _ => t!("play.cold_suffix").to_string(),
  };
  t!(
    "play.feedback",
    number = number,
    dir = dir.as_str(),
    suffix = suffix.as_str()
  )
  .to_string()
}

#[cfg(test)]
mod tests {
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
}
