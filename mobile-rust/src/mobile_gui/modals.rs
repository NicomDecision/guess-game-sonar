use super::*;

impl MobileGuessGameSonar {
  pub(super) fn render_win_modal(
    &self,
    palette: GuiPalette,
    state: &GameState,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    let fanfare = if cx.reduce_motion() {
      1.0
    } else {
      self
        .app
        .win_started
        .map(|start| {
          (start.elapsed().as_secs_f32() % FANFARE_DURATION.as_secs_f32())
            / FANFARE_DURATION.as_secs_f32()
        })
        .unwrap_or(0.0)
    };
    let win_hex = palette.win;

    let lock_reticle = canvas(
      |_, _, _| {},
      move |bounds, _, window, _| {
        let cx = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
        let cy = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
        let r = f32::from(bounds.size.width).min(f32::from(bounds.size.height)) * 0.5 - 3.0;
        if r <= 0.0 {
          return;
        }

        let halo_bounds = Bounds {
          origin: point(px(cx - r), px(cy - r)),
          size: size(px(r * 2.0), px(r * 2.0)),
        };
        window.paint_quad(fill(halo_bounds, rgba(with_alpha(win_hex, 0x16))).corner_radii(px(r)));

        paint_circle_stroke(
          window,
          cx,
          cy,
          r,
          1.0,
          rgba(with_alpha(win_hex, 0x45)).into(),
        );

        let tick_color: Hsla = rgba(with_alpha(win_hex, 0x70)).into();
        let mut ticks = PathBuilder::stroke(px(1.2));
        for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
          ticks.move_to(point(px(cx + dx * (r - 5.0)), px(cy + dy * (r - 5.0))));
          ticks.line_to(point(px(cx + dx * (r + 3.0)), px(cy + dy * (r + 3.0))));
        }
        if let Ok(path) = ticks.build() {
          window.paint_path(path, tick_color);
        }
      },
    )
    .size_full()
    .absolute()
    .top_0()
    .left_0();

