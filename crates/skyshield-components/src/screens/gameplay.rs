use crate::gui_theme::{
  GuiPalette, accent_soft, border_strong, border_subtle, ease_in_out, with_alpha,
};
use gpui::{
  Animation, AnimationExt, AnyElement, BorderStyle, Bounds, Edges, FontWeight, Hsla, Pixels,
  canvas, div, fill, point, prelude::*, px, quad, rgb, rgba, size,
};
use rust_i18n::t;
use skyshield_core::app::AppState;
use skyshield_core::game::{GameState, GuessDirection};
use std::{cell::RefCell, rc::Rc, time::Duration};

pub struct GuessFlight {
  pub number: u8,
  pub from: Bounds<Pixels>,
  pub to: Option<Bounds<Pixels>>,
  pub started: Option<std::time::Instant>,
}

pub const FLIGHT_DURATION: Duration = Duration::from_millis(280);

pub fn header(
  palette: GuiPalette,
  mission: &skyshield_core::game::mission::MissionState,
  back: impl IntoElement,
) -> gpui::Div {
  div()
    .w_full()
    .flex()
    .items_center()
    .justify_between()
    .gap(px(8.0))
    .pb(px(5.0))
    .border_b_1()
    .border_color(rgb(palette.accent))
    .child(back)
    .child(
      div()
        .min_w_0()
        .flex_1()
        .child(crate::mission_assets::mission_heading(mission, palette)),
    )
    .child(
      div()
        .flex_none()
        .text_sm()
        .text_color(rgb(palette.accent))
        .child(skyshield_core::app::mission_hits(mission)),
    )
}

// Keep the history in one row so the page height stays put while playing.
const RECENT_GUESS_LIMIT: usize = 6;

pub struct HistorySlots {
  pub numbers: Rc<RefCell<Vec<Option<u8>>>>,
  pub bounds: Rc<RefCell<Vec<Bounds<Pixels>>>>,
}

pub fn numberline(
  app: &AppState,
  palette: GuiPalette,
  state: &GameState,
  progress: Option<f32>,
  hidden_number: Option<u8>,
  chip_padding: f32,
  slots: HistorySlots,
) -> AnyElement {
  let min_b = state.min_bound;
  let max_b = state.max_bound;
  let (left_frac, right_frac) = app.range_track(state, progress);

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
      let hidden = hidden_number == Some(g);
      let dir = state.direction_of(g);
      let (arrow, color, is_win) = match dir {
        GuessDirection::Low => ("▲", palette.cold, false),
        GuessDirection::High => ("▼", palette.warm, false),
        GuessDirection::Win => ("★", palette.win, true),
      };
      chips = chips.child(
        div()
          .px(px(chip_padding))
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

  *slots.numbers.borrow_mut() = chip_numbers;

  let chips = chips.on_children_prepainted(move |children, _, _| {
    *slots.bounds.borrow_mut() = children;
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

pub fn guess_flight(
  palette: GuiPalette,
  number: u8,
  from: Bounds<Pixels>,
  to: Bounds<Pixels>,
  duration: Duration,
) -> AnyElement {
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
      Animation::new(duration).with_easing(ease_in_out),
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
