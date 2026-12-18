use crate::app::{AppState, Screen, ScreenFade, TRANSITION_DURATION, Transition, VERSION_LABEL};
use crate::game::{
  CUSTOM_DEFAULT_ATTEMPTS, CUSTOM_DEFAULT_MAX, CUSTOM_DEFAULT_MIN, CUSTOM_KEY, GameState,
  GuessDirection, Level, Step, step_attempts, step_max, step_min,
};
use crate::gui_theme::{
  GuiPalette, StatEmoji, accent_soft, border_strong, border_subtle, guess_echo,
  paint_circle_stroke, result_target, stat_emoji, theme_mode, with_alpha,
};
use crate::i18n::Lang;
use crate::settings::ThemePref;
use gpui::{
  AnimationExt, BorderStyle, Bounds, Context, Edges, FontWeight, Hsla, PathBuilder, Pixels, Render,
  Window, canvas, div, fill, point, prelude::*, px, quad, rgb, rgba, size,
};
use gpui_kit::component::theme::Theme;
#[cfg(any(target_os = "ios", feature = "test-support"))]
use gpui_kit::component::theme::ThemeMode;
use rust_i18n::t;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

mod menu;
mod modals;
mod playing;
mod settings;
mod shell;
mod stats;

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
// Playing-screen layout metrics (kept in sync with render_playing/pill_button)
// so the morphing ring lands exactly on the real guess ring.
const GAME_RING_SIZE: f32 = 206.0;
const PLAY_TOP_PAD: f32 = 12.0;
const PILL_HEIGHT: f32 = 28.0;
const MODE_PILL_HEIGHT: f32 = 22.0;
const CONTENT_GAP: f32 = 12.0;

// The guess chip's flight to the history row; the desktop view keeps its own.
struct GuessFlight {
  number: u8,
  from: Bounds<Pixels>,
  to: Option<Bounds<Pixels>>,
  started: Option<Instant>,
}

pub struct MobileGuessGameSonar {
  app: AppState,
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

    Self::with_app(AppState::load(Screen::Menu { selected: 0 }), window, cx)
  }

  // Entry point for tests: run against an `AppState` built on explicit paths.
  fn with_app(app: AppState, window: &mut Window, cx: &mut Context<Self>) -> Self {
    if let Some(theme) = app.settings.theme {
      Theme::change(theme_mode(theme), None, cx);
    }

    let this = Self {
      app,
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
      let preferences = *cx.global::<crate::IosPreferences>();
      this.sync_ios_appearance(preferences.dark, cx);
    })
    .detach();
    #[cfg(not(target_os = "ios"))]
    cx.observe_window_appearance(window, |this, window, cx| {
      if this.app.settings.theme.is_none() {
        Theme::sync_system_appearance(Some(window), cx);
        cx.notify();
      }
    })
    .detach();
    this
  }

  #[cfg(any(target_os = "ios", feature = "test-support"))]
  fn sync_ios_appearance(&self, dark: bool, cx: &mut Context<Self>) {
    if self.app.settings.theme.is_none() {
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
  }

  fn start_game(&mut self, level: Level, cx: &mut Context<Self>) {
    let target = playing_screen(level);
    // Replaying from the win modal refreshes the play screen in place; only a
    // move from the difficulty menu needs the radar morph.
    if matches!(self.app.screen, Screen::Playing { .. }) {
      self.app.transition = None;
      self.app.start_game(level);
      cx.notify();
    } else {
      self.begin_transition(target, cx);
    }
  }

  // Restart the current game with the same bounds and attempt limit.
  fn replay(&mut self, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(cx);
      return;
    }
    self.app.replay();
    cx.notify();
  }

  // Swap screens, morphing the sonar ring between them. A tap that arrives
  // mid-morph just completes it and is swallowed.
  fn begin_transition(&mut self, target: Screen, cx: &mut Context<Self>) {
    if cx.reduce_motion() {
      self.app.transition = None;
      self.app.screen = target;
    } else if self.app.transition.is_some() {
      self.finish_transition(cx);
    } else {
      self.app.transition = Some(Transition {
        started: Instant::now(),
        target,
      });
    }
    cx.notify();
  }

  fn finish_transition(&mut self, cx: &mut Context<Self>) {
    if let Some(trans) = self.app.transition.take() {
      self.app.screen = trans.target;
      cx.notify();
    }
  }

  fn show_menu(&mut self, cx: &mut Context<Self>) {
    self.begin_transition(Screen::Menu { selected: 0 }, cx);
  }

  fn guess(&mut self, number: u8, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(cx);
      return;
    }
    self.app.guess(number);
    cx.notify();
  }

  fn difficulty_button(palette: GuiPalette, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
    pill_button("menu-btn", t!("nav.difficulty").to_string(), palette)
      .on_click(cx.listener(|this, _, _, cx| this.show_menu(cx)))
  }

  fn settings_button(palette: GuiPalette, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
    div()
      .id("settings-btn")
      .px(px(6.0))
      .text_size(px(34.0))
      .line_height(px(36.0))
      .text_color(rgb(palette.foreground))
      .cursor_pointer()
      .active(|s| s.text_color(rgb(palette.accent)))
      .child("\u{2699}")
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

  fn set_theme(&mut self, theme: Option<ThemePref>, window: &mut Window, cx: &mut Context<Self>) {
    self.app.set_theme(theme);
    match theme {
      Some(theme) => Theme::change(theme_mode(theme), None, cx),
      None => Theme::sync_system_appearance(Some(window), cx),
    }
    cx.notify();
  }

  fn trigger_hint(&mut self, cx: &mut Context<Self>) {
    self.app.trigger_hint();
    cx.notify();
  }

  fn start_custom_game(
    &mut self,
    min: u8,
    max: u8,
    max_attempts: Option<usize>,
    cx: &mut Context<Self>,
  ) {
    self.app.transition = None;
    self.app.start_custom_game(min, max, max_attempts);
    cx.notify();
  }
}

