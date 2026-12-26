// Shared state and transitions for the desktop and mobile GPUI frontends.
// Both crates compile this same file, so it must stay platform-agnostic.

use crate::audio::{Audio, Availability, AvailabilityWatch, Cue};
use crate::game::mission::{
  Feedback, MissionConfig, MissionLimits, MissionState, MissionStats, Movement, Outcome, Phase,
  mission_stats_path,
};
use crate::game::{
  CUSTOM_DEFAULT_ATTEMPTS, CUSTOM_DEFAULT_MAX, CUSTOM_DEFAULT_MIN, GameState, Level, Step,
};
use crate::settings::{AmbientTrack, AppearancePref, Settings, ThemePref, default_settings_path};
use crate::tutorial::TutorialStep;
use rust_i18n::t;
use skyshield_locales::{self as i18n, Lang};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Version badge shown by every frontend. Each crate reports its own
/// `Cargo.toml` version, which `release.yml` bumps for both at once.
pub const VERSION_LABEL: &str = concat!("v", env!("CARGO_PKG_VERSION"));

pub const SITE_LABEL: &str = "@NicomUA";
pub const SITE_URL: &str = "https://nicom.com.ua/";
pub const SUPPORT_SAVELIFE_URL: &str = "https://savelife.in.ua/";
pub const SUPPORT_U24_URL: &str = "https://u24.gov.ua/uk";
pub const OLDBOI_URL: &str = "https://www.youtube.com/@oldboiua";
pub const BUG_REPORT_URL: &str = "https://forms.gle/ru7xhMr3QqfWfrsr7";

#[derive(Clone)]
pub enum Screen {
  Splash,
  Menu { selected: usize },
  Playing,
  Stats,
  CustomSetup(MissionConfig),
  Settings,
}

#[derive(Clone, Copy)]
pub enum CustomField {
  Min,
  Max,
  Targets,
  Attempts,
  Movement,
  TimeLimit,
}

impl CustomField {
  pub const ALL: [Self; 6] = [
    Self::Min,
    Self::Max,
    Self::Targets,
    Self::Attempts,
    Self::Movement,
    Self::TimeLimit,
  ];

  pub fn label(self) -> String {
    match self {
      Self::Min => t!("custom.min"),
      Self::Max => t!("custom.max"),
      Self::Targets => t!("custom.target_count"),
      Self::Attempts => t!("custom.tries"),
      Self::Movement => t!("custom.movement"),
      Self::TimeLimit => t!("custom.time_limit"),
    }
    .into_owned()
  }

  pub fn value(self, config: MissionConfig) -> String {
    let unlimited = || t!("common.unlimited").to_string();
    match self {
      Self::Min => config.min.to_string(),
      Self::Max => config.max.to_string(),
      Self::Targets => config.target_count.to_string(),
      Self::Attempts => config
        .attempt_budget
        .map_or_else(unlimited, |n| n.to_string()),
      Self::Movement => match config.movement {
        Movement::Still => t!("custom.still"),
        Movement::Slow => t!("custom.slow"),
        Movement::OnMiss => t!("custom.on_miss"),
        Movement::Continuous => t!("custom.continuous"),
      }
      .into_owned(),
      Self::TimeLimit => config.time_limit.map_or_else(unlimited, |limit| {
        t!("custom.seconds", seconds = limit.as_secs()).to_string()
      }),
    }
  }

