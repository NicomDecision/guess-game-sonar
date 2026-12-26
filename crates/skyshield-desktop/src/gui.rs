use rust_i18n::t;
use skyshield_components::{gui_theme, mission_assets, volume};
use skyshield_core::app::{
  AppState, CustomField, MORPH_DURATION, Screen, ScreenFade, TRANSITION_DURATION, Transition,
  mission_attempts, mission_hits,
};
use skyshield_core::game::mission::{MissionConfig, Outcome, Phase};
use skyshield_core::game::{CUSTOM_KEY, GameState, GuessDirection, Level, Step};
use skyshield_core::settings::{AppearancePref, ThemePref};
use skyshield_core::tutorial::TutorialStep;
use skyshield_locales::Lang;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

mod achievements;
mod menu;
mod modals;
mod playing;
mod settings;
mod shell;
mod stats;
#[cfg(not(target_os = "macos"))]
use gpui_kit::component::TitleBar;
use gpui_kit::{component::theme::Theme, *};
use gui_theme::{
  APPEARANCE_OPTIONS, GuiPalette, StatEmoji, THEME_OPTIONS, accent_soft, appearance_override,
  border_strong, border_subtle, stat_emoji, with_alpha,
};

const FLIGHT_DURATION: std::time::Duration = std::time::Duration::from_millis(280);
const PALETTE_DURATION: std::time::Duration = std::time::Duration::from_millis(240);
const PLAY_TOP_PAD: f32 = 16.0;
const CONTENT_GAP: f32 = 14.0;
// Keep the guess history row (track dots + chips) to one row so the page height stays put while playing.
const RECENT_GUESS_LIMIT: usize = 6;

actions!(skyshield_game, [SwitchWinButton, QuitGame]);

fn key_bindings() -> [KeyBinding; 4] {
  let quit_key = if cfg!(target_os = "macos") {
    "cmd-q"
  } else {
    "ctrl-q"
  };
  [
    KeyBinding::new("tab", SwitchWinButton, Some("SkyShieldWin")),
    KeyBinding::new("shift-tab", SwitchWinButton, Some("SkyShieldWin")),
    KeyBinding::new(quit_key, QuitGame, Some("SkyShield")),
    KeyBinding::new(quit_key, QuitGame, Some("SkyShieldWin")),
  ]
}

// Guess-chip animation state: the desktop view alone tracks where a chip flew.
struct GuessFlight {
  number: u8,
  from: Bounds<Pixels>,
  to: Option<Bounds<Pixels>>,
  started: Option<Instant>,
}

struct PaletteTransition {
  from: GuiPalette,
  target: GuiPalette,
  started: Instant,
}

impl PaletteTransition {
  fn current(&self, now: Instant) -> GuiPalette {
    let progress =
      now.saturating_duration_since(self.started).as_secs_f32() / PALETTE_DURATION.as_secs_f32();
    self
      .from
      .interpolate(self.target, ease_in_out(progress.clamp(0.0, 1.0)))
  }
}

pub struct SkyShieldApp {
  app: AppState,
  loading: bool,
  splash_frame: Option<Instant>,
  menu_frame: Option<Instant>,
  toast_scheduled: Option<skyshield_core::achievements::AchievementId>,
  initial_level: Option<Level>,
  palette: GuiPalette,
  palette_transition: Option<PaletteTransition>,
  language_picker: Entity<settings::LanguagePicker>,
  ambient_track_picker: Entity<settings::AmbientTrackPicker>,
  movement_picker: Entity<settings::MovementPicker>,
  time_slider: Entity<gpui_kit::base::slider::SliderState>,
  volume_sliders: [Entity<gpui_kit::base::slider::SliderState>; 2],
  confirm_stats_reset: bool,
  focus_handle: FocusHandle,
  win_selected: usize,
  confirm_quit: bool,
  flight: Option<GuessFlight>,
  playing_scroll: ScrollHandle,
  candidate_selected: Option<usize>,
  candidate_numbers: Rc<RefCell<Vec<u8>>>,
  candidate_bounds: Rc<RefCell<Vec<Bounds<Pixels>>>>,
  chip_numbers: Rc<RefCell<Vec<Option<u8>>>>,
  chip_bounds: Rc<RefCell<Vec<Bounds<Pixels>>>>,
  radar_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
  attempt_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
  countdown_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
  numberline_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
  candidates_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
}

