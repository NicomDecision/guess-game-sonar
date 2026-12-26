use gpui::{
  AnimationExt, AssetSource, Bounds, Context, Entity, FontWeight, Pixels, Render, Window, div,
  prelude::*, px, rgb, rgba,
};
use gpui_kit::assets::{IconName, icon_assets};
use gpui_kit::component::Icon;
use gpui_kit::component::theme::Theme;
#[cfg(any(target_os = "ios", feature = "test-support"))]
use gpui_kit::component::theme::ThemeMode;
use rust_i18n::t;
use skyshield_components::gui_theme::{
  APPEARANCE_OPTIONS, GuiPalette, THEME_OPTIONS, accent_soft, appearance_override, border_strong,
  border_subtle, with_alpha,
};
use skyshield_core::app::{
  AppState, CustomField, MORPH_DURATION, Screen, ScreenFade, TRANSITION_DURATION, Transition,
};
use skyshield_core::game::mission::{MissionConfig, Outcome, Phase};
use skyshield_core::game::{GameState, Level, Step};
use skyshield_core::settings::{AppearancePref, ThemePref};
use skyshield_core::tutorial::TutorialStep;
use skyshield_locales::Lang;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use skyshield_components::{mission_assets, volume};

mod achievements;
mod menu;
mod modals;
mod playing;
mod settings;
mod shell;
mod stats;

icon_assets!(MobileIconAssets, [Settings, ChevronDown]);

// Android reports its real safe-area insets shortly after the window opens.
// Until then, pad by a typical status bar height so nothing sits under it.
#[cfg(target_os = "android")]
const ANDROID_STATUS_BAR_FALLBACK: f32 = 24.0;
#[cfg(target_os = "android")]
const ANDROID_INSET_GRACE: std::time::Duration = std::time::Duration::from_secs(2);
use skyshield_components::screens::gameplay::{FLIGHT_DURATION, GuessFlight};
const PALETTE_DURATION: std::time::Duration = std::time::Duration::from_millis(250);

// Space kept above the safe area for the floating version badge (8px offset + text_xs).
pub(super) const VERSION_BADGE_CLEARANCE: f32 = 20.0;
const PLAY_TOP_PAD: f32 = 12.0;
const CONTENT_GAP: f32 = 12.0;

struct PaletteTransition {
  from: GuiPalette,
  to: GuiPalette,
  started: Instant,
}

impl PaletteTransition {
  fn palette_at(&self, now: Instant) -> GuiPalette {
    let progress =
      now.saturating_duration_since(self.started).as_secs_f32() / PALETTE_DURATION.as_secs_f32();
    self
      .from
      .interpolate(self.to, ease_in_out(progress.clamp(0.0, 1.0)))
  }
}

pub struct MobileSkyShield {
  app: AppState,
  loading: bool,
  splash_frame: Option<Instant>,
  menu_frame: Option<Instant>,
  toast_scheduled: Option<skyshield_core::achievements::AchievementId>,
  palette_transition: Option<PaletteTransition>,
  language_picker: Entity<settings::LanguagePicker>,
  ambient_track_picker: Entity<settings::AmbientTrackPicker>,
  movement_picker: Entity<settings::MovementPicker>,
  time_slider: Entity<gpui_kit::base::slider::SliderState>,
  volume_sliders: [Entity<gpui_kit::base::slider::SliderState>; 2],
  confirm_stats_reset: bool,
  flight: Option<GuessFlight>,
  candidate_numbers: Rc<RefCell<Vec<u8>>>,
  candidate_bounds: Rc<RefCell<Vec<Bounds<Pixels>>>>,
  chip_numbers: Rc<RefCell<Vec<Option<u8>>>>,
  chip_bounds: Rc<RefCell<Vec<Bounds<Pixels>>>>,
  radar_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
  attempt_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
  countdown_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
  numberline_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
  candidates_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
  #[cfg(target_os = "android")]
  created_at: std::time::Instant,
  #[cfg(target_os = "android")]
  status_bar_style: Option<(u32, bool)>,
}