  pub fn step(self, config: &mut MissionConfig, step: Step) {
    use CustomField::{Attempts, Max, Min, Movement as MovementField, Targets, TimeLimit};
    use Step::{Down, Up};

    const MAX_ATTEMPTS: usize = 250;
    const TIME_STEP: u64 = 5;
    const MAX_SECONDS: u64 = 600;

    match (self, step) {
      (Min, Down) => config.min = config.min.saturating_sub(1).max(1),
      (Min, Up) => config.min = config.min.saturating_add(1).min(config.max),
      (Max, Down) => config.max = config.max.saturating_sub(1).max(config.min),
      (Max, Up) => config.max = config.max.saturating_add(1),
      (Targets, Down) => config.target_count = config.target_count.saturating_sub(1).max(1),
      (Targets, Up) => {
        config.target_count = config
          .target_count
          .saturating_add(1)
          .min(MissionLimits::bundled().target_capacity());
      }
      (Attempts, _) => {
        let attempts = config.attempt_budget.unwrap_or(0);
        let next = match step {
          Down => attempts.saturating_sub(1),
          Up => attempts.saturating_add(1).min(MAX_ATTEMPTS),
        };
        config.attempt_budget = (next != 0).then_some(next);
      }
      (MovementField, _) => {
        use Movement::{Continuous, OnMiss, Slow, Still};
        config.movement = match (config.movement, step) {
          (Still, Up) | (OnMiss, Down) => Slow,
          (Slow, Up) | (Continuous, Down) => OnMiss,
          (OnMiss, Up) | (Still, Down) => Continuous,
          (Continuous, Up) | (Slow, Down) => Still,
        };
      }
      (TimeLimit, _) => {
        let seconds = config.time_limit.map_or(0, |time| time.as_secs());
        let next = match step {
          Down => seconds.saturating_sub(TIME_STEP),
          Up => seconds.saturating_add(TIME_STEP).min(MAX_SECONDS),
        };
        config.time_limit = (next != 0).then(|| Duration::from_secs(next));
      }
    }
  }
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

pub const TRANSITION_DURATION: Duration = Duration::from_millis(190);
// Restored from the base version: the Home <-> Gameplay radar morph ran for 600 ms.
pub const MORPH_DURATION: Duration = Duration::from_millis(600);
const PANEL_DURATION: Duration = Duration::from_millis(170);

impl Transition {
  pub fn is_morph(&self, source: &Screen) -> bool {
    matches!(
      (source, &self.target),
      (Screen::Menu { .. }, Screen::Playing) | (Screen::Playing, Screen::Menu { .. })
    )
  }

  pub fn is_finished(&self, source: &Screen) -> bool {
    let duration = if matches!(source, Screen::Splash) {
      SPLASH_FADE_DURATION
    } else if self.is_morph(source) {
      MORPH_DURATION
    } else if self.panel_direction(source).is_some() {
      PANEL_DURATION
    } else {
      TRANSITION_DURATION
    };
    self.started.elapsed() >= duration
  }

  pub fn splash_flight(&self) -> f32 {
    Self::splash_fade_at(self.started.elapsed())
  }

  pub fn splash_reveal(&self, index: usize) -> (f32, f32) {
    Self::splash_reveal_at(self.started.elapsed(), index)
  }

  fn splash_reveal_at(elapsed: Duration, index: usize) -> (f32, f32) {
    let start = SPLASH_FLIGHT_DURATION + SPLASH_ROW_DURATION * index as u32;
    let progress = elapsed.saturating_sub(start).as_secs_f32() / SPLASH_ROW_DURATION.as_secs_f32();
    (progress.min(1.0), (progress - 1.0).clamp(0.0, 1.0))
  }

