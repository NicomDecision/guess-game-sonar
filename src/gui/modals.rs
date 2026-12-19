use super::gui_theme::on_fill_color;
use super::*;

impl GuessGameSonarApp {
  pub(super) fn render_win_modal(
    &self,
    palette: GuiPalette,
    state: &GameState,
    progress: Option<f32>,
    cx: &mut Context<Self>,
  ) -> AnyElement {
    let lock_reticle = result_target(palette.win, true, progress);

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
                  .text_color(rgb(on_fill_color(palette.win)))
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
    progress: Option<f32>,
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
              .child(result_target(danger, false, progress))
              .child(
                div()
                  .relative()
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
                  .text_color(rgb(on_fill_color(danger)))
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
                  .text_color(rgb(on_fill_color(palette.hot)))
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

  pub(super) fn render_stats_reset_modal(
    &self,
    palette: GuiPalette,
    cx: &mut Context<Self>,
  ) -> AnyElement {
    let button = |id, label: String| {
      div()
        .id(id)
        .min_h(px(44.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.0))
        .border_1()
        .border_color(rgba(border_strong(palette.accent)))
        .text_sm()
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .child(label)
    };

    div()
      .id("stats-reset-overlay")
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
      .px(px(16.0))
      .child(
        div()
          .w_full()
          .max_w(px(340.0))
          .rounded(px(16.0))
          .bg(rgb(palette.surface))
          .border_1()
          .border_color(rgba(border_strong(palette.accent)))
          .p(px(16.0))
          .flex()
          .flex_col()
          .gap(px(10.0))
          .text_color(rgb(palette.foreground))
          .child(
            div()
              .font_family(MONO_FONT)
              .font_weight(FontWeight::BOLD)
              .child(t!("stats.reset_title").to_string()),
          )
          .child(div().text_sm().child(t!("stats.reset_body").to_string()))
          .child(
            div()
              .flex()
              .flex_wrap()
              .justify_end()
              .gap(px(8.0))
              .child(
                button("stats-reset-cancel", t!("common.cancel").to_string()).on_click(
                  cx.listener(|this, _, _, cx| {
                    this.confirm_stats_reset = false;
                    cx.notify();
                  }),
                ),
              )
              .child(
                button("stats-reset-confirm", t!("stats.reset_confirm").to_string())
                  .border_color(rgb(palette.hot))
                  .text_color(rgb(palette.hot))
                  .on_click(cx.listener(|this, _, _, cx| {
                    this.app.reset_stats();
                    this.confirm_stats_reset = false;
                    cx.notify();
                  })),
              ),
          ),
      )
      .into_any_element()
  }
}
