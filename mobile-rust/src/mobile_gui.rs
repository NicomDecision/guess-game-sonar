use crate::app::{
  AppState, CustomField, Screen, ScreenFade, TRANSITION_DURATION, Transition, VERSION_LABEL,
  difficulty_meta, mission_attempts, mission_hits,
};
use crate::game::mission::{MissionConfig, Outcome, Phase};
use crate::game::{CUSTOM_KEY, GameState, GuessDirection, Level, Step};
use crate::gui_theme::{
  APPEARANCE_OPTIONS, GuiPalette, StatEmoji, THEME_OPTIONS, THEME_PREVIEW_MAX_WIDTH,
  THEME_PREVIEW_RATIO, accent_soft, appearance_override, border_strong, border_subtle, guess_echo,
  paint_circle_stroke, stat_emoji, theme_preview, theme_radio, with_alpha,
};
use crate::i18n::Lang;
use crate::settings::{AppearancePref, ThemePref};
use gpui::{
  AnimationExt, AssetSource, BorderStyle, Bounds, Context, Edges, Entity, FontWeight, Hsla,
  PathBuilder, Pixels, Render, Window, canvas, div, fill, point, prelude::*, px, quad, rgb, rgba,
  size,
};
use gpui_kit::assets::{IconName, icon_assets};
use gpui_kit::component::Icon;
use gpui_kit::component::theme::Theme;
#[cfg(any(target_os = "ios", feature = "test-support"))]
use gpui_kit::component::theme::ThemeMode;
use rust_i18n::t;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

#[path = "../../src/gui/mission_assets.rs"]
mod mission_assets;

mod menu;
mod modals;
mod playing;
mod settings;
mod shell;
mod stats;

icon_assets!(MobileIconAssets, [Settings, ChevronDown]);

const MONO_FONT: &str = "DejaVu Sans Mono";
// Android reports its real safe-area insets shortly after the window opens.
// Until then, pad by a typical status bar height so nothing sits under it.
#[cfg(target_os = "android")]
const ANDROID_STATUS_BAR_FALLBACK: f32 = 24.0;
#[cfg(target_os = "android")]
const ANDROID_INSET_GRACE: std::time::Duration = std::time::Duration::from_secs(2);
// Keep the guess history row (track dots + chips) to one row so the page
// height stays put while playing.
const RECENT_GUESS_LIMIT: usize = 6;
const FLIGHT_DURATION: std::time::Duration = std::time::Duration::from_millis(280);
const PALETTE_DURATION: std::time::Duration = std::time::Duration::from_millis(250);
const MIN_TOUCH_SIZE: f32 = 44.0;
// Playing-screen layout metrics (including two MIN_TOUCH_SIZE rows)
// so the morphing ring lands exactly on the real guess ring.
const GAME_RING_SIZE: f32 = 206.0;
const PLAY_TOP_PAD: f32 = 12.0;
const MODE_PILL_HEIGHT: f32 = 22.0;
const CONTENT_GAP: f32 = 12.0;

// The guess chip's flight to the history row; the desktop view keeps its own.
struct GuessFlight {
  number: u8,
  from: Bounds<Pixels>,
  to: Option<Bounds<Pixels>>,
  started: Option<Instant>,
}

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

pub struct MobileGuessGameSonar {
  app: AppState,
  loading: bool,
  palette_transition: Option<PaletteTransition>,
  language_picker: Entity<settings::LanguagePicker>,
  confirm_stats_reset: bool,
  flight: Option<GuessFlight>,
  candidate_numbers: Rc<RefCell<Vec<u8>>>,
  candidate_bounds: Rc<RefCell<Vec<Bounds<Pixels>>>>,
  chip_numbers: Rc<RefCell<Vec<Option<u8>>>>,
  chip_bounds: Rc<RefCell<Vec<Bounds<Pixels>>>>,
  #[cfg(target_os = "android")]
  created_at: std::time::Instant,
}