  fn splash_fade_at(elapsed: Duration) -> f32 {
    let progress = (elapsed.as_secs_f32() / SPLASH_FLIGHT_DURATION.as_secs_f32()).min(1.0);
    progress * progress * (3.0 - 2.0 * progress)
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
      Screen::Stats | Screen::CustomSetup(_) => 1,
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
pub const SPLASH_DURATION: Duration = Duration::from_millis(700);
pub fn splash_ready(
  first_frame: Option<Instant>,
  now: Instant,
  loaded: bool,
  reduced_motion: bool,
) -> bool {
  loaded
    && first_frame.is_some_and(|frame| {
      reduced_motion || now.saturating_duration_since(frame) >= SPLASH_DURATION
    })
}

const SPLASH_FLIGHT_DURATION: Duration = Duration::from_millis(500);
const SPLASH_ROW_DURATION: Duration = Duration::from_millis(70);
const SPLASH_FADE_DURATION: Duration = Duration::from_millis(1000);
const HIT_DURATION: Duration = Duration::from_millis(500);
const RESULT_DURATION: Duration = Duration::from_millis(420);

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

#[derive(Clone, Copy)]
enum PendingStart {
  Level(Level),
  Custom(MissionConfig),
}

fn tutorial_config() -> MissionConfig {
  MissionConfig {
    level: Some(Level::Easy),
    min: Level::Easy.min(),
    max: Level::Easy.max(),
    target_count: 1,
    attempt_budget: None,
    movement: Movement::Still,
    time_limit: Some(Duration::from_secs(600)),
  }
}

fn range_positions(state: &GameState) -> (f32, f32) {
  (
    state.track_pos(state.min_bound),
    state.track_pos(state.max_bound),
  )
}

/// Vibration feedback the frontend plays on mobile. Desktop leaves it unset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Haptic {
  Hit,
  Higher,
  Lower,
  Penalty,
  Win,
  Loss,
}

impl Haptic {
  fn for_guess(feedback: Feedback, penalty: bool) -> Self {
    match (penalty, feedback) {
      (true, _) => Self::Penalty,
      (false, Feedback::Higher) => Self::Higher,
      (false, Feedback::Lower) => Self::Lower,
      (false, Feedback::Hit) => Self::Hit,
    }
  }
}

pub struct AppState {
  pub screen: Screen,
  pub transition: Option<Transition>,
  pub settings: Settings,
  pub settings_path: Option<std::path::PathBuf>,
  pub settings_return: Option<Screen>,
  mission: Option<MissionState>,
  phase_started: Instant,

  guess_effect: Option<GuessEffect>,
  pub stats: MissionStats,
  pub achievements: crate::achievements::Achievements,
  stats_path: Option<PathBuf>,
  audio: Audio,
  audio_active: bool,
  suspended: bool,
  mission_shown: bool,
  haptic: Option<fn(Haptic)>,
  tutorial_offer: Option<PendingStart>,
  tutorial_step: Option<TutorialStep>,
}

impl AppState {
  /// Loads persisted settings and mission stats without importing legacy rounds.
  pub fn load() -> Self {
    Self::with_paths(
      Screen::Splash,
      default_settings_path(),
      mission_stats_path(),
    )
  }

  /// Tests inject paths so they never touch the player's real data.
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
      .map(MissionStats::load)
      .unwrap_or_default();

    let achievements = crate::achievements::Achievements::new(
      stats_path
        .as_deref()
        .map(crate::achievements::path_for_stats),
      &stats,
    );

    Self {
      screen: start_screen,
      transition: None,
      settings,
      settings_path,
      settings_return: None,
      mission: None,
      phase_started: Instant::now(),

      guess_effect: None,
      stats,
      achievements,
      stats_path,
      audio: Audio::default(),
      audio_active: false,
      suspended: false,
      mission_shown: false,
      haptic: None,
      tutorial_offer: None,
      tutorial_step: None,
    }
  }

  /// Routes vibration cues to the platform backend; desktop leaves it unset.
  pub fn set_haptic(&mut self, haptic: fn(Haptic)) {
    self.haptic = Some(haptic);
  }

  pub fn mission(&self) -> Option<&MissionState> {
    self.mission.as_ref()
  }

  pub fn start_game(&mut self, level: Level, animate: bool) {
    self.start_mission(MissionConfig::preset(level), animate);
  }

  /// Frontend entry point: offers the one-time tutorial before the first normal game.
  pub fn request_start_game(&mut self, level: Level, animate: bool) -> bool {
    if self.settings.tutorial_completed {
      self.start_game(level, animate);
      return true;
    }
    if matches!(self.screen, Screen::Menu { .. }) {
      self.tutorial_offer = Some(PendingStart::Level(level));
    }
    false
  }

  pub fn tutorial_offer_pending(&self) -> bool {
    self.tutorial_offer.is_some()
  }

  pub fn tutorial_step(&self) -> Option<TutorialStep> {
    self.tutorial_step
  }

  pub fn accept_tutorial_offer(&mut self, animate: bool) -> bool {
    if self.tutorial_offer.take().is_none() {
      return false;
    }
    self.start_tutorial(animate)
  }

