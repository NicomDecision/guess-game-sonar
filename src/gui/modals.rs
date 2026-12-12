use super::*;

impl GuessGameSonarApp {
  // Full-screen confetti behind the victory card. Painted by the root so it
  // covers the whole window, not only the modal's padded inner box.
  pub(super) fn win_fanfare_progress(&self, cx: &Context<Self>) -> Option<f32> {
    if cx.reduce_motion() {
      return None;
    }
    let start = self.app.win_started?;
    let elapsed = start.elapsed().as_secs_f32();
    if elapsed >= FANFARE_DURATION.as_secs_f32() {
      return None;
    }
    Some(elapsed / FANFARE_DURATION.as_secs_f32())
  }

  pub(super) fn render_win_modal(
    &self,
    palette: GuiPalette,
    state: &GameState,
    cx: &mut Context<Self>,
  ) -> AnyElement {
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

        // Subtle halo
        let halo_bounds = Bounds {
          origin: point(px(cx - r), px(cy - r)),
          size: size(px(r * 2.0), px(r * 2.0)),
        };
        window.paint_quad(fill(halo_bounds, rgba(with_alpha(win_hex, 0x16))).corner_radii(px(r)));

        // Thin precision ring
        paint_circle_stroke(
          window,
          cx,
          cy,
          r,
          1.0,
          rgba(with_alpha(win_hex, 0x45)).into(),
        );

        // 4 subtle cardinal reticle ticks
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
      .occlude()
      .absolute()
      .top_0()
      .right_0()
      .bottom_0()
      .left_0()
      .bg(rgba(with_alpha(palette.background, 0xCC)))
      .flex()
      .items_center()
      .justify_center()
      .px(px(20.0))
      .child(
        div()
          .relative()
          .w_full()
          .max_w(px(380.0))
          .rounded(px(20.0))
          .bg(rgb(palette.surface))
          .border_1()
          .border_color(rgba(with_alpha(palette.win, 0x88)))
          .p(px(24.0))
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
              .w(px(96.0))
              .h(px(96.0))
              .flex()
              .items_center()
              .justify_center()
              .child(lock_reticle)
              .child(
                div()
                  .relative()
                  .font_family(MONO_FONT)
                  .text_size(px(40.0))
                  .line_height(px(42.0))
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
                  .id("play-again-btn")
                  .h(px(44.0))
                  .px(px(14.0))
                  .rounded(px(12.0))
                  .bg(rgb(palette.win))
                  .border_2()
                  .border_color(rgb(if self.win_selected == 0 {
                    palette.foreground
                  } else {
                    palette.win
                  }))
                  .flex()
                  .items_center()
                  .justify_center()
                  .text_color(rgb(0x031F14))
                  .text_sm()
                  .font_weight(FontWeight::BOLD)
                  .whitespace_nowrap()
                  .cursor_pointer()
                  .child(t!("common.play_again").to_string())
                  .on_click(cx.listener(move |this, _, window, cx| {
                    this.replay(window, cx);
                  })),
              )
              .child(
                div()
                  .id("win-menu-btn")
                  .h(px(44.0))
                  .px(px(14.0))
                  .rounded(px(12.0))
                  .border_2()
                  .border_color(if self.win_selected == 1 {
                    rgb(palette.accent)
                  } else {
                    rgba(border_strong(palette.accent))
                  })
                  .flex()
                  .items_center()
                  .justify_center()
                  .text_color(rgb(palette.foreground))
                  .text_sm()
                  .font_weight(FontWeight::BOLD)
                  .whitespace_nowrap()
                  .cursor_pointer()
                  .hover(|s| s.border_color(rgb(palette.accent)))
                  .child(t!("common.change_difficulty").to_string())
                  .on_click(cx.listener(|this, _, window, cx| {
                    this.show_menu(window, cx);
                  })),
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
  ) -> AnyElement {
    let danger = palette.hot;

    div()
      .id("loss-modal-overlay")
      .occlude()
      .absolute()
      .top_0()
      .right_0()
      .bottom_0()
      .left_0()
      .bg(rgba(with_alpha(palette.background, 0xCC)))
      .flex()
      .items_center()
      .justify_center()
      .px(px(20.0))
      .child(
        div()
          .relative()
          .w_full()
          .max_w(px(380.0))
          .rounded(px(20.0))
          .bg(rgb(palette.surface))
          .border_1()
          .border_color(rgba(with_alpha(danger, 0x88)))
          .p(px(24.0))
          .flex()
          .flex_col()
          .items_center()
          .gap(px(12.0))
          .child(
            div()
              .px(px(12.0))
              .py(px(4.0))
              .rounded_full()
              .bg(rgba(with_alpha(danger, 0x1E)))
              .font_family(MONO_FONT)
              .text_xs()
              .font_weight(FontWeight::EXTRA_BOLD)
              .text_color(rgb(danger))
              .child(t!("loss.badge").to_string()),
          )
          .child(
            div()
              .relative()
              .w(px(96.0))
              .h(px(96.0))
              .flex()
              .items_center()
              .justify_center()
              .child(
                div()
                  .font_family(MONO_FONT)
                  .text_size(px(40.0))
                  .line_height(px(42.0))
                  .font_weight(FontWeight::EXTRA_BOLD)
                  .text_color(rgb(danger))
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
                  .id("loss-again-btn")
                  .h(px(44.0))
                  .px(px(14.0))
                  .rounded(px(12.0))
                  .bg(rgb(danger))
                  .border_2()
                  .border_color(rgb(if self.win_selected == 0 {
                    palette.foreground
                  } else {
                    danger
                  }))
                  .flex()
                  .items_center()
                  .justify_center()
                  .text_color(rgb(0x2A0510))
                  .text_sm()
                  .font_weight(FontWeight::BOLD)
                  .whitespace_nowrap()
                  .cursor_pointer()
                  .child(t!("common.play_again").to_string())
                  .on_click(cx.listener(move |this, _, window, cx| {
                    this.replay(window, cx);
                  })),
              )
              .child(
                div()
                  .id("loss-menu-btn")
                  .h(px(44.0))
                  .px(px(14.0))
                  .rounded(px(12.0))
                  .border_2()
                  .border_color(if self.win_selected == 1 {
                    rgb(palette.accent)
                  } else {
                    rgba(border_strong(palette.accent))
                  })
                  .flex()
                  .items_center()
                  .justify_center()
                  .text_color(rgb(palette.foreground))
                  .text_sm()
                  .font_weight(FontWeight::BOLD)
                  .whitespace_nowrap()
                  .cursor_pointer()
                  .hover(|s| s.border_color(rgb(palette.accent)))
                  .child(t!("common.change_difficulty").to_string())
                  .on_click(cx.listener(|this, _, window, cx| {
                    this.show_menu(window, cx);
                  })),
              ),
          ),
      )
      .into_any_element()
  }

  pub(super) fn render_quit_modal(
    &self,
    palette: GuiPalette,
    cx: &mut Context<Self>,
  ) -> AnyElement {
    div()
      .id("quit-modal-overlay")
      .occlude()
      .absolute()
      .top_0()
      .right_0()
      .bottom_0()
      .left_0()
      .bg(rgba(with_alpha(palette.background, 0xCC)))
      .flex()
      .items_center()
      .justify_center()
      .px(px(20.0))
      .child(
        div()
          .w_full()
          .max_w(px(340.0))
          .rounded(px(20.0))
          .bg(rgb(palette.surface))
          .border_1()
          .border_color(rgba(border_strong(palette.accent)))
          .p(px(22.0))
          .flex()
          .flex_col()
          .gap(px(10.0))
          .child(
            div()
              .font_family(MONO_FONT)
              .text_base()
              .font_weight(FontWeight::EXTRA_BOLD)
              .text_color(rgb(palette.foreground))
              .child(t!("quit.title").to_string()),
          )
          .child(
            div()
              .text_sm()
              .text_color(rgb(palette.muted))
              .mb(px(6.0))
              .child(t!("quit.body").to_string()),
          )
          .child(
            div()
              .w_full()
              .grid()
              .grid_cols(2)
              .gap(px(10.0))
              .child(
                div()
                  .id("quit-cancel-btn")
                  .h(px(40.0))
                  .px(px(14.0))
                  .rounded(px(12.0))
                  .border_1()
                  .border_color(rgba(border_strong(palette.accent)))
                  .flex()
                  .items_center()
                  .justify_center()
                  .text_color(rgb(palette.foreground))
                  .text_sm()
                  .font_weight(FontWeight::BOLD)
                  .whitespace_nowrap()
                  .cursor_pointer()
                  .hover(|s| s.border_color(rgb(palette.accent)))
                  .child(t!("common.cancel").to_string())
                  .on_click(cx.listener(|this, _, window, cx| {
                    this.confirm_quit = false;
                    window.focus(&this.focus_handle, cx);
                    cx.notify();
                  })),
              )
              .child(
                div()
                  .id("quit-confirm-btn")
                  .h(px(40.0))
                  .px(px(14.0))
                  .rounded(px(12.0))
                  .bg(rgb(palette.hot))
                  .flex()
                  .items_center()
                  .justify_center()
                  .text_color(rgb(0xFFFFFF))
                  .text_sm()
                  .font_weight(FontWeight::BOLD)
                  .whitespace_nowrap()
                  .cursor_pointer()
                  .child(t!("common.quit").to_string())
                  .on_click(cx.listener(|_, _, _, cx| cx.quit())),
              ),
          ),
      )
      .into_any_element()
  }
}
