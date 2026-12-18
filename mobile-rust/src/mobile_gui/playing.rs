use super::*;

impl MobileGuessGameSonar {
  pub(super) fn render_playing(
    &self,
    palette: GuiPalette,
    screen: &Screen,
    cx: &mut Context<Self>,
    fade: ScreenFade,
  ) -> gpui::AnyElement {
    // Only ever reached for `Screen::Playing`; one argument keeps the field list
    // in step with `Screen` and the render signature under clippy's limit.
    let Screen::Playing {
      level,
      level_key,
      state,
      message,
    } = screen
    else {
      return div().into_any_element();
    };

    let progress = if cx.reduce_motion() {
      None
    } else {
      self.app.guess_effect_progress(state)
    };
    let proximity = state.proximity();
    let prox_color = palette.proximity_color(proximity);
    let last_dir = state.last_direction();
    let is_low_active = last_dir == Some(GuessDirection::Low);
    let is_high_active = last_dir == Some(GuessDirection::High);

    let mode_label = if level_key == CUSTOM_KEY {
      t!("play.custom_pill", min = state.min, max = state.max).to_string()
    } else {
      level.pill_label()
    };

    let hint_pill = if let Some(hint) = &state.hint_text {
      div()
        .px(px(10.0))
        .h(px(MODE_PILL_HEIGHT))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(rgba(accent_soft(palette.accent)))
        .border_1()
        .border_color(rgb(palette.accent))
        .font_family(MONO_FONT)
        .text_xs()
        .text_color(rgb(palette.accent))
        .child(hint.clone())
        .into_any_element()
    } else {
      div()
        .id("mobile-hint")
        .px(px(10.0))
        .h(px(MODE_PILL_HEIGHT))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgba(border_subtle(palette.muted)))
        .font_family(MONO_FONT)
        .text_xs()
        .text_color(rgb(palette.muted))
        .child(t!("play.hint").to_string())
        .on_click(cx.listener(|this, _, _, cx| {
          this.trigger_hint(cx);
        }))
        .into_any_element()
    };

    let mode_pill = div()
      .w_full()
      .flex()
      .justify_center()
      .items_center()
      .gap(px(8.0))
      .child(
        div()
          .px(px(12.0))
          .h(px(MODE_PILL_HEIGHT))
          .flex()
          .items_center()
          .justify_center()
          .rounded_full()
          .bg(rgba(accent_soft(palette.accent)))
          .border_1()
          .border_color(rgba(border_subtle(palette.accent)))
          .font_family(MONO_FONT)
          .text_xs()
          .text_color(rgb(palette.accent))
          .child(mode_label),
      )
      .child(hint_pill);

    let dir_low = div()
      .w(px(58.0))
      .flex()
      .flex_col()
      .items_center()
      .gap(px(4.0))
      .opacity(if is_low_active { 1.0 } else { 0.3 })
      .text_color(rgb(if is_low_active {
        palette.accent
      } else {
        palette.muted
      }))
      .child(div().text_lg().font_weight(FontWeight::BOLD).child("▲"))
      .child(
        div()
          .font_family(MONO_FONT)
          .text_size(px(10.0))
          .font_weight(FontWeight::BOLD)
          .whitespace_nowrap()
          .child(t!("play.too_low").to_string()),
      );

    let dir_high = div()
      .w(px(58.0))
      .flex()
      .flex_col()
      .items_center()
      .gap(px(4.0))
      .opacity(if is_high_active { 1.0 } else { 0.3 })
      .text_color(rgb(if is_high_active {
        palette.accent
      } else {
        palette.muted
      }))
      .child(div().text_lg().font_weight(FontWeight::BOLD).child("▼"))
      .child(
        div()
          .font_family(MONO_FONT)
          .text_size(px(10.0))
          .font_weight(FontWeight::BOLD)
          .whitespace_nowrap()
          .child(t!("play.too_high").to_string()),
      );

    let mut pulse_ring = div()
      .w(px(GAME_RING_SIZE))
      .h(px(GAME_RING_SIZE))
      .rounded_full()
      .border_3()
      .border_color(rgb(prox_color))
      .bg(rgb(palette.surface_elevated))
      .flex()
      .flex_col()
      .items_center()
      .justify_center()
      .relative()
      .child(
        div()
          .absolute()
          .top(px(7.0))
          .right(px(7.0))
          .bottom(px(7.0))
          .left(px(7.0))
          .rounded_full()
          .border_1()
          .border_color(rgba(border_strong(palette.accent))),
      )
      .child(
        div()
          .font_family(MONO_FONT)
          .text_size(px(10.0))
          .font_weight(FontWeight::BOLD)
          .text_color(rgb(palette.muted))
          .child(t!("play.guesses").to_string()),
      )
      .child(
        div()
          .font_family(MONO_FONT)
          .text_size(px(26.0))
          .line_height(px(38.0))
          .font_weight(FontWeight::EXTRA_BOLD)
          .text_color(rgb(palette.foreground))
          .child(format!(
            "{} / {}",
            state.attempts,
            match state.max_attempts {
              Some(m) => m.to_string(),
              None => "∞".to_string(),
            }
          )),
      )
      .child(
        div()
          .w_2_3()
          .h(px(1.0))
          .my(px(6.0))
          .bg(rgba(border_strong(palette.accent))),
      )
      .child(
        div()
          .font_family(MONO_FONT)
          .text_size(px(10.0))
          .font_weight(FontWeight::BOLD)
          .text_color(rgb(palette.muted))
          .child(t!("play.range").to_string()),
      )
      .child(
        div()
          .font_family(MONO_FONT)
          .text_base()
          .font_weight(FontWeight::EXTRA_BOLD)
          .text_color(rgb(palette.accent))
          .child(format!("{} – {}", state.min_bound, state.max_bound)),
      )
      .child(
        div()
          .mt(px(6.0))
          .px(px(9.0))
          .py(px(2.0))
          .rounded_full()
          .bg(rgba(with_alpha(prox_color, 0x29)))
          .font_family(MONO_FONT)
          .text_size(px(10.0))
          .font_weight(FontWeight::EXTRA_BOLD)
          .text_color(rgb(prox_color))
          .child(proximity.label()),
      );