impl MobileSkyShield {
  pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
    #[cfg(target_os = "android")]
    {
      let dark = Theme::global(cx).is_dark();
      if let Some(window) =
        gpui_mobile::android::jni::platform().and_then(|platform| platform.primary_window())
      {
        window.set_appearance(if dark {
          gpui_mobile::android::window::WindowAppearance::Dark
        } else {
          gpui_mobile::android::window::WindowAppearance::Light
        });
      }
    }

    mission_assets::register_font(cx);
    let app = AppState::with_paths(Screen::Splash, None, None);
    let mut this = Self::with_app(app, window, cx);
    this.loading = true;
    #[cfg(target_os = "android")]
    cx.spawn_in(window, async move |entity, cx| {
      while let Some(event) = crate::back::next().await {
        if entity
          .update_in(cx, |this, window, cx| {
            crate::back::handle(event, || !this.system_back(window, cx));
          })
          .is_err()
        {
          return;
        }
      }
    })
    .detach();
    cx.spawn_in(window, async move |entity, cx| {
      let mut app = cx
        .background_executor()
        .spawn(async { AppState::load() })
        .await;
      let _ = entity.update_in(cx, |this, window, cx| {
        if let Some(mode) = appearance_override(app.settings.appearance) {
          Theme::change(mode, None, cx);
        }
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
        crate::launch::record(&mut app.achievements);
        app.audio_active(window.is_window_active());
        app.set_haptic(crate::haptics::play);
        this.app = app;
        this.loading = false;
        cx.notify();
      });
    })
    .detach();
    this
  }

  // Entry point for tests: run against an `AppState` built on explicit paths.
  fn with_app(app: AppState, window: &mut Window, cx: &mut Context<Self>) -> Self {
    if let Some(mode) = appearance_override(app.settings.appearance) {
      Theme::change(mode, None, cx);
    }
    let language_picker = Self::language_picker(app.settings.language, window, cx);
    let ambient_track_picker = Self::ambient_track_picker(app.settings.ambient_track, window, cx);
    let custom_config = settings::custom_config(&app);
    let movement_picker = Self::movement_picker(custom_config, window, cx);
    let time_slider = Self::time_slider(
      custom_config.time_limit.map_or(0, |limit| limit.as_secs()),
      cx,
    );
    let volume_sliders = Self::volume_sliders(&app, cx);
    let mut this = Self {
      volume_sliders,
      app,
      loading: false,
      splash_frame: None,
      menu_frame: None,
      toast_scheduled: None,
      palette_transition: None,
      language_picker,
      ambient_track_picker,
      movement_picker,
      time_slider,
      confirm_stats_reset: false,
      flight: None,
      candidate_numbers: Rc::new(RefCell::new(Vec::new())),
      candidate_bounds: Rc::new(RefCell::new(Vec::new())),
      chip_numbers: Rc::new(RefCell::new(Vec::new())),
      chip_bounds: Rc::new(RefCell::new(Vec::new())),
      radar_bounds: Rc::new(RefCell::new(None)),
      attempt_bounds: Rc::new(RefCell::new(None)),
      countdown_bounds: Rc::new(RefCell::new(None)),
      numberline_bounds: Rc::new(RefCell::new(None)),
      candidates_bounds: Rc::new(RefCell::new(None)),
      #[cfg(target_os = "android")]
      created_at: std::time::Instant::now(),
      #[cfg(target_os = "android")]
      status_bar_style: None,
    };
    #[cfg(target_os = "ios")]
    log::info!(
      target: "startup",
      "bounds={:?} viewport={:?} scale={}",
      window.bounds(),
      window.viewport_size(),
      window.scale_factor()
    );
    #[cfg(any(target_os = "ios", feature = "test-support"))]
    cx.observe_global::<crate::IosPreferences>(|this, cx| {
      if this.app.settings.appearance == AppearancePref::Auto {
        let preferences = *cx.global::<crate::IosPreferences>();
        this.palette_transition = None;
        Self::sync_ios_appearance(preferences.dark, cx);
      }
    })
    .detach();
    cx.observe_window_activation(window, |this, window, cx| {
      this.app.set_window_active(window.is_window_active());
      this.app.audio_active(window.is_window_active());
      cx.notify();
    })
    .detach();
    #[cfg(not(target_os = "ios"))]
    cx.observe_window_appearance(window, |this, window, cx| {
      if this.app.settings.appearance == AppearancePref::Auto {
        this.palette_transition = None;
        Theme::sync_system_appearance(Some(window), cx);
        cx.notify();
      }
    })
    .detach();
    this.app.audio_active(window.is_window_active());
    this.app.set_haptic(crate::haptics::play);
    this
  }

  #[cfg(any(target_os = "ios", feature = "test-support"))]
  fn sync_ios_appearance(dark: bool, cx: &mut Context<Self>) {
    Theme::change(
      if dark {
        ThemeMode::Dark
      } else {
        ThemeMode::Light
      },
      None,
      cx,
    );
    cx.notify();
  }

  fn start_game(&mut self, level: Level, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(cx);
    }
    self.flight = None;
    self.app.request_start_game(level, true);
    cx.notify();
  }

  fn accept_tutorial(&mut self, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(cx);
    }
    self.flight = None;
    self.app.accept_tutorial_offer(true);
    cx.notify();
  }

  pub(super) fn launch_tutorial(&mut self, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(cx);
    }
    self.flight = None;
    self.app.start_tutorial(true);
    cx.notify();
  }

  fn skip_tutorial(&mut self, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(cx);
    }
    self.flight = None;
    self.app.skip_tutorial_offer(true);
    cx.notify();
  }

  fn finish_tutorial(&mut self, cx: &mut Context<Self>) {
    self.app.dismiss_tutorial();
    self.begin_transition(Screen::Menu { selected: 0 }, cx);
  }

  fn replay(&mut self, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(cx);
    }
    self.app.replay();
    self.flight = None;
    cx.notify();
  }

  fn begin_transition(&mut self, target: Screen, cx: &mut Context<Self>) {
    self.finish_transition(cx);
    self.flight = None;
    self.app.begin_transition(
      target,
      !(cx.reduce_motion() || self.app.settings.reduced_motion),
    );
    cx.notify();
  }

  fn finish_transition(&mut self, cx: &mut Context<Self>) {
    if self.app.finish_transition() {
      cx.notify();
    }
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

  #[cfg(any(target_os = "android", test))]
  fn system_back(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
    if gpui_kit::base::GlobalState::is_in_deferred_context(cx) {
      if let Some(focus) = window.focused(cx) {
        focus.dispatch_action(&gpui_kit::base::actions::Cancel, window, cx);
      }
    } else if self.confirm_stats_reset {
      self.confirm_stats_reset = false;
      cx.notify();
    } else if self.app.tutorial_offer_pending() {
      self.app.dismiss_tutorial_offer();
      cx.notify();
    } else {
      self.finish_transition(cx);
      match self.app.screen {
        Screen::Settings => self.close_settings(cx),
        Screen::Stats | Screen::CustomSetup(_) => self.show_menu(cx),
        Screen::Splash | Screen::Menu { .. } | Screen::Playing => return false,
      }
    }
    true
  }

  fn show_menu(&mut self, cx: &mut Context<Self>) {
    if matches!(self.app.tutorial_step(), Some(step) if step != TutorialStep::Completed) {
      return;
    }
    self.begin_transition(Screen::Menu { selected: 0 }, cx);
  }

  fn guess(&mut self, number: u8, cx: &mut Context<Self>) -> bool {
    if self.app.transition.is_some() {
      self.finish_transition(cx);
    }
    let accepted = self.app.guess(number).is_some();
    cx.notify();
    accepted
  }

  fn open_settings(&mut self, cx: &mut Context<Self>) {
    if matches!(self.app.tutorial_step(), Some(step) if step != TutorialStep::Completed) {
      return;
    }
    if self.app.transition.is_some() {
      self.finish_transition(cx);
    }
    if matches!(self.app.screen, Screen::Settings) {
      return;
    }
    self.app.remember_settings_return();
    self.begin_transition(Screen::Settings, cx);
  }

  fn close_settings(&mut self, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(cx);
    }
    let target = self.app.take_settings_return(Screen::Menu { selected: 0 });
    self.begin_transition(target, cx);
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
    let now = Instant::now();
    let old_dark = Theme::global(cx).is_dark();
    let from = self.current_palette(
      old_dark,
      now,
      cx.reduce_motion() || self.app.settings.reduced_motion,
    );
    self.app.set_appearance(appearance);
    if let Some(mode) = appearance_override(appearance) {
      Theme::change(mode, None, cx);
    } else {
      #[cfg(any(target_os = "ios", feature = "test-support"))]
      if let Some(preferences) = cx.try_global::<crate::IosPreferences>().copied() {
        Self::sync_ios_appearance(preferences.dark, cx);
      } else {
        Theme::sync_system_appearance(Some(window), cx);
      }
      #[cfg(not(any(target_os = "ios", feature = "test-support")))]
      Theme::sync_system_appearance(Some(window), cx);
    }
    let dark = Theme::global(cx).is_dark();
    if dark != old_dark {
      self.transition_palette(
        from,
        dark,
        now,
        cx.reduce_motion() || self.app.settings.reduced_motion,
      );
    }
    cx.notify();
  }

  fn set_theme(&mut self, theme: ThemePref, cx: &mut Context<Self>) {
    if self.app.settings.theme.unwrap_or_default() == theme {
      self.app.set_theme(theme);
      cx.notify();
      return;
    }
    let now = Instant::now();
    let dark = Theme::global(cx).is_dark();
    let from = self.current_palette(
      dark,
      now,
      cx.reduce_motion() || self.app.settings.reduced_motion,
    );
    self.app.set_theme(theme);
    self.transition_palette(
      from,
      dark,
      now,
      cx.reduce_motion() || self.app.settings.reduced_motion,
    );
    cx.notify();
  }

  fn current_palette(&self, dark: bool, now: Instant, reduce_motion: bool) -> GuiPalette {
    if !reduce_motion && let Some(transition) = &self.palette_transition {
      return transition.palette_at(now);
    }
    GuiPalette::for_theme(self.app.settings.theme.unwrap_or_default(), dark)
  }

  fn transition_palette(
    &mut self,
    from: GuiPalette,
    dark: bool,
    now: Instant,
    reduce_motion: bool,
  ) {
    self.palette_transition = (!reduce_motion).then(|| PaletteTransition {
      from,
      to: GuiPalette::for_theme(self.app.settings.theme.unwrap_or_default(), dark),
      started: now,
    });
  }

  fn start_custom_game(&mut self, cx: &mut Context<Self>) {
    self.finish_transition(cx);
    self.flight = None;
    self.app.request_custom_game(true);
    cx.notify();
  }
}