impl SkyShieldApp {
  pub fn new(initial_level: Option<Level>, window: &mut Window, cx: &mut Context<Self>) -> Self {
    cx.bind_keys(key_bindings());
    mission_assets::register_font(cx);
    let app = AppState::with_paths(Screen::Splash, None, None);
    Self::sync_appearance(app.settings.appearance, window, cx);
    let language_picker = Self::language_picker(app.settings.language, window, cx);
    let ambient_track_picker = Self::ambient_track_picker(app.settings.ambient_track, window, cx);
    let custom_config = settings::custom_config(&app);
    let movement_picker = Self::movement_picker(custom_config, window, cx);
    let time_slider = Self::time_slider(
      custom_config.time_limit.map_or(0, |limit| limit.as_secs()),
      cx,
    );
    let palette = GuiPalette::for_theme(
      app.settings.theme.unwrap_or_default(),
      Theme::global(cx).is_dark(),
    );
    let this = Self {
      volume_sliders: Self::volume_sliders(&app, cx),
      app,
      loading: true,
      splash_frame: None,
      menu_frame: None,
      toast_scheduled: None,
      initial_level,
      palette,
      palette_transition: None,
      language_picker,
      ambient_track_picker,
      movement_picker,
      time_slider,
      confirm_stats_reset: false,
      focus_handle: cx.focus_handle(),
      win_selected: 0,
      confirm_quit: false,
      flight: None,
      playing_scroll: ScrollHandle::new(),
      candidate_selected: None,
      candidate_numbers: Rc::new(RefCell::new(Vec::new())),
      candidate_bounds: Rc::new(RefCell::new(Vec::new())),
      chip_numbers: Rc::new(RefCell::new(Vec::new())),
      chip_bounds: Rc::new(RefCell::new(Vec::new())),
      radar_bounds: Rc::new(RefCell::new(None)),
      attempt_bounds: Rc::new(RefCell::new(None)),
      countdown_bounds: Rc::new(RefCell::new(None)),
      numberline_bounds: Rc::new(RefCell::new(None)),
      candidates_bounds: Rc::new(RefCell::new(None)),
    };
    cx.observe_window_activation(window, |this, window, cx| {
      this.app.set_window_active(window.is_window_active());
      cx.notify();
    })
    .detach();
    cx.observe_window_appearance(window, |this, window, cx| {
      if this.app.settings.appearance == AppearancePref::Auto {
        Theme::sync_system_appearance(Some(window), cx);
        cx.notify();
      }
    })
    .detach();
    cx.spawn_in(window, async move |entity, cx| {
      let mut app = cx
        .background_executor()
        .spawn(async { AppState::load() })
        .await;
      let _ = entity.update_in(cx, |this, window, cx| {
        Self::sync_appearance(app.settings.appearance, window, cx);
        this.language_picker = Self::language_picker(app.settings.language, window, cx);
        this.ambient_track_picker =
          Self::ambient_track_picker(app.settings.ambient_track, window, cx);
        let custom_config = settings::custom_config(&app);
        this.movement_picker = Self::movement_picker(custom_config, window, cx);
        this.time_slider = Self::time_slider(
          custom_config.time_limit.map_or(0, |limit| limit.as_secs()),
          cx,
        );
        this.volume_sliders = Self::volume_sliders(&app, cx);
        app.set_window_active(window.is_window_active());
        app.achievements.record_launch();
        app.audio_active(true);
        this.app = app;
        this.loading = false;
        cx.notify();
      });
    })
    .detach();
    window.focus(&this.focus_handle, cx);
    this
  }

  fn reset_playing_view(&mut self) {
    self.playing_scroll.set_offset(point(px(0.0), px(0.0)));
    self.win_selected = 0;
    self.candidate_selected = None;
    self.flight = None;
  }

