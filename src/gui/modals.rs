use gpui_kit::prelude::FluentBuilder;

use super::gui_theme::{MissionIcon, mission_icon, on_fill_color};
use super::*;

impl GuessGameSonarApp {
  pub(super) fn render_win_modal(
    &self,
    palette: GuiPalette,
    mission: &crate::game::mission::MissionState,
    _progress: Option<f32>,
    cx: &mut Context<Self>,
  ) -> AnyElement {
    self.render_result_modal(palette, mission, true, cx)
  }

  pub(super) fn render_loss_modal(
    &self,
    palette: GuiPalette,
    mission: &crate::game::mission::MissionState,
    _progress: Option<f32>,
    cx: &mut Context<Self>,
  ) -> AnyElement {
    self.render_result_modal(palette, mission, false, cx)
  }

  fn render_result_modal(
    &self,
    palette: GuiPalette,
    mission: &crate::game::mission::MissionState,
    won: bool,
    cx: &mut Context<Self>,
  ) -> AnyElement {
    let status = if won { palette.win } else { palette.hot };
    let score = if won { palette.win } else { palette.warm };
    let border = rgba(border_strong(palette.accent));
    let button_fill = if won { palette.win } else { palette.warm };
    let reason = match mission.phase() {
      Phase::Finished(Outcome::TimeExpired) => Some(t!("mission.time_expired").to_string()),
      Phase::Finished(Outcome::AttemptsExhausted) => {
        Some(t!("mission.attempts_exhausted").to_string())
      }
      _ => None,
    };
    let (overlay, retry_id, menu_id) = if won {
      ("win-modal-overlay", "play-again-btn", "win-menu-btn")
    } else {
      ("loss-modal-overlay", "loss-again-btn", "loss-menu-btn")
    };
    let button = |id, label: String| {
      div()
        .id(id)
        .min_h(px(46.0))
        .when(won, |el| el.w_full())
        .when(!won, |el| el.flex_grow_1().flex_basis(px(140.0)))
        .px(px(8.0))
        .py(px(6.0))
        .rounded(px(12.0))
        .border_1()
        .flex()
        .items_center()
        .justify_center()
        .text_center()
        .text_size(px(15.0))
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .child(div().min_w_0().child(label))
    };
    let attempts = div()
      .w_full()
      .text_size(px(15.0))
      .flex()
      .items_center()
      .gap(px(4.0))
      .when(won, |el| el.justify_between().flex_wrap())
      .when(!won, |el| el.flex_col().text_center())
      .child(
        div()
          .text_color(rgb(if won { palette.muted } else { status }))
          .when(!won, |el| {
            el.text_size(px(20.0)).font_weight(FontWeight::BOLD)
          })
          .child(reason.unwrap_or_else(|| t!("play.guesses").to_string())),
      )
      .child(
        div()
          .text_color(rgb(if won { score } else { palette.foreground }))
          .when(!won, |el| el.text_size(px(20.0)))
          .font_weight(FontWeight::BOLD)
          .child(mission_attempts(mission)),
      );
    let rating = div()
      .id("result-rating")
      .w_full()
      .max_h(px(172.0))
      .overflow_y_scroll()
      .child(
        div()
          .flex()
          .flex_wrap()
          .justify_center()
          .gap(px(8.0))
          .children(mission.damage_ids().map(|damage| {
            div()
              .size(px(52.0))
              .flex_none()
              .children(mission_assets::target(damage, false).map(|icon| icon.size(px(52.0))))
          })),
      );

    div()
      .id(overlay)
      .occlude()
      .absolute()
      .inset_0()
      .bg(rgba(with_alpha(palette.background, 0x9E)))
      .flex()
      .items_center()
      .justify_center()
      .px(px(16.0))
      .pt(px(12.0))
      .pb(px(12.0))
      .child(
        div()
          .id("result-scroll")
          .w_full()
          .max_w(px(396.0))
          .max_h_full()
          .overflow_y_scroll()
          .rounded(px(18.0))
          .bg(rgb(palette.surface))
          .border_1()
          .border_color(rgb(palette.accent))
          .child(
            div()
              .w_full()
              .p(px(20.0))
              .flex()
              .flex_col()
              .items_center()
              .gap(px(12.0))
              .child(
                div()
                  .w_full()
                  .font_family("Neboshchyt Pixel")
                  .text_size(px(if won { 30.0 } else { 24.0 }))
                  .text_center()
                  .text_color(rgb(status))
                  .child(if won {
                    t!("win.badge").to_string()
                  } else {
                    t!("loss.badge").to_string()
                  }),
              )
              .child(
                div()
                  .w_full()
                  .flex()
                  .items_center()
                  .gap(px(10.0))
                  .child(div().flex_1().h(px(1.0)).bg(border))
                  .children(mission_icon(MissionIcon::LastLine, 24.0))
                  .child(div().flex_1().h(px(1.0)).bg(border)),
              )
              .child(rating)
              .child(
                div()
                  .w_full()
                  .text_center()
                  .child(
                    div()
                      .font_family("Neboshchyt Pixel")
                      .text_size(px(36.0))
                      .text_color(rgb(score))
                      .child(format!(
                        "{} / {}",
                        mission.hits(),
                        mission.config().target_count
                      )),
                  )
                  .child(
                    div()
                      .text_size(px(15.0))
                      .text_color(rgb(palette.muted))
                      .child(
                        t!(
                          "mission.targets_hit",
                          hits = mission.hits(),
                          total = mission.config().target_count
                        )
                        .to_string(),
                      ),
                  ),
              )
              .child(
                div()
                  .w_full()
                  .border_t_1()
                  .border_color(border)
                  .pt(px(10.0))
                  .child(attempts)
                  .child(mission_assets::clock(
                    mission.elapsed(Instant::now()),
                    palette,
                  )),
              )
              .child(
                div()
                  .w_full()
                  .flex()
                  .when(won, |el| el.flex_col())
                  .when(!won, |el| el.flex_wrap())
                  .gap(px(8.0))
                  .child(
                    button(retry_id, t!("common.play_again").to_string())
                      .bg(if won {
                        rgb(button_fill)
                      } else {
                        rgba(accent_soft(button_fill))
                      })
                      .border_color(rgb(if self.win_selected == 0 {
                        palette.foreground
                      } else {
                        button_fill
                      }))
                      .text_color(rgb(if won {
                        on_fill_color(button_fill)
                      } else {
                        button_fill
                      }))
                      .on_click(cx.listener(|this, _, window, cx| this.replay(window, cx))),
                  )
                  .child(
                    button(menu_id, t!("common.change_difficulty").to_string())
                      .border_color(if self.win_selected == 1 {
                        rgb(palette.accent)
                      } else {
                        border
                      })
                      .text_color(rgb(palette.foreground))
                      .hover(|s| s.border_color(rgb(palette.accent)))
                      .on_click(cx.listener(|this, _, window, cx| this.show_menu(window, cx))),
                  ),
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