// Top safe-area inset (status bar / notch) in logical pixels.
fn status_bar_inset() -> f32 {
  #[cfg(target_os = "android")]
  {
    // gpui-mobile derives these from the window's content rect, which only
    // excludes the system bars once the activity is edge-to-edge (see
    // MainActivity). Zero also means "not reported yet", so fall back.
    let reported = gpui_mobile::android::jni::platform()
      .and_then(|platform| platform.primary_window())
      .map(|window| window.safe_area_insets_logical().top)
      .unwrap_or(0.0);
    if reported > 0.0 {
      reported
    } else {
      ANDROID_STATUS_BAR_FALLBACK
    }
  }
  #[cfg(target_os = "ios")]
  {
    gpui_mobile::safe_area_insets().0
  }
  #[cfg(not(any(target_os = "android", target_os = "ios")))]
  {
    0.0
  }
}

fn bottom_inset() -> f32 {
  #[cfg(target_os = "android")]
  {
    gpui_mobile::android::jni::platform()
      .and_then(|platform| platform.primary_window())
      .map(|window| window.safe_area_insets_logical().bottom)
      .unwrap_or(0.0)
  }
  #[cfg(target_os = "ios")]
  {
    gpui_mobile::safe_area_insets().1
  }
  #[cfg(not(any(target_os = "android", target_os = "ios")))]
  {
    0.0
  }
}