    div()
      .id("win-modal-overlay")
      .absolute()
      .top_0()
      .right_0()
      .bottom_0()
      .left_0()
      .occlude()
      .bg(rgba(with_alpha(palette.background, 0xCC)))
      .flex()
      .items_center()
      .justify_center()
      .px(px(18.0))
      .child(fanfare_canvas(palette, fanfare))
      .child(
        div()
          .relative()
          .w_full()
          .max_w(px(340.0))
          .rounded(px(20.0))
          .bg(rgb(palette.surface))
          .border_1()
          .border_color(rgba(with_alpha(palette.win, 0x88)))
          .p(px(22.0))
          .flex()
          .flex_col()
          .items_center()
          .gap(px(12.0))
          .child(
            div()
              .px(px(12.0))
              .py(px(4.0))
              .rounded_full()
              .bg(rgba(with_alpha(palette.win, 0x1E)))
              .font_family(MONO_FONT)
              .text_xs()
              .font_weight(FontWeight::EXTRA_BOLD)
              .text_color(rgb(palette.win))
              .child(t!("win.badge").to_string()),
          )
          .child(
            div()
              .relative()
              .w(px(92.0))
              .h(px(92.0))
              .flex()
              .items_center()
              .justify_center()
              .child(lock_reticle)
              .child(
                div()
                  .relative()
                  .font_family(MONO_FONT)
                  .text_size(px(38.0))
                  .line_height(px(40.0))
                  .font_weight(FontWeight::EXTRA_BOLD)
                  .text_color(rgb(palette.win))
                  .child(state.secret.to_string()),
              ),
          )
          .child(
            div()
              .text_sm()
              .text_color(rgb(palette.muted))
              .mb(px(4.0))
              .child(t!("win.detail", attempts = state.attempts).to_string()),
          )
          .child(
            div()
              .w_full()
              .grid()
              .grid_cols(2)
              .gap(px(10.0))
              .child(
                div()
                  .id("replay")
                  .h(px(44.0))
                  .px(px(10.0))
                  .rounded(px(12.0))
                  .bg(rgb(palette.win))
                  .flex()
                  .items_center()
                  .justify_center()
                  .text_color(rgb(0x031F14))
                  .text_xs()
                  .font_weight(FontWeight::BOLD)
                  .whitespace_nowrap()
                  .cursor_pointer()
                  .child(t!("common.play_again").to_string())
                  .on_click(cx.listener(move |this, _, _, cx| this.replay(cx))),
              )
              .child(
                div()
                  .id("win-menu")
                  .h(px(44.0))
                  .px(px(10.0))
                  .rounded(px(12.0))
                  .border_1()
                  .border_color(rgba(border_strong(palette.accent)))
                  .flex()
                  .items_center()
                  .justify_center()
                  .text_color(rgb(palette.foreground))
                  .text_xs()
                  .font_weight(FontWeight::BOLD)
                  .whitespace_nowrap()
                  .cursor_pointer()
                  .child(t!("common.change_difficulty").to_string())
                  .on_click(cx.listener(|this, _, _, cx| this.show_menu(cx))),
              ),
          ),
      )
      .into_any_element()
  }

  pub(super) fn render_loss_modal(
    &self,
    palette: GuiPalette,
    state: &GameState,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    let loss_hex = palette.hot;

    div()
      .id("loss-modal-overlay")
      .absolute()
      .top_0()
      .right_0()
      .bottom_0()
      .left_0()
      .occlude()
      .bg(rgba(with_alpha(palette.background, 0xCC)))
      .flex()
      .items_center()
      .justify_center()
      .px(px(18.0))
      .child(
        div()
          .relative()
          .w_full()
          .max_w(px(340.0))
          .rounded(px(20.0))
          .bg(rgb(palette.surface))
          .border_1()
          .border_color(rgba(with_alpha(loss_hex, 0x88)))
          .p(px(22.0))
          .flex()
          .flex_col()
          .items_center()
          .gap(px(12.0))
          .child(
            div()
              .px(px(12.0))
              .py(px(4.0))
              .rounded_full()
              .bg(rgba(with_alpha(loss_hex, 0x1E)))
              .font_family(MONO_FONT)
              .text_xs()
              .font_weight(FontWeight::EXTRA_BOLD)
              .text_color(rgb(loss_hex))
              .child(t!("loss.badge").to_string()),
          )
          .child(
            div()
              .w(px(92.0))
              .h(px(92.0))
              .rounded_full()
              .border_2()
              .border_color(rgba(with_alpha(loss_hex, 0x55)))
              .flex()
              .items_center()
              .justify_center()
              .child(
                div()
                  .font_family(MONO_FONT)
                  .text_size(px(38.0))
                  .line_height(px(40.0))
                  .font_weight(FontWeight::EXTRA_BOLD)
                  .text_color(rgb(palette.foreground))
                  .child(state.secret.to_string()),
              ),
          )
          .child(
            div()
              .text_sm()
              .text_color(rgb(palette.muted))
              .mb(px(4.0))
              .child(t!("loss.detail", secret = state.secret).to_string()),
          )
          .child(
            div()
              .w_full()
              .grid()
              .grid_cols(2)
              .gap(px(10.0))
              .child(
                div()
                  .id("loss-replay")
                  .h(px(44.0))
                  .px(px(10.0))
                  .rounded(px(12.0))
                  .bg(rgb(loss_hex))
                  .flex()
                  .items_center()
                  .justify_center()
                  .text_color(rgb(palette.background))
                  .text_xs()
                  .font_weight(FontWeight::BOLD)
                  .whitespace_nowrap()
                  .cursor_pointer()
                  .child(t!("common.play_again").to_string())
                  .on_click(cx.listener(move |this, _, _, cx| this.replay(cx))),
              )
              .child(
                div()
                  .id("loss-menu")
                  .h(px(44.0))
                  .px(px(10.0))
                  .rounded(px(12.0))
                  .border_1()
                  .border_color(rgba(border_strong(palette.accent)))
                  .flex()
                  .items_center()
                  .justify_center()
                  .text_color(rgb(palette.foreground))
                  .text_xs()
                  .font_weight(FontWeight::BOLD)
                  .whitespace_nowrap()
                  .cursor_pointer()
                  .child(t!("common.change_difficulty").to_string())
                  .on_click(cx.listener(|this, _, _, cx| this.show_menu(cx))),
              ),
          ),
      )
      .into_any_element()
  }
}
