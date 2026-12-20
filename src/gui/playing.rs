use gpui_kit::component::scroll::{Scrollbar, ScrollbarMode};

use super::*;

impl GuessGameSonarApp {
  pub(super) fn render_playing(
    &self,
    palette: GuiPalette,
    cx: &mut Context<Self>,
    fade: ScreenFade,
  ) -> AnyElement {
    let Some(mission) = self.app.mission() else {
      return div().into_any_element();
    };
    let config = mission.config();
    let state = mission.round();
    let progress = if cx.reduce_motion() || self.app.settings.reduced_motion {
      None
    } else {
      self.app.guess_effect_progress(state)
    };

    let mode_label = config.level.map_or_else(
      || t!("play.custom_pill", min = config.min, max = config.max).to_string(),
      Level::label,
    );

    let mode_pill = div()
      .w_full()
      .flex()
      .justify_between()
      .items_center()
      .gap(px(8.0))
      .child(
        div()
          .px(px(4.0))
          .h(px(MODE_PILL_HEIGHT))
          .flex()
          .items_center()
          .font_family(MONO_FONT)
          .text_base()
          .font_weight(FontWeight::BOLD)
          .text_color(rgb(palette.foreground))
          .child(mode_label),
      )
      .child(
        div()
          .font_family(MONO_FONT)
          .text_xs()
          .text_color(rgb(palette.accent))
          .child(mission_hits(mission)),
      );

    let fx = (!(cx.reduce_motion() || self.app.settings.reduced_motion))
      .then(|| self.app.hit_progress())
      .flatten();
    let movement_time = if cx.reduce_motion() || self.app.settings.reduced_motion {
      None
    } else {
      Some(mission.elapsed(Instant::now()).as_secs_f32())
    };
    let radar = mission_assets::radar(
      mission,
      GAME_RING_SIZE,
      palette,
      movement_time,
      fx,
      progress,
    );
    let attempts = mission_assets::attempt_meter(mission, palette);
    let intro = (mission.phase() == Phase::Intro).then(|| {
      div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.0))
        .child(format!("{} – {}", config.min, config.max))
        .child(
          gpui_kit::component::button::Button::new("skip-mission-intro")
            .h(px(44.0))
            .label(t!("mission.skip_intro").to_string())
            .on_click(cx.listener(|this, _, _, cx| {
              this.app.skip_intro();
              cx.notify();
            })),
        )
    });
    let clock = mission.time_remaining(Instant::now()).map(|time| {
      let seconds = time.as_secs() + u64::from(time.subsec_nanos() > 0);
      div()
        .text_center()
        .font_family(MONO_FONT)
        .text_xs()
        .text_color(rgb(palette.muted))
        .child(format!("◷ {}:{:02}", seconds / 60, seconds % 60))
    });

    let numberline_card = self.render_numberline(palette, state, progress);
    let candidates_panel = self.render_candidates_panel(palette, state, cx);

    let mut page = div()
      .relative()
      .flex_1()
      .min_h_0()
      .w_full()
      .child(
        div()
          .id("playing-scroll")
          .size_full()
          .min_h_0()
          .track_scroll(&self.playing_scroll)
          .overflow_y_scroll()
          .flex()
          .flex_col()
          .items_center()
          .px(px(20.0))
          .pt(px(PLAY_TOP_PAD))
          .pb(px(28.0))
          .child(
            div()
              .w_full()
              .max_w(px(420.0))
              .flex_none()
              .flex()
              .flex_col()
              .gap(px(CONTENT_GAP))
              .child(mode_pill)
              .child(radar)
              .child(attempts)
              .children(intro)
              .children(clock)
              .child(
                div()
                  .text_center()
                  .font_family(MONO_FONT)
                  .text_xs()
                  .text_color(rgb(palette.muted))
                  .child(crate::app::mission_feedback(mission)),
              )
              .child(numberline_card)
              .child(candidates_panel),
          ),
      )
      .child(Scrollbar::vertical(&self.playing_scroll).mode(ScrollbarMode::Always));

    if fade == ScreenFade::None {
      let result_progress = (!(cx.reduce_motion() || self.app.settings.reduced_motion))
        .then(|| self.app.result_progress())
        .flatten();
      match mission.phase() {
        Phase::Finished(Outcome::Won) => {
          page = page.child(self.render_win_modal(palette, mission, result_progress, cx));
        }
        Phase::Finished(Outcome::AttemptsExhausted | Outcome::TimeExpired) => {
          page = page.child(self.render_loss_modal(palette, mission, result_progress, cx));
        }
        _ => {}
      }
    }

    match fade {
      ScreenFade::None => page.into_any_element(),
      ScreenFade::Out => page
        .with_animation("play-out", content_out_anim(), |el, d| el.opacity(1.0 - d))
        .into_any_element(),
      ScreenFade::In => page
        .with_animation("play-in", content_in_anim(), |el, d| el.opacity(d))
        .into_any_element(),
    }
  }

  fn render_numberline(
    &self,
    palette: GuiPalette,
    state: &GameState,
    progress: Option<f32>,
  ) -> AnyElement {
    let min_b = state.min_bound;
    let max_b = state.max_bound;
    let (left_frac, right_frac) = self.app.range_track(state, progress);

    let dots: Vec<(f32, u32, bool)> = state
      .guesses
      .iter()
      .rev()
      .map(|&g| {
        let pos = state.track_pos(g);
        let dir = state.direction_of(g);
        let color = match dir {
          GuessDirection::Low => palette.cold,
          GuessDirection::High => palette.warm,
          GuessDirection::Win => palette.win,
        };
        (pos, color, dir == GuessDirection::Win)
      })
      .collect();

    let track_bg: Hsla = rgba(with_alpha(palette.muted, 0x2E)).into();
    let win_fill: Hsla = rgba(accent_soft(palette.accent)).into();
    let win_border: Hsla = rgb(palette.accent).into();
    let surface_ring: Hsla = rgb(palette.surface).into();

    let track = canvas(
      |_, _, _| {},
      move |bounds, _, window, _| {
        let h = bounds.size.height;
        let r = h * 0.5;
        window.paint_quad(fill(bounds, track_bg).corner_radii(r));

        let ox = f32::from(bounds.origin.x);
        let oy = f32::from(bounds.origin.y);
        let bw = f32::from(bounds.size.width);
        let bh = f32::from(h);

        let x0 = left_frac * bw;
        let x1 = right_frac * bw;
        let active_w = (x1 - x0).max(bw * 0.02).min(bw);
        let active_bounds = Bounds {
          origin: point(
            px(ox + ((x0 + x1 - active_w) * 0.5).clamp(0.0, bw - active_w)),
            bounds.origin.y,
          ),
          size: size(px(active_w), h),
        };
        window.paint_quad(quad(
          active_bounds,
          r,
          win_fill,
          Edges::all(px(1.0)),
          win_border,
          BorderStyle::Solid,
        ));

        let cy = oy + bh * 0.5;
        for &(pos, color_hex, is_win) in &dots {
          let cx = ox + pos * bw;
          let d = if is_win { 13.0 } else { 10.0 };
          let dot_bounds = Bounds {
            origin: point(px(cx - d * 0.5), px(cy - d * 0.5)),
            size: size(px(d), px(d)),
          };
          window.paint_quad(quad(
            dot_bounds,
            px(d * 0.5),
            rgb(color_hex),
            Edges::all(px(2.0)),
            surface_ring,
            BorderStyle::Solid,
          ));
        }
      },
    )
    .w_full()
    .h(px(11.0));

    let mut chips = div()
      .w_full()
      .h(px(24.0))
      .flex()
      .flex_wrap()
      .items_center()
      .gap(px(6.0));
    let mut chip_numbers: Vec<Option<u8>> = Vec::new();
    if state.guesses.is_empty() {
      chip_numbers.push(None);
      chips = chips.child(
        div()
          .text_xs()
          .text_color(rgb(palette.muted))
          .child(t!("numberline.empty").to_string()),
      );
    } else {
      for &g in state.guesses.iter().rev() {
        chip_numbers.push(Some(g));
        let hidden = self.flight.as_ref().is_some_and(|f| f.number == g);
        let dir = state.direction_of(g);
        let (arrow, color, is_win) = match dir {
          GuessDirection::Low => ("▲", palette.cold, false),
          GuessDirection::High => ("▼", palette.warm, false),
          GuessDirection::Win => ("★", palette.win, true),
        };
        chips = chips.child(
          div()
            .px(px(8.0))
            .py(px(2.0))
            .rounded_full()
            .border_1()
            .border_color(if is_win {
              rgb(palette.win)
            } else {
              rgba(border_strong(palette.accent))
            })
            .bg(rgb(palette.surface))
            .font_family(MONO_FONT)
            .text_xs()
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(color))
            .opacity(if hidden { 0.0 } else { 1.0 })
            .child(format!("{g} {arrow}")),
        );
      }
    }

    *self.chip_numbers.borrow_mut() = chip_numbers;
    let chip_bounds = self.chip_bounds.clone();
    let chips = chips.on_children_prepainted(move |children, _, _| {
      *chip_bounds.borrow_mut() = children;
    });

    div()
      .w_full()
      .rounded(px(8.0))
      .bg(rgb(palette.surface_elevated))
      .border_1()
      .border_color(rgba(border_subtle(palette.accent)))
      .px(px(12.0))
      .py(px(8.0))
      .flex()
      .flex_col()
      .gap(px(9.0))
      .child(
        div()
          .w_full()
          .flex()
          .items_center()
          .justify_between()
          .font_family(MONO_FONT)
          .text_xs()
          .child(
            div()
              .flex()
              .items_center()
              .gap(px(4.0))
              .child(
                div()
                  .text_color(rgb(palette.muted))
                  .child(t!("numberline.active_range").to_string()),
              )
              .child(
                div()
                  .font_weight(FontWeight::BOLD)
                  .text_color(rgb(palette.accent))
                  .child(format!("{min_b} – {max_b}")),
              ),
          )
          .child(
            div()
              .text_color(rgb(palette.muted))
              .child(t!("numberline.narrowed", pct = state.narrowed_pct()).to_string()),
          ),
      )
      .child(
        div()
          .w_full()
          .flex()
          .flex_col()
          .gap(px(5.0))
          .child(track)
          .child(
            div()
              .w_full()
              .flex()
              .justify_between()
              .font_family(MONO_FONT)
              .text_size(px(11.0))
              .text_color(rgb(palette.muted))
              .child(state.min.to_string())
              .child(
                state
                  .min
                  .saturating_add(state.max.saturating_sub(state.min) / 2)
                  .to_string(),
              )
              .child(state.max.to_string()),
          ),
      )
      .child(chips)
      .into_any_element()
  }

  pub(super) fn render_candidates_panel(
    &self,
    palette: GuiPalette,
    state: &GameState,
    cx: &mut Context<Self>,
  ) -> AnyElement {
    let buttons = state.current_buttons();
    let label = format!(
      "{} · {} – {}",
      buttons.len(),
      state.min_bound,
      state.max_bound
    );
    let won = state.won();
    let lost = matches!(
      self.app.outcome(),
      Some(Outcome::AttemptsExhausted | Outcome::TimeExpired)
    );
    let over = !self.app.accepts_guesses();
    *self.candidate_numbers.borrow_mut() = buttons.to_vec();
    let mut grid = div().w_full().grid().grid_cols(5).gap(px(8.0));
    for (index, &number) in buttons.iter().enumerate() {
      let is_winner = won && number == state.secret;
      let is_revealed = lost && number == state.secret;
      let disabled = over || state.guesses.contains(&number);
      let btn = div()
        .id(("cand", usize::from(number)))
        .h(px(46.0))
        .rounded(px(12.0))
        .border_1()
        .border_color(if is_winner {
          rgb(palette.win)
        } else if is_revealed {
          rgb(palette.hot)
        } else if !disabled && self.candidate_selected == Some(index) {
          rgb(palette.foreground)
        } else {
          rgba(border_strong(palette.accent))
        })
        .bg(if is_winner {
          rgba(with_alpha(palette.win, 0x2E))
        } else if is_revealed {
          rgba(with_alpha(palette.hot, 0x2E))
        } else {
          rgb(palette.surface)
        })
        .flex()
        .items_center()
        .justify_center()
        .font_family(MONO_FONT)
        .text_base()
        .font_weight(FontWeight::EXTRA_BOLD)
        .text_color(rgb(if is_winner {
          palette.win
        } else if is_revealed {
          palette.hot
        } else {
          palette.foreground
        }))
        .child(number.to_string());

      let btn = if is_winner || is_revealed {
        btn
      } else if disabled {
        btn.opacity(0.55)
      } else {
        btn
          .cursor_pointer()
          .hover(|s| {
            s.border_color(rgb(palette.accent))
              .bg(rgba(accent_soft(palette.accent)))
          })
          .active(|s| s.bg(rgba(accent_soft(palette.accent))))
          .on_click(cx.listener(move |this, _, window, cx| {
            window.focus(&this.focus_handle, cx);
            let from = {
              let numbers = this.candidate_numbers.borrow();
              numbers
                .iter()
                .position(|n| *n == number)
                .and_then(|index| this.candidate_bounds.borrow().get(index).copied())
            };
            let accepted = this.guess(number, window, cx);
            if let Some(from) = from
              && accepted
              && this.app.accepts_guesses()
              && !(cx.reduce_motion() || this.app.settings.reduced_motion)
            {
              this.flight = Some(GuessFlight {
                number,
                from,
                to: None,
                started: Some(Instant::now()),
              });
              cx.notify();
            }
          }))
      };
      grid = grid.child(btn);
    }

    let candidate_bounds = self.candidate_bounds.clone();
    let grid = grid.on_children_prepainted(move |children, _, _| {
      *candidate_bounds.borrow_mut() = children;
    });

    div()
      .w_full()
      .flex()
      .flex_col()
      .gap(px(10.0))
      .child(
        div()
          .w_full()
          .text_center()
          .font_family(MONO_FONT)
          .text_xs()
          .font_weight(FontWeight::BOLD)
          .text_color(rgb(palette.muted))
          .child(label),
      )
      .child(grid)
      .into_any_element()
  }

  pub(super) fn render_guess_flight(
    &self,
    palette: GuiPalette,
    flight: &GuessFlight,
    to: &Bounds<Pixels>,
  ) -> AnyElement {
    let from = flight.from;
    let to = *to;
    let number = flight.number;
    let fx = f32::from(from.origin.x);
    let fy = f32::from(from.origin.y);
    let fw = f32::from(from.size.width);
    let fh = f32::from(from.size.height);
    let tx = f32::from(to.origin.x);
    let ty = f32::from(to.origin.y);
    let tw = f32::from(to.size.width);
    let th = f32::from(to.size.height);
    div()
      .id("guess-flight")
      .absolute()
      .left(px(fx))
      .top(px(fy))
      .w(px(fw))
      .h(px(fh))
      .rounded(px(12.0))
      .bg(rgb(palette.surface))
      .border_1()
      .border_color(rgba(border_strong(palette.accent)))
      .flex()
      .items_center()
      .justify_center()
      .overflow_hidden()
      .font_family(MONO_FONT)
      .text_base()
      .font_weight(FontWeight::EXTRA_BOLD)
      .text_color(rgb(palette.foreground))
      .child(number.to_string())
      .with_animation(
        "guess-flight",
        Animation::new(FLIGHT_DURATION).with_easing(ease_in_out),
        move |el, d| {
          let w = fw + (tw - fw) * d;
          let h = fh + (th - fh) * d;
          let radius = 12.0 + (th * 0.5 - 12.0) * d;
          el.left(px(fx + (tx - fx) * d))
            .top(px(fy + (ty - fy) * d))
            .w(px(w))
            .h(px(h))
            .rounded(px(radius))
            .opacity(1.0 - d * d)
        },
      )
      .into_any_element()
  }
}
