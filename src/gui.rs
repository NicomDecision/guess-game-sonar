use crate::app::{
  AppState, Screen, ScreenFade, TRANSITION_DURATION, Transition, VERSION_LABEL, guess_feedback,
};
use crate::game::{
  CUSTOM_DEFAULT_ATTEMPTS, CUSTOM_DEFAULT_MAX, CUSTOM_DEFAULT_MIN, CUSTOM_KEY, GameState,
  GuessDirection, Level, Step, step_attempts, step_max, step_min,
};
use crate::i18n::Lang;
use crate::settings::{AppearancePref, ThemePref};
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
  APPEARANCE_OPTIONS, GuiPalette, StatEmoji, THEME_OPTIONS, THEME_PREVIEW_MAX_WIDTH,
  THEME_PREVIEW_RATIO, accent_soft, appearance_override, border_strong, border_subtle, guess_echo,
  paint_circle_stroke, result_target, stat_emoji, theme_preview, theme_radio, with_alpha,
};

const MONO_FONT: &str = if cfg!(target_os = "macos") {
  "Menlo"
} else {
  "monospace"
};
const FLIGHT_DURATION: std::time::Duration = std::time::Duration::from_millis(280);
const PALETTE_DURATION: std::time::Duration = std::time::Duration::from_millis(240);
// Matches gpui_component::TITLE_BAR_HEIGHT and render_playing layout metrics
// so the morphing ring lands directly on the guess ring.
const TITLE_BAR_HEIGHT: f32 = 34.0;
const GAME_RING_SIZE: f32 = 206.0;
const PLAY_TOP_PAD: f32 = 16.0;
const MODE_PILL_HEIGHT: f32 = 22.0;
const CONTENT_GAP: f32 = 14.0;

actions!(guess_game_sonar, [SwitchWinButton, QuitGame]);