  /// Starts the guided training mission immediately, e.g. from Settings.
  pub fn start_tutorial(&mut self, animate: bool) -> bool {
    let Ok(mission) = MissionState::tutorial(tutorial_config(), MissionLimits::bundled()) else {
      return false;
    };
    self.start_mission_state(mission, animate);
    self.tutorial_step = Some(TutorialStep::Objective);
    true
  }

  pub fn skip_tutorial_offer(&mut self, animate: bool) {
    let Some(offer) = self.tutorial_offer.take() else {
      return;
    };
    self.settings.tutorial_completed = true;
    self.persist_settings();
    match offer {
      PendingStart::Level(level) => self.start_game(level, animate),
      PendingStart::Custom(config) => self.start_mission(config, animate),
    }
  }

  pub fn dismiss_tutorial_offer(&mut self) {
    self.tutorial_offer = None;
  }

  pub fn tutorial_next(&mut self, now: Instant) {
    let Some(next) = self.tutorial_step.and_then(TutorialStep::next_info) else {
      return;
    };
    self.tutorial_step = Some(next);
    if next.is_practical()
      && self.mission_shown
      && matches!(self.screen, Screen::Playing)
      && self.transition.is_none()
    {
      self.activate_mission(now);
    }
  }

  pub fn dismiss_tutorial(&mut self) {
    self.tutorial_step = None;
  }

  pub fn custom_setup_target(&self) -> Option<Screen> {
    (self.transition.is_none() && matches!(self.screen, Screen::Menu { .. })).then_some(
      Screen::CustomSetup(MissionConfig {
        level: None,
        min: CUSTOM_DEFAULT_MIN,
        max: CUSTOM_DEFAULT_MAX,
        target_count: 1,
        attempt_budget: CUSTOM_DEFAULT_ATTEMPTS,
        movement: Movement::Still,
        time_limit: None,
      }),
    )
  }

  pub fn step_custom(&mut self, field: CustomField, step: Step) {
    if let Screen::CustomSetup(config) = &mut self.screen
      && self.transition.is_none()
    {
      field.step(config, step);
    }
  }

  pub fn set_custom_time_limit(&mut self, seconds: Option<u64>) {
    if let Screen::CustomSetup(config) = &mut self.screen
      && self.transition.is_none()
    {
      config.time_limit = seconds
        .filter(|seconds| *seconds > 0)
        .map(Duration::from_secs);
    }
  }

  pub fn start_custom_game(&mut self) {
    if let Screen::CustomSetup(config) = self.screen
      && self.transition.is_none()
    {
      self.start_mission(config, true);
    }
  }

  /// Frontend entry point for custom missions; same one-time tutorial offer.
  pub fn request_custom_game(&mut self, animate: bool) -> bool {
    let Screen::CustomSetup(config) = self.screen else {
      return false;
    };
    if self.transition.is_some() {
      return false;
    }
    if !self.settings.tutorial_completed {
      self.tutorial_offer = Some(PendingStart::Custom(config));
      return false;
    }
    self.start_mission(config, animate);
    true
  }

  fn start_mission(&mut self, config: MissionConfig, animate: bool) {
    let Ok(mission) = MissionState::new(config, MissionLimits::bundled()) else {
      return;
    };
    self.tutorial_step = None;
    self.start_mission_state(mission, animate);
  }

  fn start_mission_state(&mut self, mission: MissionState, animate: bool) {
    self.abandon_mission(Instant::now());
    self.guess_effect = None;
    self.mission = Some(mission);
    self.mission_shown = false;
    self.begin_transition(Screen::Playing, animate);
  }

  pub fn replay(&mut self) {
    if let Some(mission) = &self.mission {
      self.start_mission(mission.config(), true);
    }
  }

  pub fn begin_transition(&mut self, target: Screen, animate: bool) {
    let now = Instant::now();
    match target {
      Screen::Playing => {}
      Screen::Settings => self.update_mission(now, |mission| mission.pause(now)),
      _ => {
        self.abandon_mission(now);
        self.tutorial_step = None;
      }
    }
    self.transition = Some(Transition {
      started: now,
      target,
    });
    if !animate {
      self.finish_transition();
    }
  }

