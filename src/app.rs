// Shared state and transitions for the desktop and mobile GPUI frontends.
// Both crates compile this same file, so it must stay platform-agnostic.

use crate::game::{CUSTOM_KEY, GameState, GuessResult, Level, PlayerStats, default_stats_path};
use crate::i18n::{self, Lang};
use crate::settings::{Settings, ThemePref, default_settings_path};
use rust_i18n::t;
use std::path::PathBuf;
use std::time::{Duration, Instant};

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

pub const TRANSITION_DURATION: Duration = Duration::from_millis(600);
const PANEL_DURATION: Duration = Duration::from_millis(220);

impl Transition {
  pub fn is_finished(&self, source: &Screen) -> bool {
    let duration = if self.panel_direction(source).is_some() {
      PANEL_DURATION
    } else {
      TRANSITION_DURATION
    };
    self.started.elapsed() >= duration
  }

  pub fn panel_motion(&self, source: &Screen) -> Option<(f32, f32)> {
    let elapsed = self.started.elapsed();
    self.panel_frame(source, elapsed)
  }

  fn panel_frame(&self, source: &Screen, elapsed: Duration) -> Option<(f32, f32)> {
    let direction = self.panel_direction(source)?;
    let t = (elapsed.as_secs_f32() / PANEL_DURATION.as_secs_f32()).min(1.0);
    Some((direction, t * t * (3.0 - 2.0 * t)))
  }

  fn panel_direction(&self, source: &Screen) -> Option<f32> {
    // Settings may open over Stats, so Back should retreat one layer.
    let depth = |screen: &Screen| match screen {
      Screen::Settings => 2,
      Screen::Stats => 1,
      _ => 0,
    };
    match depth(&self.target).cmp(&depth(source)) {
      std::cmp::Ordering::Greater => Some(1.0),
      std::cmp::Ordering::Less => Some(-1.0),
      std::cmp::Ordering::Equal => None,
    }
  }
}

const GUESS_EFFECT_DURATION: Duration = Duration::from_millis(420);
const FANFARE_DURATION: Duration = Duration::from_millis(1200);

struct GuessEffect {
  started: Instant,
  start_range: (f32, f32),
}

impl GuessEffect {
  fn progress_at(&self, now: Instant) -> Option<f32> {
    let elapsed = now.saturating_duration_since(self.started);
    (elapsed < GUESS_EFFECT_DURATION)
      .then(|| elapsed.as_secs_f32() / GUESS_EFFECT_DURATION.as_secs_f32())
  }

  fn range_track(&self, target: (f32, f32), progress: f32) -> (f32, f32) {
    let blend = 1.0 - (1.0 - (progress * 1.6).min(1.0)).powi(3);
    let interpolate = |old, new| old + (new - old) * blend;
    (
      interpolate(self.start_range.0, target.0),
      interpolate(self.start_range.1, target.1),
    )
  }
}

fn range_positions(state: &GameState) -> (f32, f32) {
  (
    state.track_pos(state.min_bound),
    state.track_pos(state.max_bound),
  )
}

pub struct AppState {
  pub screen: Screen,
  pub transition: Option<Transition>,
  pub tick: u64,
  pub settings: Settings,
  pub settings_path: Option<std::path::PathBuf>,
  pub settings_return: Option<Screen>,
  guess_effect: Option<GuessEffect>,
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
      guess_effect: None,
      stats,
      stats_path,
    }
  }

  pub fn start_game(&mut self, level: Level) {
    self.guess_effect = None;
    self.screen = Screen::Playing {
      level,
      level_key: level.stat_key().to_string(),
      state: GameState::new(level),
      message: level_start_message(level),
    };
  }

  pub fn reset_stats(&mut self) {
    self.stats = PlayerStats::default();
    if let Some(path) = &self.stats_path {
      self.stats.save(path);
    }
  }

  pub fn replay(&mut self) {
    if let Screen::Playing {
      level,
      level_key,
      state,
      message,
    } = &mut self.screen
    {
      self.guess_effect = None;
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
    self.guess_effect = None;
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
    self.guess_at(number, Instant::now())
  }

  fn guess_at(&mut self, number: u8, now: Instant) -> Option<GuessResult> {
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

    let attempts = state.attempts;
    let previous_range = range_positions(state);
    let result = state.guess(number);
    if state.attempts != attempts {
      let start_range = self
        .guess_effect
        .as_ref()
        .filter(|_| attempts > 0)
        .and_then(|effect| {
          let progress = effect.progress_at(now)?;
          Some(effect.range_track(previous_range, progress))
        })
        .unwrap_or(previous_range);
      self.guess_effect = Some(GuessEffect {
        started: now,
        start_range,
      });
    }
    match &result {
      GuessResult::Won { attempts } => {
        *message = t!("play.won_msg", number = number).to_string();
        self.stats.record_win(level_key, *attempts);
        self.save_stats();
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

  pub fn guess_effect_progress(&self, state: &GameState) -> Option<f32> {
    if state.attempts == 0 {
      return None;
    }
    self.guess_effect.as_ref()?.progress_at(Instant::now())
  }

  pub fn win_fanfare_progress(&self) -> Option<f32> {
    if !matches!(&self.screen, Screen::Playing { state, .. } if state.won()) {
      return None;
    }
    let elapsed = self.guess_effect.as_ref()?.started.elapsed();
    (elapsed < FANFARE_DURATION).then(|| elapsed.as_secs_f32() / FANFARE_DURATION.as_secs_f32())
  }

  pub fn range_track(&self, state: &GameState, progress: Option<f32>) -> (f32, f32) {
    let target = range_positions(state);
    match (&self.guess_effect, progress) {
      (Some(effect), Some(progress)) => effect.range_track(target, progress),
      _ => target,
    }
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
}
