use gpui_kit::component::{Icon, IconName};

use super::*;

// Brand wordmark; not a locale key, like `main::APP_NAME`.
const WORDMARK: &str = "SONAR";

pub(super) fn back_button(id: &'static str, palette: GuiPalette) -> Stateful<Div> {
  div()
    .id(id)
    .cursor_pointer()
    .px(px(16.0))
    .py(px(8.0))
    .rounded(px(8.0))
    .bg(rgb(palette.surface))
    .border_1()
    .border_color(rgba(border_subtle(palette.muted)))
    .hover(|s| s.border_color(rgb(palette.accent)))
    .font_family(MONO_FONT)
    .text_xs()
    .font_weight(FontWeight::BOLD)
    .text_color(rgb(palette.foreground))
    .child(t!("common.back").to_string())
}

impl GuessGameSonarApp {
  pub(super) fn render_title_bar(&self, palette: GuiPalette, cx: &mut Context<Self>) -> TitleBar {
    let diff_fade = match (
      &self.app.screen,
      self.app.transition.as_ref().map(|t| &t.target),
    ) {
      (Screen::Menu { .. }, Some(Screen::Playing { .. })) => Some(ScreenFade::In),
      (Screen::Playing { .. }, Some(Screen::Menu { .. })) => Some(ScreenFade::Out),
      (Screen::Playing { .. }, _) => Some(ScreenFade::None),
      _ => None,
    };
    let mut actions = div()
      .flex()
      .items_center()
      .gap(px(6.0))
      .pr(px(10.0))
      .flex_shrink_0();
    let title_pill = |id: &'static str| {
      div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .h(px(24.0))
        .px(px(10.0))
        .rounded_full()
        .border_1()
        .border_color(rgba(border_strong(palette.accent)))
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .text_color(rgb(palette.foreground))
        .cursor_pointer()
        .hover(|s| s.bg(rgba(accent_soft(palette.accent))))
    };

    if let Some(fade) = diff_fade {
      let menu_btn = title_pill("menu-btn")
        .child(
          div()
            .font_family(MONO_FONT)
            .child(t!("nav.difficulty").to_string()),
        )
        .on_click(cx.listener(|this, _, window, cx| {
          this.show_menu(window, cx);
        }));
      let menu_btn = match fade {
        ScreenFade::None => menu_btn.into_any_element(),
        ScreenFade::Out => menu_btn
          .with_animation("title-menu-btn-out", content_out_anim(), |el, d| {
            el.opacity(1.0 - d)
          })
          .into_any_element(),
        ScreenFade::In => menu_btn
          .with_animation("title-menu-btn-in", content_in_anim(), |el, d| {
            el.opacity(d)
          })
          .into_any_element(),
      };
      actions = actions.child(menu_btn);
    }

    actions = actions.child(
      title_pill("settings-btn")
        .child(Icon::new(IconName::Settings).size(px(16.0)))
        .on_click(cx.listener(|this, _, window, cx| {
          this.open_settings(window, cx);
        })),
    );