  pub fn finish_transition(&mut self) -> bool {
    let Some(transition) = self.transition.take() else {
      return false;
    };
    self.screen = transition.target;
    match self.screen {
      Screen::Playing => {
        self.phase_started = Instant::now();
        if self.mission_shown && !self.suspended && self.tutorial_allows_play() {
          self.activate_mission(Instant::now());
        }
      }
      Screen::Settings => {}
      _ => {
        self.guess_effect = None;
        self.mission = None;
      }
    }
    true
  }

  fn abandon_mission(&mut self, now: Instant) {
    self.update_mission(now, |mission| mission.abandon(now));
  }

  fn update_mission(&mut self, now: Instant, update: impl FnOnce(&mut MissionState)) {
    let Some(mission) = &mut self.mission else {
      return;
    };
    let phase = mission.phase();
    update(mission);
    self.achievements.observe_mission(mission);
    if phase != mission.phase() {
      self.phase_started = now;
      let cue = match (phase, mission.phase()) {
        (_, Phase::Finished(Outcome::Won)) => Some(Cue::Win),
        (_, Phase::Finished(Outcome::AttemptsExhausted | Outcome::TimeExpired)) => Some(Cue::Fail),
        _ => None,
      };
      if self.stats.record(mission) {
        self.save_stats();
      }
      if let Some(cue) = cue {
        if self.settings.vibration_enabled
          && let Some(play) = self.haptic
        {
          play(match cue {
            Cue::Win => Haptic::Win,
            _ => Haptic::Loss,
          });
        }
        self.play_cue(cue);
      }
    }
  }

  pub fn advance_mission(&mut self, now: Instant, reduce_motion: bool) {
    if !self.on_mission_screen() {
      return;
    }
    let phase_elapsed = now.saturating_duration_since(self.phase_started);
    self.update_mission(now, |mission| {
      mission.tick(now);
      match mission.phase() {
        Phase::HitFeedback if reduce_motion || phase_elapsed >= HIT_DURATION => {
          mission.complete_hit(now);
        }
        _ => {}
      }
    });
    if self.tutorial_step == Some(TutorialStep::Destroy) && self.outcome() == Some(Outcome::Won) {
      self.tutorial_step = Some(TutorialStep::Completed);
      self.settings.tutorial_completed = true;
      self.persist_settings();
    }
  }

  fn tutorial_allows_play(&self) -> bool {
    self
      .tutorial_step
      .is_none_or(|step| step.is_practical() || step == TutorialStep::Completed)
  }

  pub fn mission_needs_start(&self) -> bool {
    matches!(self.screen, Screen::Playing)
      && self.transition.is_none()
      && self.tutorial_allows_play()
      && self
        .mission()
        .is_some_and(|m| m.phase() == Phase::Playing && !m.is_running())
  }

  pub fn mark_playing_frame(&mut self, now: Instant) {
    if matches!(self.screen, Screen::Playing) && self.transition.is_none() {
      self.mission_shown = true;
      if !self.suspended && self.tutorial_allows_play() {
        self.activate_mission(now);
      }
    }
  }

  fn activate_mission(&mut self, now: Instant) {
    self.update_mission(now, |mission| {
      mission.tick(now);
      mission.start(now);
    });
  }

  fn on_mission_screen(&self) -> bool {
    !self.suspended && matches!(self.screen, Screen::Playing) && self.transition.is_none()
  }

  pub fn accepts_guesses(&self) -> bool {
    self.on_mission_screen()
      && self.tutorial_allows_play()
      && self
        .mission()
        .is_some_and(|m| m.is_running() && m.phase() == Phase::Playing)
  }

  pub fn accepts_number(&self, number: u8) -> bool {
    self.accepts_guesses()
      && match self.tutorial_step {
        Some(TutorialStep::Destroy) => self.mission().is_some_and(|m| m.round().secret == number),
        _ => true,
      }
  }