  fn start_game(&mut self, level: Level, window: &mut Window, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(window, cx);
    }
    self.reset_playing_view();
    self.app.request_start_game(level, true);
    window.focus(&self.focus_handle, cx);
    cx.notify();
  }

  fn accept_tutorial(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(window, cx);
    }
    self.reset_playing_view();
    self.app.accept_tutorial_offer(true);
    window.focus(&self.focus_handle, cx);
    cx.notify();
  }

  pub(super) fn launch_tutorial(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(window, cx);
    }
    self.reset_playing_view();
    self.app.start_tutorial(true);
    window.focus(&self.focus_handle, cx);
    cx.notify();
  }

  fn skip_tutorial(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(window, cx);
    }
    self.reset_playing_view();
    self.app.skip_tutorial_offer(true);
    window.focus(&self.focus_handle, cx);
    cx.notify();
  }

  fn finish_tutorial(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    self.app.dismiss_tutorial();
    self.begin_transition(Screen::Menu { selected: 0 }, window, cx);
  }

  fn replay(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(window, cx);
    }
    self.app.replay();
    self.playing_scroll.set_offset(point(px(0.0), px(0.0)));
    self.flight = None;
    self.win_selected = 0;
    self.candidate_selected = None;
    window.focus(&self.focus_handle, cx);
    cx.notify();
  }

  fn begin_transition(&mut self, target: Screen, window: &mut Window, cx: &mut Context<Self>) {
    if let Screen::CustomSetup(config) = target {
      self.movement_picker = Self::movement_picker(config, window, cx);
      self.time_slider =
        Self::time_slider(config.time_limit.map_or(0, |limit| limit.as_secs()), cx);
    }
    self.finish_transition(window, cx);
    self.flight = None;
    self.app.begin_transition(
      target,
      !(cx.reduce_motion() || self.app.settings.reduced_motion),
    );
    window.focus(&self.focus_handle, cx);
    cx.notify();
  }

  pub(super) fn content_fade_duration(&self) -> std::time::Duration {
    if self
      .app
      .transition
      .as_ref()
      .is_some_and(|transition| transition.is_morph(&self.app.screen))
    {
      MORPH_DURATION
    } else {
      TRANSITION_DURATION
    }
  }

  fn finish_transition(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    if self.app.finish_transition() {
      window.focus(&self.focus_handle, cx);
      cx.notify();
    }
  }

  fn show_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    if matches!(self.app.tutorial_step(), Some(step) if step != TutorialStep::Completed) {
      return;
    }
    if self.app.transition.is_some() {
      self.finish_transition(window, cx);
    }
    if !matches!(self.app.screen, Screen::Menu { .. }) {
      self.begin_transition(Screen::Menu { selected: 0 }, window, cx);
    }
  }

  fn guess(&mut self, number: u8, window: &mut Window, cx: &mut Context<Self>) -> bool {
    if self.app.transition.is_some() {
      self.finish_transition(window, cx);
    }
    let accepted = self.app.guess(number).is_some();
    if accepted {
      self.candidate_selected = None;
    }
    cx.notify();
    accepted
  }

  fn start_custom_game(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    self.finish_transition(window, cx);
    self.reset_playing_view();
    self.app.request_custom_game(true);
    window.focus(&self.focus_handle, cx);
    cx.notify();
  }

  fn set_language(&mut self, language: Option<Lang>, cx: &mut Context<Self>) {
    self.app.set_language(language);
    cx.notify();
  }

  fn set_appearance(
    &mut self,
    appearance: AppearancePref,
    window: &mut Window,
    cx: &mut Context<Self>,
  ) {
    if self.app.settings.appearance == appearance {
      return;
    }
    self.app.set_appearance(appearance);
    Self::sync_appearance(appearance, window, cx);
    cx.notify();
  }

  fn sync_appearance(appearance: AppearancePref, window: &mut Window, cx: &mut Context<Self>) {
    if let Some(mode) = appearance_override(appearance) {
      Theme::change(mode, None, cx);
    } else {
      Theme::sync_system_appearance(Some(window), cx);
    }
  }

  fn set_theme(&mut self, theme: ThemePref, cx: &mut Context<Self>) {
    self.app.set_theme(theme);
    cx.notify();
  }

  fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    if matches!(self.app.tutorial_step(), Some(step) if step != TutorialStep::Completed) {
      return;
    }
    if self.app.transition.is_some() {
      self.finish_transition(window, cx);
    }
    if matches!(self.app.screen, Screen::Settings) {
      return;
    }
    self.app.remember_settings_return();
    self.begin_transition(Screen::Settings, window, cx);
    let mut status = self.app.audio_availability();
    if let Some(watch) = self.app.watch_audio_availability() {
      cx.spawn_in(window, async move |entity, cx| {
        while let Some(next) = watch.changed(status).await {
          status = next;
          if entity.update_in(cx, |_, _, cx| cx.notify()).is_err()
            || status == skyshield_core::audio::Availability::Unavailable
          {
            break;
          }
        }
      })
      .detach();
    }
  }

  fn close_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(window, cx);
    }
    let target = self.app.take_settings_return(Screen::Menu { selected: 0 });
    self.begin_transition(target, window, cx);
  }

  fn handle_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
    let key = event.keystroke.key.as_str();
    if matches!(self.app.screen, Screen::Splash) && self.app.transition.is_none() {
      return;
    }

    if self.confirm_stats_reset {
      if key == "escape" {
        self.confirm_stats_reset = false;
        cx.notify();
      }
      return;
    }

    if self.confirm_quit {
      match key {
        "escape" => {
          self.confirm_quit = false;
          cx.notify();
        }
        "enter" => cx.quit(),
        _ => {}
      }
      return;
    }

    if self.app.transition.is_some() {
      self.finish_transition(window, cx);
    }

    if self.app.tutorial_offer_pending() {
      if key == "escape" {
        self.app.dismiss_tutorial_offer();
        cx.notify();
      }
      return;
    }

    if let Some(step) = self.app.tutorial_step() {
      if step == TutorialStep::Completed {
        if matches!(key, "enter" | "escape" | " ") {
          self.finish_tutorial(window, cx);
        }
        return;
      }
      if key == "escape" {
        return;
      }
      if step.is_practical() {
        if key == "r" {
          return;
        }
      } else {
        if matches!(key, "enter" | " ") {
          self.app.tutorial_next(Instant::now());
          cx.notify();
        }
        return;
      }
    }

    if key == "escape" {
      match self.app.screen {
        Screen::Settings => self.close_settings(window, cx),
        Screen::Playing | Screen::Stats | Screen::CustomSetup(_) => {
          self.show_menu(window, cx);
        }
        Screen::Splash => {}
        Screen::Menu { .. } => {
          self.confirm_quit = true;
          cx.notify();
        }
      }
      return;
    }

    match &mut self.app.screen {
      Screen::Menu { selected } => match key {
        "1" => self.start_game(Level::Easy, window, cx),
        "2" => self.start_game(Level::Medium, window, cx),
        "3" => self.start_game(Level::Hard, window, cx),
        "4" => self.start_game(Level::Extreme, window, cx),
        "up" | "k" => {
          *selected = selected.saturating_sub(1);
          cx.notify();
        }
        "down" | "j" => {
          *selected = (*selected + 1).min(Level::ALL.len() - 1);
          cx.notify();
        }
        "enter" => {
          let level = Level::ALL[*selected];
          self.start_game(level, window, cx);
        }
        _ => {}
      },
      Screen::Playing => {
        if self.app.outcome().is_some() {
          match key {
            "enter" => {
              if self.win_selected == 0 {
                self.replay(window, cx);
              } else {
                self.show_menu(window, cx);
              }
            }
            "y" | "r" => self.replay(window, cx),
            "n" => cx.quit(),
            _ => {}
          }
        } else {
          match key {
            "r" => self.replay(window, cx),
            "left" | "right" | "up" | "down" if self.app.accepts_guesses() => {
              let len = self
                .app
                .mission()
                .map_or(0, |m| m.round().current_buttons().len());
              let offset = match key {
                "left" => -1,
                "right" => 1,
                "up" => -5,
                _ => 5,
              };
              self.candidate_selected = Some(self.candidate_selected.map_or(0, |index| {
                index
                  .saturating_add_signed(offset)
                  .min(len.saturating_sub(1))
              }));
              cx.notify();
            }
            "enter" if self.app.accepts_guesses() => {
              let selected = self.candidate_selected.and_then(|index| {
                self
                  .app
                  .mission()?
                  .round()
                  .current_buttons()
                  .get(index)
                  .copied()
              });
              if let Some(number) = selected {
                self.guess(number, window, cx);
              }
            }
            _ if self.app.mission().is_some_and(|m| m.round().max <= 10) => {
              if let Some(n) = key_to_easy_number(key) {
                self.guess(n, window, cx);
              }
            }
            _ => {}
          }
        }
      }
      Screen::Splash | Screen::Settings | Screen::Stats | Screen::CustomSetup(_) => {}
    }
  }
}

