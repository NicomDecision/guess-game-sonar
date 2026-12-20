use crate::app::{
  AppState, CustomField, Screen, ScreenFade, TRANSITION_DURATION, Transition, VERSION_LABEL,
  difficulty_meta, mission_attempts, mission_hits,
};
use crate::game::mission::{MissionConfig, Outcome, Phase};
use crate::game::{CUSTOM_KEY, GameState, GuessDirection, Level, Step};
use crate::i18n::Lang;
use crate::settings::{AppearancePref, ThemePref};
use rust_i18n::t;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;
#[path = "gui_theme.rs"]
mod gui_theme;

mod mission_assets;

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
  paint_circle_stroke, stat_emoji, theme_preview, theme_radio, with_alpha,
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
  loading: bool,
  palette: GuiPalette,
  palette_transition: Option<PaletteTransition>,
  language_picker: Entity<settings::LanguagePicker>,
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
}

impl GuessGameSonarApp {
  pub fn new(initial_level: Option<Level>, window: &mut Window, cx: &mut Context<Self>) -> Self {
    cx.bind_keys(key_bindings());
    mission_assets::register_font(cx);
    let app = AppState::with_paths(Screen::Menu { selected: 0 }, None, None);
    Self::sync_appearance(app.settings.appearance, window, cx);
    let language_picker = Self::language_picker(app.settings.language, window, cx);
    let palette = GuiPalette::for_theme(
      app.settings.theme.unwrap_or_default(),
      Theme::global(cx).is_dark(),
    );
    let mut this = Self {
      app,
      loading: true,
      palette,
      palette_transition: None,
      language_picker,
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
        if let Some(level) = initial_level {
          app.start_game(level, false);
        }
        app.audio_active(window.is_window_active());
        this.app = app;
        this.loading = false;
        cx.notify();
      });
    })
    .detach();
    window.focus(&this.focus_handle, cx);
    this.app.audio_active(window.is_window_active());
    this
  }

  fn start_game(&mut self, level: Level, window: &mut Window, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(window, cx);
      return;
    }
    self.playing_scroll.set_offset(point(px(0.0), px(0.0)));
    self.win_selected = 0;
    self.candidate_selected = None;
    self.flight = None;
    let animate = matches!(self.app.screen, Screen::Menu { .. })
      && !(cx.reduce_motion() || self.app.settings.reduced_motion);
    self.app.start_game(level, animate);
    window.focus(&self.focus_handle, cx);
    cx.notify();
  }

  fn replay(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    if self.app.transition.is_some() {
      self.finish_transition(window, cx);
      return;
    }
    self.app.replay();
    self.flight = None;
    self.win_selected = 0;
    self.candidate_selected = None;
    window.focus(&self.focus_handle, cx);
    cx.notify();
  }

  fn begin_transition(&mut self, target: Screen, window: &mut Window, cx: &mut Context<Self>) {
    self.flight = None;
    self.app.begin_transition(
      target,
      !(cx.reduce_motion() || self.app.settings.reduced_motion),
    );
    window.focus(&self.focus_handle, cx);
    cx.notify();
  }

  fn finish_transition(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    if self.app.finish_transition() {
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

  fn guess(&mut self, number: u8, window: &mut Window, cx: &mut Context<Self>) -> bool {
    if self.app.transition.is_some() {
      self.finish_transition(window, cx);
      return false;
    }
    let accepted = self.app.guess(number).is_some();
    if accepted {
      self.candidate_selected = None;
    }
    cx.notify();
    accepted
  }

  fn start_custom_game(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    self.win_selected = 0;
    self.candidate_selected = None;
    self.flight = None;
    self.playing_scroll.set_offset(point(px(0.0), px(0.0)));
    self.app.start_custom_game();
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
    if self.loading {
      return;
    }
    if matches!(key, "enter" | "space") && self.app.skip_intro() {
      cx.notify();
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
      return;
    }

    if key == "escape" {
      match self.app.screen {
        Screen::Settings => self.close_settings(window, cx),
        Screen::Playing | Screen::Stats | Screen::CustomSetup(_) => self.show_menu(window, cx),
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
      Screen::Settings | Screen::Stats | Screen::CustomSetup(_) => {}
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
    if cx.reduce_motion() || self.app.settings.reduced_motion {
      self.finish_transition(window, cx);
    }
    let now = Instant::now();
    self
      .app
      .advance_mission(now, cx.reduce_motion() || self.app.settings.reduced_motion);
    let radar_visible = matches!(self.app.screen, Screen::Menu { .. })
      || self
        .app
        .transition
        .as_ref()
        .is_some_and(|t| matches!(t.target, Screen::Menu { .. }));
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
    if self.app.mission_needs_frame()
      || (animate && !(cx.reduce_motion() || self.app.settings.reduced_motion))
    {
      cx.on_next_frame(window, |this, _, cx| {
        this.app.tick = this.app.tick.wrapping_add(1);
        cx.notify();
      });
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
      if let Some(index) = numbers.iter().position(|n| *n == Some(flight.number))
        && let Some(bound) = bounds.get(index)
      {
        flight.to = Some(*bound);
      }
    }

    let viewport = window.viewport_size();
    let body = if self.loading {
      mission_assets::brand(palette, true)
    } else {
      match &self.app.transition {
        Some(trans) => self.render_transition(
          trans,
          f32::from(viewport.width),
          (f32::from(viewport.height) - TITLE_BAR_HEIGHT).max(0.0),
          palette,
          cx,
        ),
        None => self.render_screen(&self.app.screen, palette, ScreenFade::None, cx),
      }
    };

    if self.app.transition.is_some() && !(cx.reduce_motion() || self.app.settings.reduced_motion) {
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
      && matches!(self.app.screen, Screen::Playing)
      && self.app.outcome().is_some();
    let mut root = div()
      .relative()
      .key_context(if result_modal {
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
    if !(cx.reduce_motion() || self.app.settings.reduced_motion)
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