  pub fn mission_needs_frame(&self) -> bool {
    self.on_mission_screen()
      && self.mission().is_some_and(|mission| match mission.phase() {
        Phase::HitFeedback => true,
        Phase::Playing => {
          mission.config().time_limit.is_some()
            || matches!(mission.config().level, Some(Level::Easy))
        }
        Phase::Finished(_) => false,
      })
  }

  pub fn outcome(&self) -> Option<Outcome> {
    if let Phase::Finished(outcome) = self.mission()?.phase() {
      return Some(outcome);
    }
    None
  }

  pub fn hit_progress(&self) -> Option<f32> {
    (self.mission()?.phase() == Phase::HitFeedback)
      .then(|| (self.phase_started.elapsed().as_secs_f32() / HIT_DURATION.as_secs_f32()).min(1.0))
  }

  pub fn reset_stats(&mut self) {
    self
      .achievements
      .reset_for_mission(self.mission.as_ref(), Some(&self.stats));
    self.stats = MissionStats::default();
    if let Some(path) = &self.stats_path {
      crate::settings::write_json_reset(path, &self.stats);
    }
  }

  pub fn guess(&mut self, number: u8) -> Option<Feedback> {
    self.guess_at(number, Instant::now())
  }

  fn guess_at(&mut self, number: u8, now: Instant) -> Option<Feedback> {
    if !self.accepts_guesses() {
      return None;
    }
    let round = self.mission()?.round();
    if !round.current_buttons().contains(&number) {
      return None;
    }
    if self.tutorial_step == Some(TutorialStep::Destroy) && number != round.secret {
      return None;
    }
    let range = range_positions(round);
    let attempts = round.attempts;
    let mut feedback = None;
    self.update_mission(now, |mission| feedback = mission.guess(number, now));
    if let Some(feedback) = feedback {
      let penalty = self
        .mission()
        .and_then(|mission| mission.history().last())
        .is_some_and(|guess| guess.penalty);
      if self.settings.vibration_enabled
        && (feedback == Feedback::Hit || self.outcome().is_none())
        && let Some(play) = self.haptic
      {
        play(Haptic::for_guess(feedback, penalty));
      }
      if self.outcome().is_none() {
        self.play_cue(match feedback {
          Feedback::Higher => Cue::Low,
          Feedback::Lower => Cue::High,
          Feedback::Hit => Cue::Hit,
        });
      }
      let start_range = self
        .guess_effect
        .as_ref()
        .filter(|_| attempts > 0)
        .and_then(|effect| Some(effect.range_track(range, effect.progress_at(now)?)))
        .unwrap_or(range);
      self.guess_effect = Some(GuessEffect {
        started: now,
        start_range,
      });
    }
    feedback
  }

  pub fn guess_effect_progress(&self, state: &GameState) -> Option<f32> {
    if state.attempts == 0 {
      return None;
    }
    self.guess_effect.as_ref()?.progress_at(Instant::now())
  }

  pub fn result_progress(&self) -> Option<f32> {
    matches!(
      self.outcome(),
      Some(Outcome::Won | Outcome::AttemptsExhausted | Outcome::TimeExpired)
    )
    .then(|| self.result_effect(RESULT_DURATION))
    .flatten()
  }

  fn result_effect(&self, duration: Duration) -> Option<f32> {
    let elapsed = self.phase_started.elapsed();
    (self.on_mission_screen() && elapsed < duration)
      .then(|| elapsed.as_secs_f32() / duration.as_secs_f32())
  }