impl MobileSkyShield {
  // Whether Android hasn't reported its status bar inset yet.
  fn waiting_for_insets(&self) -> bool {
    #[cfg(target_os = "android")]
    {
      self.created_at.elapsed() < ANDROID_INSET_GRACE
        && gpui_mobile::android::jni::platform()
          .and_then(|platform| platform.primary_window())
          .map(|window| window.safe_area_insets_logical().top <= 0.0)
          .unwrap_or(true)
    }
    #[cfg(not(target_os = "android"))]
    {
      false
    }
  }
}

impl Render for MobileSkyShield {
  fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    if cx.reduce_motion() || self.app.settings.reduced_motion {
      self.finish_transition(cx);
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
    if self.app.mission_needs_frame() || self.waiting_for_insets() || (animate && !reduced_motion) {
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
    if (cx.reduce_motion() || self.app.settings.reduced_motion)
      || self.palette_transition.as_ref().is_some_and(|transition| {
        now.saturating_duration_since(transition.started) >= PALETTE_DURATION
      })
    {
      self.palette_transition = None;
    }
    let palette = self.current_palette(
      dark,
      now,
      cx.reduce_motion() || self.app.settings.reduced_motion,
    );
    if self.palette_transition.is_some() {
      cx.on_next_frame(window, |_, _, cx| cx.notify());
    }

    if let Some(flight) = &mut self.flight
      && flight.to.is_none()
      && !(cx.reduce_motion() || self.app.settings.reduced_motion)
    {
      let numbers = self.chip_numbers.borrow();
      let bounds = self.chip_bounds.borrow();
      if let Some(index) = numbers.iter().position(|n| *n == Some(flight.number))
        && let Some(bound) = bounds.get(index)
      {
        flight.to = Some(*bound);
      }
    }
    #[cfg(target_os = "android")]
    {
      let style = (palette.background, dark);
      if self.status_bar_style != Some(style) && crate::set_status_bar_style(style.0, style.1) {
        self.status_bar_style = Some(style);
      }
    }

    let top_pad = status_bar_inset() + 8.0;
    let viewport = window.viewport_size();
    let raw_viewport = (f32::from(viewport.width), f32::from(viewport.height));
    let available = (raw_viewport.0, raw_viewport.1 - top_pad - bottom_inset());
    let body = match &self.app.transition {
      Some(trans) => self.render_transition(trans, available, palette, cx),
      None => self.render_screen(&self.app.screen, available, palette, cx, ScreenFade::None),
    };

    if self.app.transition.is_some() && !(cx.reduce_motion() || self.app.settings.reduced_motion) {
      cx.on_next_frame(window, |this, _, cx| {
        let done = this
          .app
          .transition
          .as_ref()
          .is_none_or(|t| t.is_finished(&this.app.screen));
        if done {
          this.finish_transition(cx);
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

    let mut app = div()
      .relative()
      .size_full()
      .flex()
      .flex_col()
      .bg(rgb(palette.background))
      .text_color(rgb(palette.foreground))
      .child(
        div()
          .flex_1()
          .min_h_0()
          .w_full()
          .flex()
          .flex_col()
          .pt(px(top_pad))
          .child(body),
      );

    // Version badge and bug-report link: small and muted, clear of the bottom safe area.
    if self.app.transition.is_none()
      && !matches!(self.app.screen, Screen::Splash | Screen::Menu { .. })
    {
      app = app.child(
        div()
          .absolute()
          .right(px(8.0))
          .bottom(px(8.0 + bottom_inset()))
          .child(skyshield_components::version_badge::version_badge(palette)),
      );
    }

    if let Some(flight) = &self.flight
      && let Some(to) = &flight.to
    {
      app = app.child(self.render_guess_flight(palette, flight, to));
    }

    if self.app.tutorial_offer_pending() {
      app = app.child(self.render_tutorial_offer_modal(palette, cx));
    } else if self.app.tutorial_step() == Some(TutorialStep::Completed) {
      app = app.child(self.render_tutorial_completion_modal(palette, cx));
    } else if let Some(step) = self.app.tutorial_step()
      && self.app.transition.is_none()
      && matches!(self.app.screen, Screen::Playing)
    {
      app = app.child(self.render_tutorial_overlay(
        palette,
        step,
        raw_viewport,
        top_pad,
        bottom_inset() + 8.0,
        cx,
      ));
    }

    if self.confirm_stats_reset {
      app = app.child(self.render_stats_reset_modal(palette, cx));
    }

    if let Some(id) = toast {
      app = app.child(
        div()
          .absolute()
          .top(px(top_pad))
          .right(px(12.0))
          .max_w(px(300.0))
          .child(achievements::toast(id, palette)),
      );
    }

    app
  }
}

fn mobile_icon(name: IconName) -> Icon {
  // The mobile hosts don't register GPUI Kit's icon asset source.
  let svg = MobileIconAssets
    .load(&name.path())
    .expect("embedded icon loads")
    .expect("embedded icon exists");
  Icon::default().data(&svg)
}

// Content leaves during the first 60% of the transition.
fn content_out_anim() -> gpui::Animation {
  content_out_anim_for(TRANSITION_DURATION)
}

fn content_out_anim_for(duration: std::time::Duration) -> gpui::Animation {
  gpui::Animation::new(duration).with_easing(|d| ease_in_out((d / 0.6).min(1.0)))
}

fn content_in_anim() -> gpui::Animation {
  content_in_anim_for(TRANSITION_DURATION)
}

fn content_in_anim_for(duration: std::time::Duration) -> gpui::Animation {
  gpui::Animation::new(duration).with_easing(|d| ease_in_out(((d - 0.6) / 0.4).max(0.0)))
}

fn ease_in_out(d: f32) -> f32 {
  if d < 0.5 {
    2.0 * d * d
  } else {
    let x = -2.0 * d + 2.0;
    1.0 - x * x * 0.5
  }
}

#[cfg(all(test, feature = "test-support"))]
#[gpui::test]
fn reduced_motion_displays_splash_then_starts_gameplay(cx: &mut gpui::TestAppContext) {
  cx.update(|cx| {
    gpui_kit::init(cx);
    Theme::change(ThemeMode::Light, None, cx);
    cx.set_reduce_motion(true);
  });
  let (game, cx) = cx.add_window_view(|window, cx| {
    let mut app = AppState::with_paths(Screen::Splash, None, None);
    app.settings.tutorial_completed = true;
    MobileSkyShield::with_app(app, window, cx)
  });
  cx.update(|window, cx| {
    let _ = window.draw(cx);
    assert!(matches!(game.read(cx).app.screen, Screen::Splash));
    assert!(window.simulate_next_frame(cx) > 0);
    let _ = window.draw(cx);
    assert!(matches!(game.read(cx).app.screen, Screen::Menu { .. }));

    game.update(cx, |game, cx| game.start_game(Level::Medium, cx));
    let _ = window.draw(cx);
    assert!(matches!(game.read(cx).app.screen, Screen::Playing));
    assert!(!game.read(cx).app.accepts_guesses());
    assert!(window.simulate_next_frame(cx) > 0);
    let _ = window.draw(cx);
    assert!(matches!(game.read(cx).app.screen, Screen::Playing));
    assert!(game.read(cx).app.accepts_guesses());

    for target in 0..3 {
      game.update(cx, |game, cx| {
        let mission = game.app.mission().unwrap();
        assert_eq!(mission.target_index(), target);
        assert!(game.guess(mission.round().secret, cx));
      });
      let _ = window.draw(cx);
    }
    assert_eq!(game.read(cx).app.outcome(), Some(Outcome::Won));
  });
}

#[cfg(all(test, feature = "test-support"))]
mod tests;
