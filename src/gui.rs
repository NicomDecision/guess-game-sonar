use crate::game::{GameState, GuessDirection, GuessResult, Level, PlayerStats, default_stats_path};
use crate::i18n::{self, Lang};
use crate::settings::{Settings, ThemePref, default_settings_path};
use rust_i18n::t;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;
#[path = "gui_theme.rs"]
mod gui_theme;

mod menu;
mod modals;
mod playing;
mod settings;
mod shell;
mod stats;
use gpui_kit::{
  component::{TitleBar, theme::Theme},
  *,
};
use gui_theme::{
  GuiPalette, StatEmoji, accent_soft, border_strong, border_subtle, stat_emoji, theme_mode,
  with_alpha,
};

const MONO_FONT: &str = if cfg!(target_os = "macos") {
  "Menlo"
} else {
  "monospace"
};
const TRANSITION_DURATION: std::time::Duration = std::time::Duration::from_millis(600);
const FLIGHT_DURATION: std::time::Duration = std::time::Duration::from_millis(280);
const FANFARE_DURATION: std::time::Duration = std::time::Duration::from_millis(1200);
// Matches gpui_component::TITLE_BAR_HEIGHT and render_playing layout metrics
// so the morphing ring lands directly on the guess ring.
const TITLE_BAR_HEIGHT: f32 = 34.0;
const GAME_RING_SIZE: f32 = 206.0;
const PLAY_TOP_PAD: f32 = 16.0;
const MODE_PILL_HEIGHT: f32 = 22.0;
const CONTENT_GAP: f32 = 14.0;

actions!(guess_game_sonar, [SwitchWinButton, QuitGame]);

fn key_bindings() -> [KeyBinding; 4] {
  let quit_key: &'static str = if cfg!(target_os = "macos") {
    "cmd-q"
  } else {
    "ctrl-q"
  };
  [
    KeyBinding::new("tab", SwitchWinButton, Some("GuessGameSonarWin")),
    KeyBinding::new("shift-tab", SwitchWinButton, Some("GuessGameSonarWin")),
    KeyBinding::new(quit_key, QuitGame, Some("GuessGameSonar")),
    KeyBinding::new(quit_key, QuitGame, Some("GuessGameSonarWin")),
  ]
}

