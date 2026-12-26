use super::panels::panel_column;
use crate::{
  gui_theme::{GuiPalette, MissionIcon, StatEmoji, border_strong, mission_icon, stat_emoji},
  mission_assets,
};
use gpui::{FontWeight, IntoElement, ParentElement, Styled, div, px, rgb, rgba};
use rust_i18n::t;
use skyshield_core::{
  app::AppState,
  game::{CUSTOM_KEY, Level},
};

pub fn content(
  app: &AppState,
  palette: GuiPalette,
  heading: gpui::Div,
  reset: impl IntoElement,
) -> gpui::Div {
  let totals = app.stats.totals(None);
  let card = |label: String, count: usize, color, icon: gpui::AnyElement| {
    stat_panel(palette)
      .flex_1()
      .min_w(px(0.0))
      .min_h(px(84.0))
      .items_center()
      .gap(px(8.0))
      .child(icon)
      .child(
        div()
          .flex_1()
          .min_w(px(0.0))
          .flex()
          .flex_col()
          .gap(px(2.0))
          .child(div().text_sm().line_height(px(17.0)).child(label))
          .child(stat_value(count.to_string(), color)),
      )
  };
  let record = |key, label, icon, stripe| {
    let best = app.stats.totals(Some(key)).best_hits;
    stat_panel(palette)
      .min_h(px(56.0))
      .items_center()
      .gap(px(10.0))
      .border_l(px(4.0))
      .border_color(rgb(stripe))
      .child(stat_icon(icon, StatEmoji::Best, 32.0, palette))
      .child(
        div()
          .min_w(px(0.0))
          .flex_1()
          .flex()
          .flex_col()
          .gap(px(2.0))
          .child(
            div()
              .text_size(px(15.0))
              .font_weight(FontWeight::SEMIBOLD)
              .child(label),
          )
          .child(
            div()
              .text_sm()
              .text_color(rgb(palette.muted))
              .child(best.map_or_else(
                || "—".to_string(),
                |(hits, total)| t!("mission.targets_hit", hits = hits, total = total).to_string(),
              )),
          ),
      )
  };
  let rate = format!("{:.1}%", totals.win_rate());
  let rate = match rust_i18n::locale().as_ref() {
    "uk" | "fr" | "es" => rate.replace('.', ","),
    _ => rate,
  };

  panel_column()
    .child(
      div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(heading.flex_1().min_w(px(0.0)))
        .child(reset),
    )
    .child(
      div()
        .flex()
        .gap(px(10.0))
        .child(card(
          t!("custom.target_count").to_string(),
          totals.hits,
          palette.warm,
          div()
            .children(mission_assets::target(Some(0), 0, false))
            .into_any_element(),
        ))
        .child(card(
          t!("menu.stats_compact", count = totals.completed()).to_string(),
          totals.completed(),
          palette.warm,
          stat_icon(MissionIcon::Patrol, StatEmoji::Played, 28.0, palette).into_any_element(),
        )),
    )
    .child(
      div()
        .flex()
        .gap(px(10.0))
        .child(card(
          t!("win.badge").to_string(),
          totals.won,
          palette.win,
          stat_icon(MissionIcon::StatWins, StatEmoji::Wins, 32.0, palette).into_any_element(),
        ))
        .child(card(
          t!("loss.badge").to_string(),
          totals.lost,
          palette.hot,
          div()
            .children(mission_icon(MissionIcon::StatLosses, 32.0, palette))
            .into_any_element(),
        )),
    )
    .child(
      stat_panel(palette)
        .min_h(px(56.0))
        .items_center()
        .justify_between()
        .child(stat_icon(
          MissionIcon::StatWinRate,
          StatEmoji::Rate,
          32.0,
          palette,
        ))
        .child(stat_value(rate, palette.accent)),
    )
    .child(
      div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .children(Level::ALL.into_iter().map(|level| {
          let icon = match level {
            Level::Easy => MissionIcon::Training,
            Level::Medium => MissionIcon::Patrol,
            Level::Hard => MissionIcon::Night,
            Level::Extreme => MissionIcon::LastLine,
          };
          let stripe = match level {
            Level::Easy => palette.cold,
            Level::Medium => palette.accent,
            Level::Hard => palette.warm,
            Level::Extreme => palette.hot,
          };
          record(level.stat_key(), level.label(), icon, stripe)
        }))
        .children(
          (app.stats.totals(Some(CUSTOM_KEY)).completed() > 0).then(|| {
            record(
              CUSTOM_KEY,
              t!("level.custom").to_string(),
              MissionIcon::Training,
              palette.accent,
            )
          }),
        ),
    )
    .child(
      div()
        .font_family("Neboshchyt Pixel")
        .text_size(px(23.0))
        .child(t!("achievements.title").to_string()),
    )
    .child(crate::achievements::grid(&app.achievements, palette))
}

fn stat_panel(palette: GuiPalette) -> gpui::Div {
  div()
    .flex()
    .p(px(10.0))
    .rounded(px(14.0))
    .border_1()
    .border_color(rgba(border_strong(palette.muted)))
    .bg(rgb(palette.surface))
    .text_color(rgb(palette.foreground))
}

fn stat_value(value: String, color: u32) -> gpui::Div {
  div()
    .font_family("Neboshchyt Pixel")
    .text_size(px(28.0))
    .line_height(px(34.0))
    .text_color(rgb(color))
    .child(value)
}

fn stat_icon(icon: MissionIcon, fallback: StatEmoji, size: f32, palette: GuiPalette) -> gpui::Img {
  mission_icon(icon, size, palette).unwrap_or_else(|| stat_emoji(fallback, size))
}
