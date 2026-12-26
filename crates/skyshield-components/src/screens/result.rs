use crate::mission_assets;
use gpui::{InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div, px};

pub fn result_rating(
  mission: &skyshield_core::game::mission::MissionState,
) -> gpui::Stateful<gpui::Div> {
  div()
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
        .children(
          mission
            .damage_ids()
            .zip(mission.target_models())
            .map(|(damage, model)| {
              div().size(px(52.0)).flex_none().children(
                mission_assets::target(damage, model, false).map(|icon| icon.size(px(52.0))),
              )
            }),
        ),
    )
}

pub fn result_modal(
  palette: crate::gui_theme::GuiPalette,
  mission: &skyshield_core::game::mission::MissionState,
  won: bool,
  overlay: &'static str,
  bottom_padding: f32,
  clock: Option<gpui::AnyElement>,
  actions: gpui::AnyElement,
) -> gpui::AnyElement {
  use crate::gui_theme::{MissionIcon, border_strong, mission_icon, with_alpha};
  use gpui::{FontWeight, prelude::*, rgb, rgba};
  use rust_i18n::t;
  use skyshield_core::{
    app::mission_attempts,
    game::mission::{Outcome, Phase},
  };
  let status = if won { palette.win } else { palette.hot };
  let score = status;
  let border = rgba(border_strong(palette.accent));
  let reason = match mission.phase() {
    Phase::Finished(Outcome::TimeExpired) => Some(t!("mission.time_expired").to_string()),
    Phase::Finished(Outcome::AttemptsExhausted) => {
      Some(t!("mission.attempts_exhausted").to_string())
    }
    _ => None,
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
  let rating = result_rating(mission);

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
    .pb(px(bottom_padding))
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
                .children(mission_icon(MissionIcon::LastLine, 24.0, palette))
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
                .children(clock),
            )
            .child(actions),
        ),
    )
    .into_any_element()
}