#[derive(Clone)]
enum Screen {
  Menu {
    selected: usize,
  },
  Playing {
    level: Level,
    level_key: String,
    state: GameState,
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

pub struct GuessGameSonarApp {
  screen: Screen,
  transition: Option<Transition>,
  focus_handle: FocusHandle,
  tick: u64,
  win_selected: usize,
  confirm_quit: bool,
  stats: PlayerStats,
  stats_path: Option<std::path::PathBuf>,
  settings: Settings,
  settings_path: Option<std::path::PathBuf>,
  settings_return: Option<Screen>,
  flight: Option<GuessFlight>,
  win_started: Option<Instant>,
  candidate_numbers: Rc<RefCell<Vec<u8>>>,
  candidate_bounds: Rc<RefCell<Vec<Bounds<Pixels>>>>,
  chip_numbers: Rc<RefCell<Vec<Option<u8>>>>,
  chip_bounds: Rc<RefCell<Vec<Bounds<Pixels>>>>,
}

impl GuessGameSonarApp {
  pub fn new(initial_level: Option<Level>, window: &mut Window, cx: &mut Context<Self>) -> Self {
    cx.bind_keys(key_bindings());
    let stats_path = default_stats_path();
    let stats = stats_path
      .as_deref()
      .map(PlayerStats::load)
      .unwrap_or_default();
    let settings_path = default_settings_path();
    let settings = settings_path
      .as_deref()
      .map(Settings::load)
      .unwrap_or_default();
    i18n::apply(settings.language);
    match settings.theme {
      Some(theme) => Theme::change(theme_mode(theme), None, cx),
      None => Theme::sync_system_appearance(Some(window), cx),
    }
    let screen = match initial_level {
      Some(level) => playing_screen(level),
      None => Screen::Menu { selected: 0 },
    };
    let focus_handle = cx.focus_handle();
    window.focus(&focus_handle, cx);
    cx.observe_window_appearance(window, |this, window, cx| {
      if this.settings.theme.is_none() {
        Theme::sync_system_appearance(Some(window), cx);
        cx.notify();
      }
    })
    .detach();

    Self {
      screen,
      transition: None,
      focus_handle,
      tick: 0,
      win_selected: 0,
      confirm_quit: false,
      stats,
      stats_path,
      settings,
      settings_path,
      settings_return: None,
      flight: None,
      win_started: None,
      candidate_numbers: Rc::new(RefCell::new(Vec::new())),
      candidate_bounds: Rc::new(RefCell::new(Vec::new())),
      chip_numbers: Rc::new(RefCell::new(Vec::new())),
      chip_bounds: Rc::new(RefCell::new(Vec::new())),
    }
  }

  fn start_game(&mut self, level: Level, window: &mut Window, cx: &mut Context<Self>) {
    if self.transition.is_some() {
      self.finish_transition(window, cx);
      return;
    }
    let target = playing_screen(level);
    self.win_selected = 0;
    // Replaying from the win/loss modal refreshes the play screen in place;
    // only moving from the menu runs the radar morph.
    if matches!(self.screen, Screen::Playing { .. }) {
      self.screen = target;
      window.focus(&self.focus_handle, cx);
      cx.notify();
    } else {
      self.begin_transition(target, window, cx);
    }
  }

  // Restart the current game with the same bounds and attempt limit, keeping
  // the level key (so a custom game stays custom instead of falling back).
  fn replay(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    if self.transition.is_some() {
      self.finish_transition(window, cx);
      return;
    }
    if let Screen::Playing { state, .. } = &mut self.screen {
      *state = state.restart();
      self.win_selected = 0;
      window.focus(&self.focus_handle, cx);
      cx.notify();
    }
  }

  fn begin_transition(&mut self, target: Screen, window: &mut Window, cx: &mut Context<Self>) {
    if cx.reduce_motion() {
      self.screen = target;
    } else {
      self.transition = Some(Transition {
        started: std::time::Instant::now(),
        target,
      });
    }
    window.focus(&self.focus_handle, cx);
    cx.notify();
  }

  fn finish_transition(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    if let Some(trans) = self.transition.take() {
      self.screen = trans.target;
      window.focus(&self.focus_handle, cx);
      cx.notify();
    }
  }

  fn show_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    if self.transition.is_some() {
      self.finish_transition(window, cx);
      return;
    }
    match self.screen {
      Screen::Playing { .. } => {
        self.begin_transition(Screen::Menu { selected: 0 }, window, cx);
      }
      Screen::Menu { .. } => {}
      Screen::Stats | Screen::CustomSetup { .. } | Screen::Settings => {
        self.begin_transition(Screen::Menu { selected: 0 }, window, cx);
      }
    }
  }

  fn guess(&mut self, number: u8, window: &mut Window, cx: &mut Context<Self>) {
    if self.transition.is_some() {
      self.finish_transition(window, cx);
      return;
    }
    let Screen::Playing {
      level_key, state, ..
    } = &mut self.screen
    else {
      return;
    };
    if state.won() || state.lost() {
      return;
    }
    if state.max <= 10 && state.guesses.contains(&number) {
      return;
    }

    let result = state.guess(number);
    match result {
      GuessResult::Won { attempts } => {
        self.stats.record_win(level_key, attempts);
        if let Some(path) = &self.stats_path {
          self.stats.save(path);
        }
        self.win_started = Some(Instant::now());
      }
      GuessResult::Lost { .. } => {
        self.stats.record_loss(level_key);
        if let Some(path) = &self.stats_path {
          self.stats.save(path);
        }
      }
      _ => {}
    }
    cx.notify();
  }

  fn start_custom_game(
    &mut self,
    min: u8,
    max: u8,
    max_attempts: Option<usize>,
    window: &mut Window,
    cx: &mut Context<Self>,
  ) {
    let state = GameState::new_custom(min, max, max_attempts);
    self.win_selected = 0;
    self.screen = Screen::Playing {
      level: Level::Hard,
      level_key: "Custom".to_string(),
      state,
    };
    window.focus(&self.focus_handle, cx);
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

  fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    if self.transition.is_some() {
      self.finish_transition(window, cx);
    }
    if matches!(self.screen, Screen::Settings) {
      return;
    }
    self.settings_return = Some(self.screen.clone());
    self.begin_transition(Screen::Settings, window, cx);
  }

  fn close_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let target = self
      .settings_return
      .take()
      .unwrap_or(Screen::Menu { selected: 0 });
    self.begin_transition(target, window, cx);
  }

  fn handle_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
    let key = event.keystroke.key.as_str();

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

    if self.transition.is_some() {
      self.finish_transition(window, cx);
      return;
    }

    if key == "escape" {
      if matches!(self.screen, Screen::Playing { .. }) {
        self.show_menu(window, cx);
        return;
      }
      self.confirm_quit = true;
      cx.notify();
      return;
    }

    match &mut self.screen {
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
      Screen::Playing { state, .. } => {
        if state.won() || state.lost() {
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
            "h" => self.trigger_hint(cx),
            "r" => self.replay(window, cx),
            "escape" => self.show_menu(window, cx),
            _ if state.max <= 10 => {
              if let Some(n) = key_to_easy_number(key) {
                self.guess(n, window, cx);
              }
            }
            _ => {}
          }
        }
      }
      Screen::Settings => {
        if key == "escape" {
          self.close_settings(window, cx);
        }
      }
      Screen::Stats | Screen::CustomSetup { .. } => {
        if key == "escape" {
          self.show_menu(window, cx);
        }
      }
    }
  }
}

impl Focusable for GuessGameSonarApp {
  fn focus_handle(&self, _: &App) -> FocusHandle {
    self.focus_handle.clone()
  }
}