impl MobileGuessGameSonar {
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
    let app = AppState::with_paths(Screen::Menu { selected: 0 }, None, None);
    let mut this = Self::with_app(app, window, cx);
    this.loading = true;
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
        app.audio_active(window.is_window_active());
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
    let mut this = Self {
      app,
      loading: false,
      palette_transition: None,
      language_picker,
      confirm_stats_reset: false,
      flight: None,
      candidate_numbers: Rc::new(RefCell::new(Vec::new())),
      candidate_bounds: Rc::new(RefCell::new(Vec::new())),
      chip_numbers: Rc::new(RefCell::new(Vec::new())),
      chip_bounds: Rc::new(RefCell::new(Vec::new())),
      #[cfg(target_os = "android")]
      created_at: std::time::Instant::now(),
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
      return;
    }
    self.flight = None;
    let animate = matches!(self.app.screen, Screen::Menu { .. })
      && !(cx.reduce_motion() || self.app.settings.reduced_motion);
    self.app.start_game(level, animate);
    cx.notify();
  }

  fn replay(&mut self, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(cx);
      return;
    }
    self.app.replay();
    self.flight = None;
    cx.notify();
  }

  // Swap screens, morphing the sonar ring between them. A tap that arrives
  // mid-morph just completes it and is swallowed.
  fn begin_transition(&mut self, target: Screen, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(cx);
    } else {
      self.flight = None;
      self.app.begin_transition(
        target,
        !(cx.reduce_motion() || self.app.settings.reduced_motion),
      );
    }
    cx.notify();
  }

  fn finish_transition(&mut self, cx: &mut Context<Self>) {
    if self.app.finish_transition() {
      cx.notify();
    }
  }

  fn show_menu(&mut self, cx: &mut Context<Self>) {
    self.begin_transition(Screen::Menu { selected: 0 }, cx);
  }

  fn guess(&mut self, number: u8, cx: &mut Context<Self>) -> bool {
    if self.app.transition.is_some() {
      self.finish_transition(cx);
      return false;
    }
    let accepted = self.app.guess(number).is_some();
    cx.notify();
    accepted
  }

  fn difficulty_button(palette: GuiPalette, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
    touch_target()
      .id("menu-btn")
      .cursor_pointer()
      .child(
        div()
          .px(px(12.0))
          .h(px(28.0))
          .flex()
          .items_center()
          .justify_center()
          .rounded_full()
          .border_1()
          .border_color(rgba(border_strong(palette.accent)))
          .text_color(rgb(palette.foreground))
          .text_xs()
          .font_weight(FontWeight::SEMIBOLD)
          .whitespace_nowrap()
          .child(t!("nav.difficulty").to_string()),
      )
      .on_click(cx.listener(|this, _, _, cx| this.show_menu(cx)))
  }

  fn settings_button(palette: GuiPalette, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
    touch_target()
      .id("settings-btn")
      .text_color(rgb(palette.foreground))
      .cursor_pointer()
      .active(|s| s.text_color(rgb(palette.accent)))
      .child(mobile_icon(IconName::Settings).size(px(24.0)))
      .on_click(cx.listener(|this, _, _, cx| {
        this.open_settings(cx);
      }))
  }

  fn open_settings(&mut self, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(cx);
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
    self.flight = None;
    self.app.start_custom_game();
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

impl MobileGuessGameSonar {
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

impl Render for MobileGuessGameSonar {
  fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    if cx.reduce_motion() || self.app.settings.reduced_motion {
      self.finish_transition(cx);
    }
    let now = Instant::now();
    self
      .app
      .advance_mission(now, cx.reduce_motion() || self.app.settings.reduced_motion);
    let radar_visible = matches!(self.app.screen, Screen::Menu { selected: 0 })
      || self
        .app
        .transition
        .as_ref()
        .is_some_and(|t| matches!(t.target, Screen::Menu { selected: 0 }));
    let animate = radar_visible
      || (matches!(self.app.screen, Screen::Playing)
        && self.app.mission().is_some_and(|mission| {
          mission.phase() == Phase::Playing
            && matches!(
              mission.config().movement,
              crate::game::mission::Movement::Slow | crate::game::mission::Movement::Continuous
            )
        }))
      || self.app.win_fanfare_progress().is_some()
      || self.app.result_progress().is_some()
      || (matches!(self.app.screen, Screen::Playing)
        && self
          .app
          .mission()
          .is_some_and(|m| self.app.guess_effect_progress(m.round()).is_some()));
    let waiting_for_insets = self.waiting_for_insets();
    if self.app.mission_needs_frame()
      || ((animate || waiting_for_insets)
        && !(cx.reduce_motion() || self.app.settings.reduced_motion))
    {
      cx.on_next_frame(window, |this, _, cx| {
        if !this.waiting_for_insets() {
          this.app.tick = this.app.tick.wrapping_add(1);
        }
        cx.notify();
      });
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
    gpui_mobile::set_system_chrome(&gpui_mobile::SystemChromeStyle {
      status_bar_color: Some(palette.background),
      status_bar_style: if dark {
        gpui_mobile::StatusBarContentStyle::Light
      } else {
        gpui_mobile::StatusBarContentStyle::Dark
      },
      navigation_bar_color: None,
    });

    let top_pad = status_bar_inset() + 8.0;
    let viewport = window.viewport_size();
    let body = if self.loading {
      mission_assets::brand(palette, true)
    } else {
      match &self.app.transition {
        Some(trans) => self.render_transition(
          trans,
          f32::from(viewport.width),
          f32::from(viewport.height) - top_pad,
          palette,
          cx,
        ),
        None => self.render_screen(&self.app.screen, palette, cx, ScreenFade::None),
      }
    };

    if self.app.transition.is_some() && !(cx.reduce_motion() || self.app.settings.reduced_motion) {
      // Panel motion uses this clock; the longer morph uses GPUI animations.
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
          .w_full()
          .flex()
          .flex_col()
          .pt(px(top_pad))
          .child(body),
      );

    // Version badge: small and muted, clear of the bottom safe area.
    app = app.child(
      div()
        .absolute()
        .right(px(8.0))
        .bottom(px(8.0 + bottom_inset()))
        .font_family(MONO_FONT)
        .text_xs()
        .text_color(rgb(palette.muted))
        .child(VERSION_LABEL),
    );

    if let Some(flight) = &self.flight
      && let Some(to) = &flight.to
    {
      app = app.child(self.render_guess_flight(palette, flight, to));
    }

    if self.confirm_stats_reset {
      app = app.child(self.render_stats_reset_modal(palette, cx));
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

fn touch_target() -> gpui::Div {
  div()
    .min_w(px(MIN_TOUCH_SIZE))
    .min_h(px(MIN_TOUCH_SIZE))
    .flex()
    .items_center()
    .justify_center()
}

fn back_button(id: &'static str, palette: GuiPalette) -> gpui::Stateful<gpui::Div> {
  touch_target()
    .id(id)
    .px(px(14.0))
    .py(px(8.0))
    .rounded(px(8.0))
    .bg(rgb(palette.surface))
    .border_1()
    .border_color(rgba(border_subtle(palette.muted)))
    .font_family(MONO_FONT)
    .text_xs()
    .font_weight(FontWeight::BOLD)
    .text_color(rgb(palette.foreground))
    .child(t!("common.back").to_string())
}

fn full_anim() -> gpui::Animation {
  gpui::Animation::new(TRANSITION_DURATION).with_easing(ease_in_out)
}

// Content leaves during the first 60% of the morph, enters during the last 40%.
fn content_out_anim() -> gpui::Animation {
  gpui::Animation::new(TRANSITION_DURATION).with_easing(|d| ease_in_out((d / 0.6).min(1.0)))
}

fn content_in_anim() -> gpui::Animation {
  gpui::Animation::new(TRANSITION_DURATION).with_easing(|d| ease_in_out(((d - 0.6) / 0.4).max(0.0)))
}

fn ease_in_out(d: f32) -> f32 {
  if d < 0.5 {
    2.0 * d * d
  } else {
    let x = -2.0 * d + 2.0;
    1.0 - x * x * 0.5
  }
}

fn fanfare_canvas(palette: GuiPalette, progress: f32) -> impl gpui::IntoElement {
  canvas(
    |_, _, _| {},
    move |bounds, _, window, _| {
      if progress >= 1.0 {
        return;
      }
      let w = f32::from(bounds.size.width);
      let h = f32::from(bounds.size.height);
      let cx = f32::from(bounds.origin.x) + w * 0.5;
      let cy = f32::from(bounds.origin.y) + h * 0.5;
      let reach = w.min(h) * 0.7;
      let colors = [
        palette.win,
        palette.accent,
        palette.cold,
        palette.warm,
        palette.hot,
      ];
      for ring in 0..2 {
        let start = ring as f32 * 0.12;
        let local = ((progress - start).max(0.0) / (1.0 - start)).min(1.0);
        if local <= 0.0 || local >= 1.0 {
          continue;
        }
        let alpha = ((1.0 - local) * 140.0) as u8;
        paint_circle_stroke(
          window,
          cx,
          cy,
          reach * (0.15 + local * 0.85),
          2.0,
          rgba(with_alpha(palette.win, alpha)).into(),
        );
      }
      for i in 0..28 {
        let angle = i as f32 * 2.399963;
        let speed = 0.55 + (i % 5) as f32 * 0.08;
        let x = cx + angle.cos() * speed * reach * progress;
        let y =
          cy + (angle.sin() * speed - 0.45) * reach * progress + reach * progress * progress * 0.9;
        let dot = (i % 3) as f32 * 2.0 + 3.0;
        let alpha = ((1.0 - progress) * 255.0) as u8;
        let color = colors[i % colors.len()];
        let dot_bounds = Bounds {
          origin: point(px(x), px(y)),
          size: size(px(dot), px(dot)),
        };
        window.paint_quad(
          fill(dot_bounds, rgba(with_alpha(color, alpha))).corner_radii(px(dot * 0.25)),
        );
      }
    },
  )
  .size_full()
  .absolute()
  .top_0()
  .left_0()
}

#[cfg(all(test, feature = "test-support"))]
mod tests;
