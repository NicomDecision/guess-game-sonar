use super::*;
use crate::gui_theme::on_fill_color;

impl MobileGuessGameSonar {
  pub(super) fn render_win_modal(
    &self,
    palette: GuiPalette,
    mission: &crate::game::mission::MissionState,
    _progress: Option<f32>,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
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
      .children(
        (!(cx.reduce_motion() || self.app.settings.reduced_motion))
          .then(|| self.app.win_fanfare_progress())
          .flatten()
          .map(|fanfare| fanfare_canvas(palette, fanfare)),
      )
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
              .font_family(MONO_FONT)
              .text_size(px(22.0))
              .font_weight(FontWeight::EXTRA_BOLD)
              .text_color(rgb(palette.win))
              .child(t!("win.badge").to_string()),
          )
          .child(mission_assets::rating(mission, "win.badge"))
          .child(
            div()
              .font_family(MONO_FONT)
              .text_size(px(32.0))
              .font_weight(FontWeight::EXTRA_BOLD)
              .text_color(rgb(palette.win))
              .child(format!(
                "{} / {}",
                mission.hits(),
                mission.config().target_count
              )),
          )
          .child(
            div().text_sm().text_color(rgb(palette.muted)).child(
              t!(
                "mission.targets_hit",
                hits = mission.hits(),
                total = mission.config().target_count
              )
              .to_string(),
            ),
          )
          .child(
            div()
              .w_full()
              .pt(px(12.0))
              .border_t_1()
              .border_color(rgba(border_strong(palette.accent)))
              .text_center()
              .text_sm()
              .text_color(rgb(palette.muted))
              .mb(px(4.0))
              .child(format!(
                "{}: {}",
                t!("play.guesses"),
                mission_attempts(mission)
              )),
          )
          .child(
            div()
              .w_full()
              .flex()
              .flex_col()
              .gap(px(10.0))
              .child(
                div()
                  .id("replay")
                  .w_full()
                  .h(px(44.0))
                  .px(px(10.0))
                  .rounded(px(12.0))
                  .bg(rgb(palette.win))
                  .flex()
                  .items_center()
                  .justify_center()
                  .text_color(rgb(on_fill_color(palette.win)))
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
                  .w_full()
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
    mission: &crate::game::mission::MissionState,
    _progress: Option<f32>,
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
              .font_family(MONO_FONT)
              .text_size(px(22.0))
              .font_weight(FontWeight::EXTRA_BOLD)
              .text_color(rgb(loss_hex))
              .child(t!("loss.badge").to_string()),
          )
          .child(mission_assets::rating(mission, "loss.badge"))
          .child(
            div()
              .font_family(MONO_FONT)
              .text_size(px(32.0))
              .font_weight(FontWeight::EXTRA_BOLD)
              .text_color(rgb(loss_hex))
              .child(format!(
                "{} / {}",
                mission.hits(),
                mission.config().target_count
              )),
          )
          .child(
            div().text_sm().text_color(rgb(palette.muted)).child(
              t!(
                "mission.targets_hit",
                hits = mission.hits(),
                total = mission.config().target_count
              )
              .to_string(),
            ),
          )
          .child(
            div()
              .w_full()
              .pt(px(12.0))
              .border_t_1()
              .border_color(rgba(border_strong(palette.accent)))
              .text_center()
              .text_sm()
              .text_color(rgb(palette.muted))
              .mb(px(4.0))
              .child(
                if mission.phase() == Phase::Finished(Outcome::TimeExpired) {
                  t!("mission.time_expired").to_string()
                } else {
                  t!("mission.attempts_exhausted").to_string()
                },
              )
              .child(format!(" · {}", mission_attempts(mission))),
          )
          .child(
            div()
              .w_full()
              .flex()
              .flex_col()
              .gap(px(10.0))
              .child(
                div()
                  .id("loss-replay")
                  .w_full()
                  .h(px(44.0))
                  .px(px(10.0))
                  .rounded(px(12.0))
                  .bg(rgb(loss_hex))
                  .flex()
                  .items_center()
                  .justify_center()
                  .text_color(rgb(on_fill_color(loss_hex)))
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
                  .w_full()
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

  pub(super) fn render_stats_reset_modal(
    &self,
    palette: GuiPalette,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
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