    if let Some(progress) = progress
      && !state.won()
      && !state.lost()
    {
      pulse_ring = pulse_ring.child(guess_echo(palette, proximity, progress));
    }

    let proximity_zone = div()
      .w_full()
      .flex()
      .items_center()
      .justify_center()
      .gap(px(10.0))
      .child(dir_low)
      .child(pulse_ring)
      .child(dir_high);

    let feedback_line = div().w_full().flex().justify_center().child(
      div()
        .text_center()
        .font_family(MONO_FONT)
        .text_xs()
        .text_color(rgb(palette.muted))
        .child(message.to_string()),
    );

    let controls = div()
      .w_full()
      .flex()
      .items_center()
      .justify_between()
      .child(Self::difficulty_button(palette, cx))
      .child(Self::settings_button(palette, cx));

    let numberline_card = self.render_numberline(palette, state, progress);
    let candidates_panel = self.render_candidates_panel(palette, state, cx);

    let mut page = div().relative().flex_1().min_h_0().w_full().child(
      div()
        .id("playing-scroll")
        .size_full()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .items_center()
        .px(px(14.0))
        .py(px(PLAY_TOP_PAD))
        .pb(px(16.0 + bottom_inset()))
        .child(
          div()
            .w_full()
            .max_w(px(420.0))
            .flex()
            .flex_col()
            .gap(px(CONTENT_GAP))
            .child(controls)
            .child(mode_pill)
            .child(proximity_zone)
            .child(feedback_line)
            .child(numberline_card)
            .child(candidates_panel),
        ),
    );

    if state.won() {
      page = page.child(self.render_win_modal(palette, state, progress, cx));
    }
    if state.lost() {
      page = page.child(self.render_loss_modal(palette, state, progress, cx));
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
  ) -> gpui::AnyElement {
    let min_b = state.min_bound;
    let max_b = state.max_bound;
    let (left_frac, right_frac) = self.app.range_track(state, progress);

    // When older guesses are dropped, the "…" marker takes one slot so the
    // history still fits on a single row and the page height stays put.
    let truncated = state.guesses.len() > RECENT_GUESS_LIMIT;
    let shown = if truncated {
      RECENT_GUESS_LIMIT - 1
    } else {
      RECENT_GUESS_LIMIT
    };

    let dots: Vec<(f32, u32, bool)> = state
      .guesses
      .iter()
      .take(shown)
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
      if truncated {
        chip_numbers.push(None);
        chips = chips.child(div().text_xs().text_color(rgb(palette.muted)).child("…"));
      }
      for &g in state.guesses.iter().take(shown).rev() {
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
      .rounded(px(16.0))
      .bg(rgb(palette.surface_elevated))
      .border_1()
      .border_color(rgba(border_subtle(palette.accent)))
      .px(px(14.0))
      .py(px(12.0))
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
  ) -> gpui::AnyElement {
    let buttons = state.current_buttons();
    let label = if state.max <= 10 {
      t!("candidates.options").to_string()
    } else {
      t!("candidates.random", count = buttons.len(), max = state.max).to_string()
    };

    let won = state.won();
    let over = won || state.lost();
    *self.candidate_numbers.borrow_mut() = buttons.to_vec();
    let mut grid = div().w_full().grid().grid_cols(5).gap(px(8.0));
    for &number in buttons {
      let is_winner = won && number == state.secret;
      let disabled = over || (state.max <= 10 && state.guesses.contains(&number));
      let btn = div()
        .id(("guess", usize::from(number)))
        .h(px(46.0))
        .rounded(px(12.0))
        .border_1()
        .border_color(if is_winner {
          rgb(palette.win)
        } else {
          rgba(border_strong(palette.accent))
        })
        .bg(if is_winner {
          rgba(with_alpha(palette.win, 0x2E))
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
        } else {
          palette.foreground
        }))
        .child(number.to_string());

      let btn = if is_winner {
        btn
      } else if disabled {
        btn.opacity(0.22).line_through()
      } else {
        btn
          .cursor_pointer()
          .active(|s| s.bg(rgba(accent_soft(palette.accent))))
          .on_click(cx.listener(move |this, _, _, cx| {
            let from = {
              let numbers = this.candidate_numbers.borrow();
              numbers
                .iter()
                .position(|n| *n == number)
                .and_then(|index| this.candidate_bounds.borrow().get(index).copied())
            };
            let was_transitioning = this.app.transition.is_some();
            this.guess(number, cx);
            let still_playing = matches!(
              &this.app.screen,
              Screen::Playing { state, .. } if !state.won() && !state.lost()
            );
            if let Some(from) = from
              && still_playing
              && !was_transitioning
              && !cx.reduce_motion()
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
      .rounded(px(18.0))
      .bg(rgb(palette.surface_elevated))
      .border_1()
      .border_color(rgba(border_subtle(palette.accent)))
      .p(px(12.0))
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
  ) -> gpui::AnyElement {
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
        gpui::Animation::new(FLIGHT_DURATION).with_easing(ease_in_out),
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