  pub fn range_track(&self, state: &GameState, progress: Option<f32>) -> (f32, f32) {
    let target = range_positions(state);
    match (&self.guess_effect, progress) {
      (Some(effect), Some(progress)) => effect.range_track(target, progress),
      _ => target,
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

  pub fn set_theme(&mut self, theme: ThemePref) {
    self.settings.theme = Some(theme);
    self.persist_settings();
  }

  pub fn reset_tutorial(&mut self) {
    self.settings.tutorial_completed = false;
    self.persist_settings();
  }

  pub fn set_appearance(&mut self, appearance: AppearancePref) {
    self.settings.appearance = appearance;
    self.persist_settings();
  }

  pub fn set_window_active(&mut self, active: bool) {
    if self.suspended != active {
      return;
    }
    self.suspended = !active;
    let now = Instant::now();
    if active && self.on_mission_screen() && self.mission_shown && self.tutorial_allows_play() {
      self.activate_mission(now);
    } else if !active {
      self.update_mission(now, |mission| mission.pause(now));
    }
  }

  /// Frontends control background playback independently of mission suspension.
  pub fn audio_active(&mut self, active: bool) {
    self.audio_active = active;
    self.sync_audio();
  }

  pub fn audio_availability(&self) -> Availability {
    self.audio.availability()
  }

  pub fn watch_audio_availability(&self) -> Option<AvailabilityWatch> {
    self.audio.watch_availability()
  }

  pub fn toggle_vibration_setting(&mut self) {
    self.settings.vibration_enabled = !self.settings.vibration_enabled;
    self.persist_settings();
  }

  pub fn toggle_audio_setting(&mut self, ambient: bool) {
    if self.audio_availability() == Availability::Unavailable {
      return;
    }
    if ambient {
      self.settings.ambient_sound = !self.settings.ambient_sound;
    } else {
      self.settings.audio_enabled = !self.settings.audio_enabled;
    }
    self.persist_settings();
    self.sync_audio();
  }

  pub fn set_audio_volume(&mut self, music: bool, volume: u8) {
    let current = if music {
      &mut self.settings.music_volume
    } else {
      &mut self.settings.effects_volume
    };
    let volume = volume.min(100);
    if *current != volume {
      *current = volume;
      self.persist_settings();
      self.sync_audio();
    }
  }

  pub fn set_ambient_track(&mut self, track: AmbientTrack) {
    if self.settings.ambient_track == track {
      return;
    }
    self.settings.ambient_track = track;
    self.persist_settings();
    self.sync_audio();
  }

  pub fn sync_audio(&mut self) {
    self
      .audio
      .set_volumes(self.settings.music_volume, self.settings.effects_volume);
    self.audio.set_enabled(
      self.audio_active && (self.settings.audio_enabled || self.settings.ambient_sound),
    );
    self.audio.set_ambient_track(self.settings.ambient_track);
    self
      .audio
      .set_ambient(self.audio_active && self.settings.ambient_sound);
  }

  /// Plays the achievement notification sound using the current effects settings.
  pub fn play_achievement_cue(&mut self) {
    self.play_cue(Cue::Achievement);
  }

  fn play_cue(&mut self, cue: Cue) {
    if self.settings.audio_enabled {
      self.audio.play(cue);
    }
  }

  pub fn persist_settings(&mut self) {
    if let Some(path) = &self.settings_path {
      self.settings.save(path);
    }
  }

  fn save_stats(&mut self) {
    if let Some(path) = &self.stats_path {
      self.stats.save(path);
    }
  }
}

impl Drop for AppState {
  fn drop(&mut self) {
    self.audio.set_enabled(false);
    if let Some(mission) = &mut self.mission {
      let phase = mission.phase();
      mission.abandon(Instant::now());
      self.achievements.observe_shutdown(mission);
      if phase != mission.phase() && self.stats.record(mission) {
        self.save_stats();
      }
    }
  }
}

pub fn mission_attempts(mission: &MissionState) -> String {
  let limit = mission
    .config()
    .attempt_budget
    .map_or_else(|| "∞".into(), |n| n.to_string());
  format!("{} / {limit}", mission.attempts_spent())
}

pub fn mission_hits(mission: &MissionState) -> String {
  format!("◎ {} / {}", mission.hits(), mission.config().target_count)
}

pub fn difficulty_meta(level: Level) -> String {
  let config = MissionConfig::preset(level);
  let tries = config
    .attempt_budget
    .map_or_else(|| "∞".into(), |n| n.to_string());
  format!(
    "{}–{} · ◎ {} · {}: {tries}",
    config.min,
    config.max,
    config.target_count,
    t!("play.guesses")
  )
}

#[cfg(test)]
mod tests;
