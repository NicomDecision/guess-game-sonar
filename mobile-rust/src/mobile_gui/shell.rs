use super::*;

impl MobileGuessGameSonar {
  pub(super) fn render_screen(
    &self,
    screen: &Screen,
    palette: GuiPalette,
    cx: &mut Context<Self>,
    fade: ScreenFade,
  ) -> gpui::AnyElement {
    match screen {
      Screen::Menu { .. } => self.render_menu(palette, cx, fade),
      Screen::Playing { .. } => self.render_playing(palette, screen, cx, fade),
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
  ) -> gpui::AnyElement {
    let morph = matches!(
      (&self.app.screen, &trans.target),
      (Screen::Menu { .. }, Screen::Playing { .. }) | (Screen::Playing { .. }, Screen::Menu { .. })
    );
    if !morph {
      let source = div()
        .size_full()
        .flex()
        .flex_col()
        .child(self.render_screen(&self.app.screen, palette, cx, ScreenFade::None));
      let destination = div()
        .size_full()
        .flex()
        .flex_col()
        .child(self.render_screen(&trans.target, palette, cx, ScreenFade::None));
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
            .with_animation("m-trans-fade-out", content_out_anim(), |el, d| {
              el.opacity(1.0 - d)
            })
            .into_any_element(),
          destination
            .with_animation("m-trans-fade-in", content_in_anim(), |el, d| el.opacity(d))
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
    let slot_y = PLAY_TOP_PAD + PILL_HEIGHT + CONTENT_GAP + MODE_PILL_HEIGHT + CONTENT_GAP;
    let ring_cy = slot_y + ring_r;
    let (from_cy, to_cy) = if to_game {
      (radar_cy, ring_cy)
    } else {
      (ring_cy, radar_cy)
    };

    // 0x38 is the faint radar stroke; 0xE6 the lit guess-ring stroke.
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

    // The crosshair contracts into the center (and grows back on the reverse).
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

    // The rotating sweep shrinks with the radar, then hands over to the ring.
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
        let mut path = PathBuilder::fill();
        path.move_to(point(px(cx), px(cy)));
        let steps = 18;
        for i in 0..=steps {
          let a = sweep_angle + (i as f32 / steps as f32) * 0.65;
          path.line_to(point(px(cx + r * a.cos()), px(cy + r * a.sin())));
        }
        path.close();
        if let Ok(path) = path.build() {
          window.paint_path(path, sweep_color);
        }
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

    let source: gpui::AnyElement = match &self.app.screen {
      Screen::Menu { .. } => self.render_menu(palette, cx, ScreenFade::Out),
      Screen::Playing { .. } => self.render_playing(palette, &self.app.screen, cx, ScreenFade::Out),
      _ => div().into_any_element(),
    };
    let destination: gpui::AnyElement = match &trans.target {
      Screen::Menu { .. } => self.render_menu(palette, cx, ScreenFade::In),
      Screen::Playing { .. } => self.render_playing(palette, &trans.target, cx, ScreenFade::In),
      _ => div().into_any_element(),
    };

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