impl Focusable for SkyShieldApp {
  fn focus_handle(&self, _: &App) -> FocusHandle {
    self.focus_handle.clone()
  }
}

impl Render for SkyShieldApp {
  fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    if cx.reduce_motion() || self.app.settings.reduced_motion {
      self.finish_transition(window, cx);
    }
    let now = Instant::now();
    let reduced_motion = cx.reduce_motion() || self.app.settings.reduced_motion;
    let menu_on_screen = matches!(self.app.screen, Screen::Menu { .. });
    if menu_on_screen {
      self.menu_frame.get_or_insert(now);
    } else {
      self.menu_frame = None;
    }
    if menu_on_screen && !reduced_motion {
      cx.on_next_frame(window, |_, _, cx| cx.notify());
    }
    if matches!(self.app.screen, Screen::Splash) && self.app.transition.is_none() {
      if skyshield_core::app::splash_ready(self.splash_frame, now, !self.loading, reduced_motion) {
        self
          .app
          .begin_transition(Screen::Menu { selected: 0 }, !reduced_motion);
      } else if self.splash_frame.is_none() || !reduced_motion {
        cx.on_next_frame(window, |this, _, cx| {
          this.splash_frame.get_or_insert_with(Instant::now);
          cx.notify();
        });
      }
    }
    if matches!(self.app.screen, Screen::Menu { .. })
      && self.app.transition.is_none()
      && let Some(level) = self.initial_level.take()
    {
      self.app.request_start_game(level, true);
    }
    if self.app.mission_needs_start() {
      let mission_id = self.app.mission().map(|mission| mission.id());
      cx.on_next_frame(window, move |this, _, cx| {
        if mission_id == this.app.mission().map(|mission| mission.id()) {
          this.app.mark_playing_frame(Instant::now());
        }
        cx.notify();
      });
    }
    self.app.advance_mission(now, reduced_motion);
    let toast = self.app.achievements.notification(now);
    if toast != self.toast_scheduled {
      self.toast_scheduled = toast;
      if toast.is_some() {
        self.app.play_achievement_cue();
        cx.spawn_in(window, async move |entity, cx| {
          cx.background_executor()
            .timer(skyshield_core::achievements::NOTIFICATION_DURATION)
            .await;
          let _ = entity.update_in(cx, |_, _, cx| cx.notify());
        })
        .detach();
      }
    }
    let animate = matches!(self.app.screen, Screen::Playing)
      && self
        .app
        .mission()
        .is_some_and(|mission| mission.phase() == Phase::Playing)
      || self.app.result_progress().is_some();
    if self.app.mission_needs_frame() || (animate && !reduced_motion) {
      cx.on_next_frame(window, |_, _, cx| cx.notify());
    }
    if self
      .app
      .tutorial_step()
      .is_some_and(|step| step != TutorialStep::Completed)
    {
      cx.on_next_frame(window, |_, _, cx| cx.notify());
    }

