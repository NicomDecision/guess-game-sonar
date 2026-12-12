use crate::game::{
  GameState, GuessDirection, GuessResult, Level, PlayerStats, Proximity, default_stats_path,
};
use crate::gui_theme::{
  GuiPalette, StatEmoji, accent_soft, border_strong, border_subtle, stat_emoji, theme_mode,
  with_alpha,
};
use crate::i18n::{self, Lang};
use crate::settings::{Settings, ThemePref, default_settings_path};
use gpui::{
  AnimationExt, BorderStyle, Bounds, Context, Edges, FontWeight, Hsla, PathBuilder, Pixels, Render,
  Window, canvas, div, fill, point, prelude::*, px, quad, rgb, rgba, size,
};
use gpui_kit::component::theme::{Theme, ThemeMode};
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
const ANDROID_STATUS_BAR_FALLBACK: f32 = 24.0;
const ANDROID_INSET_GRACE: std::time::Duration = std::time::Duration::from_secs(2);
// Keep the guess history row (track dots + chips) to one row so the page
// height stays put while playing.
const RECENT_GUESS_LIMIT: usize = 6;
const TRANSITION_DURATION: std::time::Duration = std::time::Duration::from_millis(600);
const FLIGHT_DURATION: std::time::Duration = std::time::Duration::from_millis(280);
const FANFARE_DURATION: std::time::Duration = std::time::Duration::from_millis(1200);
// Playing-screen layout metrics (kept in sync with render_playing/pill_button)
// so the morphing ring lands exactly on the real guess ring.
const GAME_RING_SIZE: f32 = 206.0;
const PLAY_TOP_PAD: f32 = 12.0;
const PILL_HEIGHT: f32 = 28.0;
const MODE_PILL_HEIGHT: f32 = 22.0;
const CONTENT_GAP: f32 = 12.0;

#[derive(Clone)]
enum Screen {
  Difficulty,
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

#[derive(Clone, Copy)]
enum ScreenFade {
  None,
  Out,
  In,
}

struct Transition {
  started: std::time::Instant,
  target: Screen,
}

struct GuessFlight {
  number: u8,
  from: Bounds<Pixels>,
  to: Option<Bounds<Pixels>>,
  started: Option<Instant>,
}

pub struct MobileGuessGameSonar {
  screen: Screen,
  transition: Option<Transition>,
  tick: u64,
  settings: Settings,
  settings_path: Option<std::path::PathBuf>,
  settings_return: Option<Screen>,
  flight: Option<GuessFlight>,
  win_started: Option<Instant>,
  candidate_numbers: Rc<RefCell<Vec<u8>>>,
  candidate_bounds: Rc<RefCell<Vec<Bounds<Pixels>>>>,
  chip_numbers: Rc<RefCell<Vec<Option<u8>>>>,
  chip_bounds: Rc<RefCell<Vec<Bounds<Pixels>>>>,
  stats: PlayerStats,
  stats_path: Option<std::path::PathBuf>,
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

    let stats_path = default_stats_path();
    let stats = stats_path
      .as_deref()
      .map(PlayerStats::load)
      .unwrap_or_default();
    let settings_path = default_settings_path();
    // Ignore real settings.json in tests.
    #[cfg(test)]
    let settings = Settings::default();
    #[cfg(not(test))]
    let settings = settings_path
      .as_deref()
      .map(Settings::load)
      .unwrap_or_default();
    i18n::apply(settings.language);
    if let Some(theme) = settings.theme {
      Theme::change(theme_mode(theme), None, cx);
    }

