use super::settings::{panel_column, panel_heading, panel_scroll};
use super::*;
use skyshield_components::controls::button::{BackButtonVariant, back_button};
use skyshield_components::gui_theme::{MissionIcon, mission_icon};

impl MobileSkyShield {
  pub(super) fn render_stats(
    &self,
    palette: GuiPalette,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    let totals = self.app.stats.totals(None);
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
    let back = back_button(
      "mobile-stats-back",
      t!("common.back").to_string(),
      palette,
      BackButtonVariant::Icon,
      cx,
    )
    .on_click(cx.listener(|this, _, _, cx| this.show_menu(cx)));
    let reset = div()
      .id("mobile-stats-reset")
      .size(px(44.0))
      .flex_none()
      .flex()
      .items_center()
      .justify_center()
      .rounded(px(12.0))
      .bg(rgb(palette.surface))
      .border_1()
      .border_color(rgb(palette.hot))
      .text_lg()
      .text_color(rgb(palette.hot))
      .cursor_pointer()
      .child("↺")
      .tooltip(|window, cx| {
        gpui_kit::component::tooltip::Tooltip::new(t!("stats.reset").to_string()).build(window, cx)
      })
      .on_click(cx.listener(|this, _, _, cx| {
        this.confirm_stats_reset = true;
        cx.notify();
      }));

    let record = |key, label, icon, stripe| {
      let best = self.app.stats.totals(Some(key)).best_hits;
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

    panel_scroll("stats-scroll")
      .child(
        panel_column()
          .child(
            div()
              .flex()
              .items_center()
              .gap(px(8.0))
              .child(
                panel_heading(palette, t!("stats.title").to_string(), back)
                  .flex_1()
                  .min_w(px(0.0)),
              )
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
                (self.app.stats.totals(Some(CUSTOM_KEY)).completed() > 0).then(|| {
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
          .child(super::achievements::grid(&self.app.achievements, palette)),
      )
      .into_any_element()
  }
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

#[cfg(all(test, feature = "test-support"))]
#[gpui::test]
fn stats_keep_two_summary_columns_at_narrow_width(cx: &mut gpui::TestAppContext) {
  use gpui::{VisualTestContext, size};
  use gpui_kit::component::theme::{Theme, ThemeMode};

  cx.update(|cx| {
    gpui_kit::init(cx);
    Theme::change(ThemeMode::Light, None, cx);
  });
  let window = cx.open_window(size(px(320.0), px(600.0)), |window, cx| {
    let app = AppState::with_paths(Screen::Stats, None, None);
    MobileSkyShield::with_app(app, window, cx)
  });
  VisualTestContext::from_window(*window, cx).update(|window, cx| {
    let _ = window.draw(cx);
    let scale = window.scale_factor();
    let mut cards: Vec<_> = window
      .painted_quads()
      .into_iter()
      .filter(|quad| {
        quad.border_widths.top.0 > 0.0
          && quad.bounds.size.height.0 >= 84.0 * scale
          && quad.bounds.size.width.0 < 160.0 * scale
      })
      .map(|quad| quad.bounds)
      .collect();
    cards.sort_by(|a, b| {
      a.top()
        .0
        .total_cmp(&b.top().0)
        .then(a.left().0.total_cmp(&b.left().0))
    });
    cards.dedup();
    let [first, second, third, fourth] = cards.as_slice() else {
      panic!("expected four summary cards: {cards:?}");
    };
    assert_eq!(first.top(), second.top());
    assert_eq!(third.top(), fourth.top());
    assert!(first.bottom() < third.top());
    assert_eq!(first.left(), third.left());
    assert_eq!(second.left(), fourth.left());
    assert!(fourth.right().0 <= 320.0 * scale);
  });
}