    let dark = Theme::global(cx).is_dark();
    let target = GuiPalette::for_theme(self.app.settings.theme.unwrap_or_default(), dark);
    if cx.reduce_motion() || self.app.settings.reduced_motion {
      self.palette = target;
      self.palette_transition = None;
    } else {
      if let Some(transition) = &self.palette_transition {
        self.palette = transition.current(now);
      }
      if self
        .palette_transition
        .as_ref()
        .map_or(self.palette, |t| t.target)
        != target
      {
        self.palette_transition = Some(PaletteTransition {
          from: self.palette,
          target,
          started: now,
        });
      }
      if let Some(transition) = &self.palette_transition {
        if now.saturating_duration_since(transition.started) >= PALETTE_DURATION {
          self.palette = transition.target;
          self.palette_transition = None;
        } else {
          cx.on_next_frame(window, |_, _, cx| cx.notify());
        }
      }
    }
    let palette = self.palette;

    if let Some(flight) = &mut self.flight
      && flight.to.is_none()
      && !(cx.reduce_motion() || self.app.settings.reduced_motion)
    {
      let numbers = self.chip_numbers.borrow();
      let bounds = self.chip_bounds.borrow();
      if let Some(index) = numbers.iter().rposition(|n| *n == Some(flight.number))
        && let Some(bound) = bounds.get(index)
      {
        flight.to = Some(*bound);
      }
    }

    let viewport_size = window.viewport_size();
    let width = f32::from(viewport_size.width);
    let body = match &self.app.transition {
      Some(trans) => self.render_transition(trans, width, palette, cx),
      None => self.render_screen(&self.app.screen, width, palette, ScreenFade::None, cx),
    };

    if self.app.transition.is_some() && !(cx.reduce_motion() || self.app.settings.reduced_motion) {
      cx.on_next_frame(window, |this, window, cx| {
        let done = this
          .app
          .transition
          .as_ref()
          .is_none_or(|t| t.is_finished(&this.app.screen));
        if done {
          this.finish_transition(window, cx);
        }
        cx.notify();
      });
    }