// Top safe-area inset (status bar / notch) in logical pixels.
fn playing_screen(level: Level) -> Screen {
  let state = GameState::new(level);
  let level_key = level.stat_key().to_string();
  Screen::Playing {
    level,
    level_key,
    state,
    message: String::new(),
  }
}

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
    if cx.reduce_motion() {
      self.finish_transition(cx);
    }
    let radar_visible = matches!(self.app.screen, Screen::Menu { selected: 0 })
      || self
        .app
        .transition
        .as_ref()
        .is_some_and(|t| matches!(t.target, Screen::Menu { selected: 0 }));
    let animate = radar_visible
      || self.app.win_fanfare_progress().is_some()
      || matches!(&self.app.screen, Screen::Playing { state, .. }
        if self.app.guess_effect_progress(state).is_some());
    let waiting_for_insets = self.waiting_for_insets();
    if (animate || waiting_for_insets) && !cx.reduce_motion() {
      cx.on_next_frame(window, |this, _, cx| {
        if !this.waiting_for_insets() {
          this.app.tick = this.app.tick.wrapping_add(1);
        }
        cx.notify();
      });
    }

    let dark = Theme::global(cx).is_dark();
    let palette = GuiPalette::for_theme(self.app.settings.theme, dark);

    if let Some(flight) = &mut self.flight
      && flight.to.is_none()
      && !cx.reduce_motion()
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
    let body = match &self.app.transition {
      Some(trans) => self.render_transition(
        trans,
        f32::from(viewport.width),
        f32::from(viewport.height) - top_pad,
        palette,
        cx,
      ),
      None => self.render_screen(&self.app.screen, palette, cx, ScreenFade::None),
    };

    if self.app.transition.is_some() && !cx.reduce_motion() {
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

    if self.flight.is_some() && !cx.reduce_motion() {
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

fn pill_button(id: &'static str, label: String, palette: GuiPalette) -> gpui::Stateful<gpui::Div> {
  div()
    .id(id)
    .px(px(12.0))
    .h(px(PILL_HEIGHT))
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
    .cursor_pointer()
    .child(label)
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

#[cfg(test)]
mod tests {
  #[cfg(feature = "test-support")]
  use std::path::PathBuf;

  // Unique per test and process, so a run never reads or writes the player's
  // real settings/stats.
  #[cfg(feature = "test-support")]
  fn temp_paths(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("guess-game-sonar-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    (dir.join("settings.json"), dir.join("stats.json"), dir)
  }

  #[cfg(feature = "test-support")]
  fn test_state(settings: PathBuf, stats: PathBuf) -> crate::app::AppState {
    crate::app::AppState::with_paths(
      super::Screen::Menu { selected: 0 },
      Some(settings),
      Some(stats),
    )
  }

  #[cfg(feature = "test-support")]
  #[gpui::test]
  fn difficulty_screen_lays_out_its_controls(cx: &mut gpui::TestAppContext) {
    use gpui::AppContext as _;

    cx.update(|cx| {
      gpui_kit::init(cx);
      gpui_kit::component::Theme::change(gpui_kit::component::ThemeMode::Light, None, cx);
    });

    let (settings, stats, dir) = temp_paths("difficulty-layout");
    let (_root, cx) = cx.add_window_view(|window, cx| {
      let app = test_state(settings, stats);
      let content = cx.new(|cx| super::MobileGuessGameSonar::with_app(app, window, cx));
      gpui_kit::component::Root::new(content, window, cx)
    });

    cx.update(|window, cx| {
      let _ = window.draw(cx);
      let quads = window.painted_quads();
      let card_color: gpui::Hsla =
        gpui::rgb(crate::gui_theme::GuiPalette::new(false).surface_elevated).into();
      let mode_quads: Vec<_> = quads
        .iter()
        .filter(|quad| quad.background.as_solid() == Some(card_color))
        .collect();
      assert!(
        mode_quads
          .iter()
          .any(|quad| quad.bounds.size.width.0 > 0.0 && quad.bounds.size.height.0 > 0.0),
        "difficulty mode cards were not laid out: {mode_quads:?}"
      );
    });
    let _ = std::fs::remove_dir_all(dir);
  }

  #[cfg(feature = "test-support")]
  #[gpui::test]
  fn enabling_reduce_motion_finishes_an_active_panel_transition(cx: &mut gpui::TestAppContext) {
    use super::{AppState, MobileGuessGameSonar, Screen};
    use gpui_kit::component::theme::{Theme, ThemeMode};

    cx.update(|cx| {
      gpui_kit::init(cx);
      Theme::change(ThemeMode::Light, None, cx);
    });
    let (game, cx) = cx.add_window_view(|window, cx| {
      let app = AppState::with_paths(Screen::Menu { selected: 0 }, None, None);
      MobileGuessGameSonar::with_app(app, window, cx)
    });
    cx.update(|window, cx| {
      game.update(cx, |game, cx| {
        game.begin_transition(Screen::Stats, cx);
        assert!(game.app.transition.is_some());
      });
      cx.set_reduce_motion(true);
      let _ = window.draw(cx);
      let game = game.read(cx);
      assert!(game.app.transition.is_none());
      assert!(matches!(game.app.screen, Screen::Stats));
    });
  }

  #[cfg(feature = "test-support")]
  #[gpui::test]
  fn ios_preferences_follow_system_until_manual_override(cx: &mut gpui::TestAppContext) {
    use gpui_kit::component::theme::{Theme, ThemeMode};

    cx.update(|cx| {
      gpui_kit::init(cx);
      Theme::change(ThemeMode::Light, None, cx);
    });
    let (settings, stats, dir) = temp_paths("ios-preferences");
    let (game, cx) = cx.add_window_view(|window, cx| {
      let app = test_state(settings, stats);
      super::MobileGuessGameSonar::with_app(app, window, cx)
    });
    cx.update(|_, cx| {
      crate::IosPreferences {
        dark: true,
        reduce_motion: true,
      }
      .apply(cx);
    });
    cx.update(|_, cx| {
      assert!(Theme::global(cx).is_dark());
      assert!(cx.reduce_motion());
    });
    cx.update(|_, cx| {
      game.update(cx, |game, _| {
        game.app.settings.theme = Some(super::ThemePref::Abyss)
      });
    });
    cx.update(|_, cx| {
      crate::IosPreferences {
        dark: false,
        reduce_motion: false,
      }
      .apply(cx);
    });
    cx.update(|_, cx| {
      assert!(
        Theme::global(cx).is_dark(),
        "system change replaced manual theme"
      );
      assert!(
        !cx.reduce_motion(),
        "theme override must not override accessibility"
      );
    });
    let _ = std::fs::remove_dir_all(dir);
  }
}