    let this = Self {
      screen: Screen::Difficulty,
      transition: None,
      tick: 0,
      settings,
      settings_path,
      settings_return: None,
      flight: None,
      win_started: None,
      candidate_numbers: Rc::new(RefCell::new(Vec::new())),
      candidate_bounds: Rc::new(RefCell::new(Vec::new())),
      chip_numbers: Rc::new(RefCell::new(Vec::new())),
      chip_bounds: Rc::new(RefCell::new(Vec::new())),
      stats,
      stats_path,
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
      if this.settings.theme.is_none() {
        Theme::sync_system_appearance(Some(window), cx);
        cx.notify();
      }
    })
    .detach();
    this
  }

  #[cfg(any(target_os = "ios", feature = "test-support"))]
  fn sync_ios_appearance(&self, dark: bool, cx: &mut Context<Self>) {
    if self.settings.theme.is_none() {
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
    let state = GameState::new(level);
    let message = match level {
      Level::Easy => t!("play.start_easy").to_string(),
      Level::Medium => t!("play.start_medium").to_string(),
      Level::Hard => t!("play.start_hard").to_string(),
      Level::Extreme => t!("play.start_extreme").to_string(),
    };
    let level_key = level.stat_key().to_string();
    let target = Screen::Playing {
      level,
      level_key,
      state,
      message,
    };
    // Replaying from the win modal refreshes the play screen in place; only a
    // move from the difficulty menu needs the radar morph.
    if matches!(self.screen, Screen::Playing { .. }) {
      self.transition = None;
      self.screen = target;
      cx.notify();
    } else {
      self.begin_transition(target, cx);
    }
  }

  // Restart the current game with the same bounds and attempt limit, keeping
  // the level key (so a custom game stays custom instead of falling back).
  fn replay(&mut self, cx: &mut Context<Self>) {
    if self.transition.is_some() {
      self.finish_transition(cx);
      return;
    }
    if let Screen::Playing {
      level,
      level_key,
      state,
      message,
    } = &mut self.screen
    {
      let custom = level_key == "Custom";
      let fresh = state.restart();
      *message = if custom {
        t!("play.start_custom", min = fresh.min, max = fresh.max).to_string()
      } else {
        match *level {
          Level::Easy => t!("play.start_easy").to_string(),
          Level::Medium => t!("play.start_medium").to_string(),
          Level::Hard => t!("play.start_hard").to_string(),
          Level::Extreme => t!("play.start_extreme").to_string(),
        }
      };
      *state = fresh;
      cx.notify();
    }
  }

  // Swap screens, morphing the sonar ring between them. A tap that arrives
  // mid-morph just completes it and is swallowed.
  fn begin_transition(&mut self, target: Screen, cx: &mut Context<Self>) {
    if cx.reduce_motion() {
      self.screen = target;
    } else if self.transition.is_some() {
      self.finish_transition(cx);
    } else {
      self.transition = Some(Transition {
        started: std::time::Instant::now(),
        target,
      });
    }
    cx.notify();
  }

  fn finish_transition(&mut self, cx: &mut Context<Self>) {
    if let Some(trans) = self.transition.take() {
      self.screen = trans.target;
      cx.notify();
    }
  }

  fn show_menu(&mut self, cx: &mut Context<Self>) {
    self.begin_transition(Screen::Difficulty, cx);
  }

  fn guess(&mut self, number: u8, cx: &mut Context<Self>) {
    if self.transition.is_some() {
      self.finish_transition(cx);
      return;
    }
    if let Screen::Playing {
      level_key,
      state,
      message,
      ..
    } = &mut self.screen
    {
      if state.won() || state.lost() {
        return;
      }
      if state.max <= 10 && state.guesses.contains(&number) {
        return;
      }
      match state.guess(number) {
        GuessResult::OutOfRange => *message = t!("play.out_of_range").to_string(),
        GuessResult::Won { attempts } => {
          *message = t!("play.won_msg", number = number).to_string();
          self.stats.record_win(level_key, attempts);
          if let Some(path) = &self.stats_path {
            self.stats.save(path);
          }
          self.win_started = Some(Instant::now());
        }
        GuessResult::Lost { .. } => {
          *message = t!("loss.detail", secret = state.secret).to_string();
          self.stats.record_loss(level_key);
          if let Some(path) = &self.stats_path {
            self.stats.save(path);
          }
        }
        GuessResult::TooLow | GuessResult::TooHigh => {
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
          *message = t!(
            "play.feedback",
            number = number,
            dir = dir.as_str(),
            suffix = suffix.as_str()
          )
          .to_string();
        }
      }
    }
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
      .child("⚙")
      .on_click(cx.listener(|this, _, _, cx| {
        this.open_settings(cx);
      }))
  }

  fn open_settings(&mut self, cx: &mut Context<Self>) {
    if self.transition.is_some() {
      self.finish_transition(cx);
    }
    if !matches!(self.screen, Screen::Settings) {
      self.settings_return = Some(self.screen.clone());
    }
    self.begin_transition(Screen::Settings, cx);
  }

  fn close_settings(&mut self, cx: &mut Context<Self>) {
    let target = self.settings_return.take().unwrap_or(Screen::Difficulty);
    self.begin_transition(target, cx);
  }

  fn persist_settings(&self) {
    if let Some(path) = &self.settings_path {
      self.settings.save(path);
    }
  }

  fn set_language(&mut self, language: Option<Lang>, cx: &mut Context<Self>) {
    self.settings.language = language;
    self.persist_settings();
    i18n::apply(language);
    cx.notify();
  }

  fn set_theme(&mut self, theme: Option<ThemePref>, window: &mut Window, cx: &mut Context<Self>) {
    self.settings.theme = theme;
    self.persist_settings();
    match theme {
      Some(theme) => Theme::change(theme_mode(theme), None, cx),
      None => Theme::sync_system_appearance(Some(window), cx),
    }
    cx.notify();
  }

  fn trigger_hint(&mut self, cx: &mut Context<Self>) {
    if let Screen::Playing { state, .. } = &mut self.screen
      && !state.won()
      && !state.lost()
    {
      state.use_hint();
      cx.notify();
    }
  }

  fn start_custom_game(
    &mut self,
    min: u8,
    max: u8,
    max_attempts: Option<usize>,
    cx: &mut Context<Self>,
  ) {
    let state = GameState::new_custom(min, max, max_attempts);
    self.transition = None;
    self.screen = Screen::Playing {
      level: Level::Hard,
      level_key: "Custom".to_string(),
      state,
      message: t!("play.start_custom", min = min, max = max).to_string(),
    };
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
    let radar_visible = matches!(self.screen, Screen::Difficulty)
      || self
        .transition
        .as_ref()
        .is_some_and(|t| matches!(t.target, Screen::Difficulty));
    let animate = radar_visible
      || matches!(&self.screen, Screen::Playing { state, .. } if state.won() || state.lost());
    let waiting_for_insets = self.waiting_for_insets();
    if (animate || waiting_for_insets) && !cx.reduce_motion() {
      cx.on_next_frame(window, |this, _, cx| {
        if !this.waiting_for_insets() {
          this.tick = this.tick.wrapping_add(1);
        }
        cx.notify();
      });
    }

    let dark = Theme::global(cx).is_dark();
    let palette = GuiPalette::for_theme(self.settings.theme, dark);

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
    let body = match &self.transition {
      Some(trans) => self.render_transition(
        trans,
        f32::from(viewport.width),
        f32::from(viewport.height) - top_pad,
        palette,
        cx,
      ),
      None => self.render_screen(&self.screen, palette, cx, ScreenFade::None),
    };

    if self.transition.is_some() && !cx.reduce_motion() {
      // Watchdog only: the visuals run on GPUI's own animations.
      cx.on_next_frame(window, |this, _, cx| {
        let done = this
          .transition
          .as_ref()
          .is_none_or(|t| t.started.elapsed() >= TRANSITION_DURATION);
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

    if let Some(flight) = &self.flight
      && let Some(to) = &flight.to
    {
      app = app.child(self.render_guess_flight(palette, flight, to));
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

fn paint_circle_stroke(window: &mut Window, cx: f32, cy: f32, r: f32, width: f32, color: Hsla) {
  let mut builder = PathBuilder::stroke(px(width));
  let steps = 48;
  for i in 0..=steps {
    let a = (i as f32 / steps as f32) * std::f32::consts::TAU;
    let p = point(px(cx + r * a.cos()), px(cy + r * a.sin()));
    if i == 0 {
      builder.move_to(p);
    } else {
      builder.line_to(p);
    }
  }
  if let Ok(path) = builder.build() {
    window.paint_path(path, color);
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
  #[gpui::test]
  fn difficulty_screen_lays_out_its_controls(cx: &mut gpui::TestAppContext) {
    use gpui::AppContext as _;

    cx.update(|cx| {
      gpui_kit::init(cx);
      gpui_kit::component::Theme::change(gpui_kit::component::ThemeMode::Light, None, cx);
    });

    let (_root, cx) = cx.add_window_view(|window, cx| {
      let content = cx.new(|cx| super::MobileGuessGameSonar::new(window, cx));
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
  }

  #[cfg(feature = "test-support")]
  #[gpui::test]
  fn ios_preferences_follow_system_until_manual_override(cx: &mut gpui::TestAppContext) {
    use gpui_kit::component::theme::{Theme, ThemeMode};

    cx.update(|cx| {
      gpui_kit::init(cx);
      Theme::change(ThemeMode::Light, None, cx);
    });
    let (game, cx) = cx.add_window_view(super::MobileGuessGameSonar::new);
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
        game.settings.theme = Some(super::ThemePref::Abyss)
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
  }
}