    TitleBar::new()
      .bg(rgb(palette.surface_elevated))
      .border_color(rgba(border_subtle(palette.accent)))
      .text_color(rgb(palette.foreground))
      .child(
        div().flex().items_center().child(
          div()
            .font_family(MONO_FONT)
            .font_weight(FontWeight::EXTRA_BOLD)
            .text_sm()
            .whitespace_nowrap()
            .child(WORDMARK),
        ),
      )
      .child(actions)
  }

  pub(super) fn render_screen(
    &self,
    screen: &Screen,
    palette: GuiPalette,
    fade: ScreenFade,
    cx: &mut Context<Self>,
  ) -> AnyElement {
    match screen {
      Screen::Menu { selected } => self.render_menu(palette, *selected, cx, fade),
      Screen::Playing {
        level,
        level_key,
        state,
        ..
      } => self.render_playing(palette, *level, level_key, state, cx, fade),
      Screen::Stats => self.render_stats(palette, cx),
      Screen::CustomSetup {
        min,
        max,
        max_attempts,
      } => self.render_custom_setup(palette, *min, *max, *max_attempts, cx),
      Screen::Settings => self.render_settings(palette, cx),
    }
  }

  pub(super) fn render_transition(
    &self,
    trans: &Transition,
    w: f32,
    h: f32,
    palette: GuiPalette,
    cx: &mut Context<Self>,
  ) -> AnyElement {
    let morph = matches!(
      (&self.app.screen, &trans.target),
      (Screen::Menu { .. }, Screen::Playing { .. }) | (Screen::Playing { .. }, Screen::Menu { .. })
    );
    if !morph {
      let source = div()
        .size_full()
        .flex()
        .flex_col()
        .child(self.render_screen(&self.app.screen, palette, ScreenFade::None, cx));
      let destination = div()
        .size_full()
        .flex()
        .flex_col()
        .child(self.render_screen(&trans.target, palette, ScreenFade::None, cx));
      let panel = trans.panel_motion(&self.app.screen);
      let (source, destination) = if let Some((direction, progress)) = panel {
        let travel = direction * 14.0;
        (
          source
            .relative()
            .top(px(-travel * progress))
            .opacity(1.0 - progress)
            .into_any_element(),
          destination
            .relative()
            .top(px(travel * (1.0 - progress)))
            .opacity(progress)
            .into_any_element(),
        )
      } else {
        (
          source
            .with_animation("trans-fade-out", content_out_anim(), |el, d| {
              el.opacity(1.0 - d)
            })
            .into_any_element(),
          destination
            .with_animation("trans-fade-in", content_in_anim(), |el, d| el.opacity(d))
            .into_any_element(),
        )
      };
      return div()
        .relative()
        .flex_1()
        .w_full()
        .overflow_hidden()
        .child(source)
        .child(
          div()
            .absolute()
            .top_0()
            .right_0()
            .bottom_0()
            .left_0()
            .child(destination),
        )
        .children(panel.map(|_| div().absolute().top_0().left_0().size_full().occlude()))
        .into_any_element();
    }

    let to_game = matches!(trans.target, Screen::Playing { .. });

    // Radar geometry (mirrors the menu canvas) and the playing screen's ring
    // slot (mirrors render_playing paddings). Every radar element collapses
    // onto the ring slot, or expands out of it on the way back.
    let min_dim = w.min(h);
    let radar_r = min_dim * 0.46;
    let ring_r = GAME_RING_SIZE * 0.5;
    let center_x = w * 0.5;
    let radar_cy = h * 0.5;
    let slot_y = PLAY_TOP_PAD + MODE_PILL_HEIGHT + CONTENT_GAP;
    let ring_cy = slot_y + ring_r;
    let (from_cy, to_cy) = if to_game {
      (radar_cy, ring_cy)
    } else {
      (ring_cy, radar_cy)
    };

    const RADAR_ALPHA: u8 = 0x38;
    const RING_ALPHA: u8 = 0xE6;

    let sweep_angle = (self.app.tick as f32 * 0.025) % std::f32::consts::TAU;
    let sweep_color: Hsla = rgba(with_alpha(palette.accent, 0x24)).into();

    let mut radar_layer = div().absolute().top_0().left_0().w_full().h_full();

    // Three concentric rings converge onto one. The outer one thickens and
    // brightens into the guess ring; the inner two merge and fade into it.
    for (index, scale) in [1.0_f32, 0.68, 0.35].into_iter().enumerate() {
      let outer = index == 0;
      let (from_r, to_r) = if to_game {
        (radar_r * scale, ring_r)
      } else {
        (ring_r, radar_r * scale)
      };
      let (from_alpha, to_alpha) = match (outer, to_game) {
        (true, true) => (RADAR_ALPHA, RING_ALPHA),
        (true, false) => (RING_ALPHA, RADAR_ALPHA),
        (false, true) => (RADAR_ALPHA, 0),
        (false, false) => (0, RADAR_ALPHA),
      };
      let (from_bw, to_bw) = match (outer, to_game) {
        (true, true) => (1.0, 3.0),
        (true, false) => (3.0, 1.0),
        _ => (1.0, 1.0),
      };
      let id = ["trans-ring-0", "trans-ring-1", "trans-ring-2"][index];

      radar_layer = radar_layer.child(
        div()
          .absolute()
          .left(px(center_x - from_r))
          .top(px(from_cy - from_r))
          .w(px(from_r * 2.0))
          .h(px(from_r * 2.0))
          .rounded_full()
          .border(px(from_bw))
          .border_color(rgba(with_alpha(palette.accent, from_alpha)))
          .with_animation(id, full_anim(), move |el, d| {
            let r = from_r + (to_r - from_r) * d;
            let alpha = from_alpha as f32 + (to_alpha as f32 - from_alpha as f32) * d;
            let bw = from_bw + (to_bw - from_bw) * d;
            el.left(px(center_x - r))
              .top(px(from_cy + (to_cy - from_cy) * d - r))
              .w(px(r * 2.0))
              .h(px(r * 2.0))
              .border(px(bw))
              .border_color(rgba(with_alpha(palette.accent, alpha as u8)))
          }),
      );
    }

    let (len_from, len_to) = if to_game { (1.0, 0.0) } else { (0.0, 1.0) };
    let (cross_from, cross_to) = if to_game {
      (RADAR_ALPHA, 0)
    } else {
      (0, RADAR_ALPHA)
    };
    let cross_color = rgba(with_alpha(palette.accent, cross_from));

    let h_line = div()
      .absolute()
      .left(px(center_x - w * len_from * 0.5))
      .top(px(from_cy - 0.5))
      .w(px(w * len_from))
      .h(px(1.0))
      .bg(cross_color)
      .with_animation("trans-cross-h", full_anim(), move |el, d| {
        let len = len_from + (len_to - len_from) * d;
        let alpha = cross_from as f32 + (cross_to as f32 - cross_from as f32) * d;
        el.left(px(center_x - w * len * 0.5))
          .top(px(from_cy + (to_cy - from_cy) * d - 0.5))
          .w(px(w * len))
          .bg(rgba(with_alpha(palette.accent, alpha as u8)))
      });

    let v_line = div()
      .absolute()
      .left(px(center_x - 0.5))
      .top(px(from_cy - h * len_from * 0.5))
      .w(px(1.0))
      .h(px(h * len_from))
      .bg(cross_color)
      .with_animation("trans-cross-v", full_anim(), move |el, d| {
        let len = len_from + (len_to - len_from) * d;
        let alpha = cross_from as f32 + (cross_to as f32 - cross_from as f32) * d;
        el.left(px(center_x - 0.5))
          .top(px(from_cy + (to_cy - from_cy) * d - h * len * 0.5))
          .h(px(h * len))
          .bg(rgba(with_alpha(palette.accent, alpha as u8)))
      });

    let (side_from, side_to) = if to_game {
      (radar_r * 2.0, GAME_RING_SIZE)
    } else {
      (GAME_RING_SIZE, radar_r * 2.0)
    };
    let sweep = canvas(
      |_, _, _| {},
      move |bounds, _, window, _| {
        let cx = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
        let cy = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
        let r = f32::from(bounds.size.width).min(f32::from(bounds.size.height)) * 0.5;
        if r <= 0.0 {
          return;
        }
        paint_radar_sweep(window, cx, cy, r, sweep_angle, sweep_color);
      },
    )
    .absolute()
    .left(px(center_x - side_from * 0.5))
    .top(px(from_cy - side_from * 0.5))
    .w(px(side_from))
    .h(px(side_from))
    .with_animation("trans-sweep", full_anim(), move |el, d| {
      let side = side_from + (side_to - side_from) * d;
      let cy = from_cy + (to_cy - from_cy) * d;
      let opacity = if to_game {
        (1.0 - (d - 0.6) / 0.4).clamp(0.0, 1.0)
      } else {
        (d / 0.4).clamp(0.0, 1.0)
      };
      el.left(px(center_x - side * 0.5))
        .top(px(cy - side * 0.5))
        .w(px(side))
        .h(px(side))
        .opacity(opacity)
    });

    radar_layer = radar_layer.child(h_line).child(v_line).child(sweep);

    let source = self.render_screen(&self.app.screen, palette, ScreenFade::Out, cx);
    let destination = self.render_screen(&trans.target, palette, ScreenFade::In, cx);

    div()
      .relative()
      .flex_1()
      .w_full()
      .overflow_hidden()
      .flex()
      .flex_col()
      .child(radar_layer)
      .child(source)
      .child(
        div()
          .absolute()
          .top_0()
          .right_0()
          .bottom_0()
          .left_0()
          .flex()
          .flex_col()
          .child(destination),
      )
      .into_any_element()
  }
}