    if self.flight.is_some() && !(cx.reduce_motion() || self.app.settings.reduced_motion) {
      cx.on_next_frame(window, |this, _, cx| {
        let done = this
          .flight
          .as_ref()
          .is_some_and(|f| f.started.is_some_and(|s| s.elapsed() >= FLIGHT_DURATION));
        if done {
          this.flight = None;
        }
        cx.notify();
      });
    }

    let result_modal = !self.confirm_quit
      && self.app.transition.is_none()
      && self.app.tutorial_step().is_none()
      && matches!(self.app.screen, Screen::Playing)
      && self.app.outcome().is_some();
    let mut root = div()
      .relative()
      .key_context(if result_modal {
        "SkyShieldWin"
      } else {
        "SkyShield"
      })
      .track_focus(&self.focus_handle)
      .on_action(cx.listener(|this, _: &SwitchWinButton, _, cx| {
        this.win_selected = 1 - this.win_selected;
        cx.notify();
      }))
      .on_action(cx.listener(|this, _: &QuitGame, _, cx| {
        if matches!(this.app.screen, Screen::Splash) {
          return;
        }
        this.confirm_stats_reset = false;
        this.confirm_quit = true;
        cx.notify();
      }))
      .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
        this.handle_key(event, window, cx);
      }))
      .flex()
      .flex_col()
      .size_full()
      .bg(rgb(palette.background))
      .child(self.render_title_bar(palette, cx))
      .child(body);

    // Version badge and bug-report link: small and muted, above the screens but below the modals.
    if self.app.transition.is_none()
      && !matches!(self.app.screen, Screen::Splash | Screen::Menu { .. })
    {
      root = root.child(
        div()
          .absolute()
          .right(px(8.0))
          .bottom(px(8.0))
          .child(skyshield_components::version_badge::version_badge(palette)),
      );
    }

    if let Some(flight) = &self.flight
      && let Some(to) = &flight.to
    {
      root = root.child(self.render_guess_flight(palette, flight, to));
    }

    if self.app.tutorial_offer_pending() {
      root = root.child(self.render_tutorial_offer_modal(palette, cx));
    } else if self.app.tutorial_step() == Some(TutorialStep::Completed) {
      root = root.child(self.render_tutorial_completion_modal(palette, cx));
    } else if let Some(step) = self.app.tutorial_step()
      && self.app.transition.is_none()
      && matches!(self.app.screen, Screen::Playing)
    {
      root = root.child(self.render_tutorial_overlay(palette, step, window, cx));
    }

    if self.confirm_quit {
      root = root.child(self.render_quit_modal(palette, cx));
    } else if self.confirm_stats_reset {
      root = root.child(self.render_stats_reset_modal(palette, cx));
    }

    if let Some(id) = toast {
      root = root.child(
        div()
          .absolute()
          .top(px(50.0))
          .right(px(12.0))
          .max_w(px(300.0))
          .child(achievements::toast(id, palette)),
      );
    }

    root
  }
}

fn key_to_easy_number(key: &str) -> Option<u8> {
  match key {
    "1" => Some(1),
    "2" => Some(2),
    "3" => Some(3),
    "4" => Some(4),
    "5" => Some(5),
    "6" => Some(6),
    "7" => Some(7),
    "8" => Some(8),
    "9" => Some(9),
    "0" => Some(10),
    _ => None,
  }
}

fn content_out_anim() -> Animation {
  content_out_anim_for(TRANSITION_DURATION)
}

fn content_out_anim_for(duration: std::time::Duration) -> Animation {
  Animation::new(duration).with_easing(content_out_progress)
}

fn content_in_anim() -> Animation {
  content_in_anim_for(TRANSITION_DURATION)
}

fn content_in_anim_for(duration: std::time::Duration) -> Animation {
  Animation::new(duration).with_easing(content_in_progress)
}

fn content_out_progress(d: f32) -> f32 {
  ease_in_out((d / 0.6).min(1.0))
}

fn content_in_progress(d: f32) -> f32 {
  ease_in_out(((d - 0.6) / 0.4).max(0.0))
}

fn ease_in_out(d: f32) -> f32 {
  if d < 0.5 {
    2.0 * d * d
  } else {
    1.0 - (-2.0 * d + 2.0).powi(2) / 2.0
  }
}

#[cfg(test)]
mod tests;
