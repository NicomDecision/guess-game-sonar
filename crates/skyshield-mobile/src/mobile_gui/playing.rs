use super::*;
use skyshield_components::controls::button::{BackButtonVariant, back_button};
use skyshield_components::controls::guess_button::{GuessButtonStyle, guess_button};

impl MobileSkyShield {
  pub(super) fn render_playing(
    &self,
    (width, height): (f32, f32),
    palette: GuiPalette,
    cx: &mut Context<Self>,
    fade: ScreenFade,
  ) -> gpui::AnyElement {
    let Some(mission) = self.app.mission() else {
      return div().into_any_element();
    };
    let state = mission.round();
    let progress = if cx.reduce_motion() || self.app.settings.reduced_motion {
      None
    } else {
      self.app.guess_effect_progress(state)
    };
    let mode_pill = div()
      .w_full()
      .flex()
      .items_center()
      .justify_between()
      .gap(px(8.0))
      .pb(px(5.0))
      .border_b_1()
      .border_color(rgb(palette.accent))
      .child(
        back_button(
          "game-back",
          t!("common.back").to_string(),
          palette,
          BackButtonVariant::Icon,
          cx,
        )
        .on_click(cx.listener(|this, _, _, cx| this.show_menu(cx))),
      )
      .child(
        div()
          .min_w_0()
          .flex_1()
          .child(mission_assets::mission_heading(mission, palette)),
      )
      .child(
        div()
          .flex_none()
          .text_sm()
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
    let rows = state.current_buttons().len().div_ceil(5) as f32;
    let compact = height < 760.0;
    let gap = if compact { 8.0 } else { CONTENT_GAP };
    let button_height = if compact { 44.0 } else { 52.0 };
    let grid_height = rows * button_height + (rows - 1.0) * 8.0;
    // Reserve space for the header, clock, attempt meter and range/history card.
    let radar_height = (height - grid_height - 224.0 - gap * 5.0).max(1.0);
    let radar_size = mission_assets::radar_size(width)
      .min(radar_height)
      .min(398.0);
    let radar = self.track_bounds(
      div()
        .size(px(radar_size))
        .child(mission_assets::radar(
          mission,
          radar_size,
          palette,
          movement_time,
          fx,
          progress,
        ))
        .into_any_element(),
      self.radar_bounds.clone(),
    );
    let countdown_bounds = self.countdown_bounds.clone();
    let attempts = self.track_bounds(
      mission_assets::attempt_meter(mission, palette, move |bounds| {
        *countdown_bounds.borrow_mut() = bounds;
      }),
      self.attempt_bounds.clone(),
    );

    let numberline_card = self.track_bounds(
      self.render_numberline(palette, state, progress),
      self.numberline_bounds.clone(),
    );
    let candidates_panel = self.track_bounds(
      self.render_candidates_panel(palette, state, button_height, cx),
      self.candidates_bounds.clone(),
    );

    let mut page = div().relative().flex_1().min_h_0().w_full().child(
      div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .px(px(mission_assets::page_padding(width)))
        .pt(px(PLAY_TOP_PAD))
        .pb(px(16.0 + bottom_inset() + VERSION_BADGE_CLEARANCE))
        .child(
          div()
            .w_full()
            .max_w(px(398.0))
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(gap))
            .child(mode_pill)
            .child(div().w_full().flex().justify_center().child(radar))
            .child(attempts)
            .child(numberline_card)
            .child(candidates_panel),
        ),
    );

    if fade == ScreenFade::None {
      let result_progress = (!(cx.reduce_motion() || self.app.settings.reduced_motion))
        .then(|| self.app.result_progress())
        .flatten();
      if !mission.is_tutorial() {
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
    }

    let fade_duration = self.content_fade_duration();
    match fade {
      ScreenFade::None => page.into_any_element(),
      ScreenFade::Out => page
        .with_animation("play-out", content_out_anim_for(fade_duration), |el, d| {
          el.opacity(1.0 - d)
        })
        .into_any_element(),
      ScreenFade::In => page
        .with_animation("play-in", content_in_anim_for(fade_duration), |el, d| {
          el.opacity(d)
        })
        .into_any_element(),
    }
  }

  pub(super) fn playing_radar_slot(&self, (width, height): (f32, f32)) -> (f32, f32, f32) {
    let rows = self.app.mission().map_or(4.0, |mission| {
      mission.round().current_buttons().len().div_ceil(5) as f32
    });
    let compact = height < 760.0;
    let gap = if compact { 8.0 } else { CONTENT_GAP };
    let button_height = if compact { 44.0 } else { 52.0 };
    let grid_height = rows * button_height + (rows - 1.0) * 8.0;
    let radar_height = (height - grid_height - 224.0 - gap * 5.0).max(1.0);
    let size = mission_assets::radar_size(width)
      .min(radar_height)
      .min(398.0);
    let cy = PLAY_TOP_PAD + mission_assets::PLAY_MODE_ROW_HEIGHT + gap + size * 0.5;
    (width * 0.5, cy, size)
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

    let dots: Vec<(f32, u32, bool)> = state
      .guesses
      .iter()
      .take(RECENT_GUESS_LIMIT)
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
      if state.guesses.len() > RECENT_GUESS_LIMIT {
        chip_numbers.push(None);
        chips = chips.child(
          div()
            .text_xs()
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(palette.muted))
            .child("…"),
        );
      }
      for &g in state.guesses.iter().take(RECENT_GUESS_LIMIT).rev() {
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
            .px(px(4.0))
            .py(px(2.0))
            .rounded_full()
            .border_1()
            .border_color(if is_win {
              rgb(palette.win)
            } else {
              rgba(border_strong(palette.accent))
            })
            .bg(rgb(palette.surface))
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

  fn render_candidates_panel(
    &self,
    palette: GuiPalette,
    state: &GameState,
    button_height: f32,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    let buttons = state.current_buttons();
    let won = state.won();
    *self.candidate_numbers.borrow_mut() = buttons.to_vec();
    let mut grid = div().w_full().grid().grid_cols(5).gap(px(8.0));
    for &number in buttons {
      let is_winner = won && number == state.secret;
      let disabled = !self.app.accepts_number(number);
      let btn = guess_button(
        ("guess", usize::from(number)),
        number,
        GuessButtonStyle::new(palette, button_height)
          .winner(is_winner)
          .disabled(disabled)
          .hoverable(false),
      );

      let btn = if is_winner || disabled {
        btn
      } else {
        btn.on_click(cx.listener(move |this, _, _, cx| {
          let from = {
            let numbers = this.candidate_numbers.borrow();
            numbers
              .iter()
              .position(|n| *n == number)
              .and_then(|index| this.candidate_bounds.borrow().get(index).copied())
          };
          let repeated = this
            .app
            .mission()
            .is_some_and(|mission| mission.round().guesses.contains(&number));
          let accepted = this.guess(number, cx);
          if let Some(from) = from
            && accepted
            && !repeated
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

    grid.into_any_element()
  }

  fn track_bounds(
    &self,
    element: gpui::AnyElement,
    slot: Rc<RefCell<Option<Bounds<Pixels>>>>,
  ) -> gpui::AnyElement {
    div()
      .w_full()
      .relative()
      .flex()
      .justify_center()
      .child(element)
      .on_children_prepainted(move |children, _, _| {
        *slot.borrow_mut() = children.first().copied();
      })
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