impl Render for GuessGameSonarApp {
  fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    let radar_visible = matches!(self.screen, Screen::Menu { .. })
      || self
        .transition
        .as_ref()
        .is_some_and(|t| matches!(t.target, Screen::Menu { .. }));
    let animate = radar_visible
      || matches!(&self.screen, Screen::Playing { state, .. } if state.won() || state.lost());
    if animate && !cx.reduce_motion() {
      cx.on_next_frame(window, |this, _, cx| {
        this.tick = this.tick.wrapping_add(1);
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

    let viewport = window.viewport_size();
    let body = match &self.transition {
      Some(trans) => self.render_transition(
        trans,
        f32::from(viewport.width),
        (f32::from(viewport.height) - TITLE_BAR_HEIGHT).max(0.0),
        palette,
        cx,
      ),
      None => self.render_screen(&self.screen, palette, ScreenFade::None, cx),
    };

    if self.transition.is_some() && !cx.reduce_motion() {
      // Watchdog only: the visuals run on GPUI's own animations.
      cx.on_next_frame(window, |this, window, cx| {
        let done = this
          .transition
          .as_ref()
          .is_none_or(|t| t.started.elapsed() >= TRANSITION_DURATION);
        if done {
          this.finish_transition(window, cx);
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

    let win_modal = !self.confirm_quit
      && self.transition.is_none()
      && matches!(&self.screen, Screen::Playing { state, .. } if state.won());
    let mut root = div()
      .relative()
      .key_context(if win_modal {
        "GuessGameSonarWin"
      } else {
        "GuessGameSonar"
      })
      .track_focus(&self.focus_handle)
      .on_action(cx.listener(|this, _: &SwitchWinButton, _, cx| {
        this.win_selected = 1 - this.win_selected;
        cx.notify();
      }))
      .on_action(cx.listener(|this, _: &QuitGame, _, cx| {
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

    if let Some(flight) = &self.flight
      && let Some(to) = &flight.to
    {
      root = root.child(self.render_guess_flight(palette, flight, to));
    }

    if self.confirm_quit {
      root = root.child(self.render_quit_modal(palette, cx));
    }

    root
  }
}

fn playing_screen(level: Level) -> Screen {
  let state = GameState::new(level);
  let level_key = level.stat_key().to_string();
  Screen::Playing {
    level,
    level_key,
    state,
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

fn full_anim() -> Animation {
  Animation::new(TRANSITION_DURATION).with_easing(ease_in_out)
}

// Content leaves during the first 60% of the morph, enters during the last 40%.
fn content_out_anim() -> Animation {
  Animation::new(TRANSITION_DURATION).with_easing(content_out_progress)
}

fn content_in_anim() -> Animation {
  Animation::new(TRANSITION_DURATION).with_easing(content_in_progress)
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
    let x = -2.0 * d + 2.0;
    1.0 - x * x * 0.5
  }
}

fn paint_radar_sweep(window: &mut Window, cx: f32, cy: f32, r: f32, sweep_angle: f32, color: Hsla) {
  let mut sweep = PathBuilder::fill();
  sweep.move_to(point(px(cx), px(cy)));
  let steps = 18;
  for i in 0..=steps {
    let a = sweep_angle + (i as f32 / steps as f32) * 0.65;
    sweep.line_to(point(px(cx + r * a.cos()), px(cy + r * a.sin())));
  }
  sweep.close();
  if let Ok(path) = sweep.build() {
    window.paint_path(path, color);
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

fn fanfare_canvas(palette: GuiPalette, progress: f32) -> impl IntoElement {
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
  use super::{
    SwitchWinButton, content_in_progress, content_out_progress, ease_in_out, key_bindings,
  };
  use gpui_kit::{Action, KeyBinding, KeyContext, Keymap, Keystroke, actions};

  actions!(gui_tests, [DefaultTab]);

  #[test]
  fn transition_easing_matches_sixty_forty_split() {
    assert_eq!(ease_in_out(0.0), 0.0);
    assert_eq!(ease_in_out(0.5), 0.5);
    assert_eq!(ease_in_out(1.0), 1.0);

    assert_eq!(content_out_progress(0.0), 0.0);
    assert_eq!(content_out_progress(0.6), 1.0);
    assert_eq!(content_out_progress(0.9), 1.0);

    assert_eq!(content_in_progress(0.0), 0.0);
    assert_eq!(content_in_progress(0.6), 0.0);
    assert_eq!(content_in_progress(1.0), 1.0);
  }

  #[test]
  fn win_tab_binding_overrides_root_navigation_only_in_modal() {
    let mut keymap = Keymap::new(vec![
      KeyBinding::new("tab", DefaultTab, Some("Root")),
      KeyBinding::new("shift-tab", DefaultTab, Some("Root")),
    ]);
    keymap.add_bindings(key_bindings());

    for key in ["tab", "shift-tab"] {
      let input = [Keystroke::parse(key).unwrap()];
      for (context, expected) in [
        ("GuessGameSonarWin", &SwitchWinButton as &dyn Action),
        ("GuessGameSonar", &DefaultTab as &dyn Action),
      ] {
        let contexts = [
          KeyContext::parse("Root").unwrap(),
          KeyContext::parse(context).unwrap(),
        ];
        let (bindings, pending) = keymap.bindings_for_input(&input, &contexts);
        assert!(!pending);
        assert!(bindings[0].action().partial_eq(expected));
      }
    }
  }
}