fn key_bindings() -> [KeyBinding; 4] {
  let quit_key = if cfg!(target_os = "macos") {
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

pub struct GuessGameSonarApp {
  app: AppState,
  palette: GuiPalette,
  palette_transition: Option<PaletteTransition>,
  language_picker: Entity<settings::LanguagePicker>,
  confirm_stats_reset: bool,
  focus_handle: FocusHandle,
  win_selected: usize,
  confirm_quit: bool,
  flight: Option<GuessFlight>,
  playing_scroll: ScrollHandle,
  candidate_numbers: Rc<RefCell<Vec<u8>>>,
  candidate_bounds: Rc<RefCell<Vec<Bounds<Pixels>>>>,
  chip_numbers: Rc<RefCell<Vec<Option<u8>>>>,
  chip_bounds: Rc<RefCell<Vec<Bounds<Pixels>>>>,
}

impl GuessGameSonarApp {
  pub fn new(initial_level: Option<Level>, window: &mut Window, cx: &mut Context<Self>) -> Self {
    cx.bind_keys(key_bindings());
    let start = match initial_level {
      Some(level) => playing_screen(level),
      None => Screen::Menu { selected: 0 },
    };
    let app = AppState::load(start);
    Self::sync_appearance(app.settings.appearance, window, cx);
    let language_picker = Self::language_picker(app.settings.language, window, cx);
    let palette = GuiPalette::for_theme(
      app.settings.theme.unwrap_or_default(),
      Theme::global(cx).is_dark(),
    );
    let this = Self {
      app,
      palette,
      palette_transition: None,
      language_picker,
      confirm_stats_reset: false,
      focus_handle: cx.focus_handle(),
      win_selected: 0,
      confirm_quit: false,
      flight: None,
      playing_scroll: ScrollHandle::new(),
      candidate_numbers: Rc::new(RefCell::new(Vec::new())),
      candidate_bounds: Rc::new(RefCell::new(Vec::new())),
      chip_numbers: Rc::new(RefCell::new(Vec::new())),
      chip_bounds: Rc::new(RefCell::new(Vec::new())),
    };
    cx.observe_window_appearance(window, |this, window, cx| {
      if this.app.settings.appearance == AppearancePref::Auto {
        Theme::sync_system_appearance(Some(window), cx);
        cx.notify();
      }
    })
    .detach();
    window.focus(&this.focus_handle, cx);
    this
  }

  fn start_game(&mut self, level: Level, window: &mut Window, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(window, cx);
      return;
    }
    let target = playing_screen(level);
    self.playing_scroll.set_offset(point(px(0.0), px(0.0)));
    self.win_selected = 0;
    // Replaying from the win/loss modal refreshes the play screen in place;
    // only moving from the menu runs the radar morph.
    if matches!(self.app.screen, Screen::Playing { .. }) {
      self.app.start_game(level);
      window.focus(&self.focus_handle, cx);
      cx.notify();
    } else {
      self.begin_transition(target, window, cx);
    }
  }

  // Restart the current game with the same bounds and attempt limit, keeping
  // the level key (so a custom game stays custom instead of falling back).
  fn replay(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(window, cx);
      return;
    }
    self.app.replay();
    self.win_selected = 0;
    window.focus(&self.focus_handle, cx);
    cx.notify();
  }

  fn begin_transition(&mut self, target: Screen, window: &mut Window, cx: &mut Context<Self>) {
    if cx.reduce_motion() {
      self.app.transition = None;
      self.app.screen = target;
    } else {
      self.app.transition = Some(Transition {
        started: Instant::now(),
        target,
      });
    }
    window.focus(&self.focus_handle, cx);
    cx.notify();
  }

  fn finish_transition(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    if let Some(trans) = self.app.transition.take() {
      self.app.screen = trans.target;
      window.focus(&self.focus_handle, cx);
      cx.notify();
    }
  }

  fn show_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(window, cx);
      return;
    }
    if !matches!(self.app.screen, Screen::Menu { .. }) {
      self.begin_transition(Screen::Menu { selected: 0 }, window, cx);
    }
  }

  fn guess(&mut self, number: u8, window: &mut Window, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(window, cx);
      return;
    }
    if let Screen::Playing { state, .. } = &mut self.app.screen
      && state.won() | state.lost()
    {
      return;
    }
    if self.app.guess(number).is_none()
      && let Screen::Playing { state, message, .. } = &mut self.app.screen
      && !(state.won() || state.lost())
      && number >= state.min
      && number <= state.max
    {
      *message = guess_feedback(number, state);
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
    self.win_selected = 0;
    self.app.start_custom_game(min, max, max_attempts);
    window.focus(&self.focus_handle, cx);
    cx.notify();
  }

  fn trigger_hint(&mut self, cx: &mut Context<Self>) {
    self.app.trigger_hint();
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
    if self.app.transition.is_some() {
      self.finish_transition(window, cx);
    }
    if matches!(self.app.screen, Screen::Settings) {
      return;
    }
    self.app.remember_settings_return();
    self.begin_transition(Screen::Settings, window, cx);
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
      return;
    }

    if key == "escape" {
      if matches!(self.app.screen, Screen::Playing { .. }) {
        self.show_menu(window, cx);
        return;
      }
      self.confirm_quit = true;
      cx.notify();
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
    if cx.reduce_motion() {
      self.finish_transition(window, cx);
    }
    let radar_visible = matches!(self.app.screen, Screen::Menu { .. })
      || self
        .app
        .transition
        .as_ref()
        .is_some_and(|t| matches!(t.target, Screen::Menu { .. }));
    let animate = radar_visible
      || self.app.win_fanfare_progress().is_some()
      || matches!(&self.app.screen, Screen::Playing { state, .. }
        if self.app.guess_effect_progress(state).is_some());
    if animate && !cx.reduce_motion() {
      cx.on_next_frame(window, |this, _, cx| {
        this.app.tick = this.app.tick.wrapping_add(1);
        cx.notify();
      });
    }

    let dark = Theme::global(cx).is_dark();
    let target = GuiPalette::for_theme(self.app.settings.theme.unwrap_or_default(), dark);
    let now = Instant::now();
    if cx.reduce_motion() {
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
    let body = match &self.app.transition {
      Some(trans) => self.render_transition(
        trans,
        f32::from(viewport.width),
        (f32::from(viewport.height) - TITLE_BAR_HEIGHT).max(0.0),
        palette,
        cx,
      ),
      None => self.render_screen(&self.app.screen, palette, ScreenFade::None, cx),
    };

    if self.app.transition.is_some() && !cx.reduce_motion() {
      // Panel motion uses this clock; the longer morph uses GPUI animations.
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
      && self.app.transition.is_none()
      && matches!(&self.app.screen, Screen::Playing { state, .. } if state.won());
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

    // Version badge: small and muted, above the screens but below the modals.
    root = root.child(
      div()
        .absolute()
        .right(px(8.0))
        .bottom(px(8.0))
        .font_family(MONO_FONT)
        .text_xs()
        .text_color(rgb(palette.muted))
        .child(VERSION_LABEL),
    );

    // Full-window confetti sits above the screen content but below the modal.
    if !cx.reduce_motion()
      && let Some(progress) = self.app.win_fanfare_progress()
    {
      root = root.child(fanfare_canvas(palette, progress));
    }

    if let Some(flight) = &self.flight
      && let Some(to) = &flight.to
    {
      root = root.child(self.render_guess_flight(palette, flight, to));
    }

    if self.confirm_quit {
      root = root.child(self.render_quit_modal(palette, cx));
    } else if self.confirm_stats_reset {
      root = root.child(self.render_stats_reset_modal(palette, cx));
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
    message: String::new(),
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
    1.0 - (-2.0 * d + 2.0).powi(2) / 2.0
  }
}

fn paint_radar_sweep(window: &mut Window, cx: f32, cy: f32, r: f32, sweep_angle: f32, color: Hsla) {
  let mut path = PathBuilder::fill();
  path.move_to(point(px(cx), px(cy)));
  let steps = 24;
  for i in 0..=steps {
    let a = sweep_angle + (i as f32 / steps as f32) * 0.8;
    path.line_to(point(px(cx + r * a.cos()), px(cy + r * a.sin())));
  }
  path.close();
  if let Ok(path) = path.build() {
    window.paint_path(path, color);
  }
}

// Victory confetti: rings and particles burst from the window centre and
// fall towards the bottom edge, under everything else in the root.
fn fanfare_canvas(palette: GuiPalette, progress: f32) -> impl IntoElement {
  canvas(
    move |bounds, _, _| (bounds.size, progress),
    move |_, (canvas_size, progress), window, _| {
      if progress >= 1.0 {
        return;
      }
      let (w, h) = (f32::from(canvas_size.width), f32::from(canvas_size.height));
      let (cx, cy) = (w / 2.0, h * 0.42);

      // Expanding rings.
      for (i, delay) in [0.0_f32, 0.18, 0.36].into_iter().enumerate() {
        let t = ((progress - delay) / (1.0 - delay)).clamp(0.0, 1.0);
        if t > 0.0 && t < 1.0 {
          let r = 20.0 + t * w.min(h) * 0.45;
          let alpha = (1.0 - t) * 0.5;
          let color: Hsla = if i % 2 == 0 {
            rgba(with_alpha(palette.win, (alpha * 255.0) as u8)).into()
          } else {
            rgba(with_alpha(palette.accent, (alpha * 255.0) as u8)).into()
          };
          paint_circle_stroke(window, cx, cy, r, 2.0, color);
        }
      }

      let colors = [
        palette.win,
        palette.accent,
        palette.cold,
        palette.warm,
        palette.hot,
      ];
      let reach = w.min(h) * 0.7;
      let ease = 1.0 - (1.0 - progress).powi(2);
      for i in 0..36 {
        let angle = i as f32 * 2.399963;
        let speed = 0.55 + (i % 5) as f32 * 0.08;
        let x = cx + angle.cos() * speed * reach * ease;
        let y =
          cy + (angle.sin() * speed - 0.35) * reach * ease + reach * progress * progress * 1.1;
        let dot = 8.0 + (i % 4) as f32 * 2.5;
        let alpha = ((1.0 - progress) * 255.0) as u8;
        let color = colors[i % colors.len()];
        let dot_bounds = Bounds {
          origin: point(px(x - dot * 0.5), px(y - dot * 0.5)),
          size: size(px(dot), px(dot)),
        };
        window
          .paint_quad(fill(dot_bounds, rgba(with_alpha(color, alpha))).corner_radii(px(dot * 0.5)));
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
