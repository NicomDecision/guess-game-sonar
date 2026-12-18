use super::*;

impl GuessGameSonarApp {
  pub(super) fn render_stats(&self, palette: GuiPalette, cx: &mut Context<Self>) -> AnyElement {
    let mut entries: Vec<(String, String)> = Level::ALL
      .iter()
      .map(|level| (level.stat_key().to_string(), level.label()))
      .collect();
    entries.push((CUSTOM_KEY.to_string(), t!("level.custom").to_string()));

    let mut rows = Vec::new();
    for (name, label) in &entries {
      let s = self
        .app
        .stats
        .by_level
        .get(name)
        .cloned()
        .unwrap_or_default();
      let untouched = s.games_played == 0;
      let label_color = if untouched {
        palette.muted
      } else {
        palette.accent
      };
      let value_color = if untouched {
        palette.muted
      } else {
        palette.foreground
      };

      let value: AnyElement = if untouched {
        div()
          .text_color(rgb(value_color))
          .child("—")
          .into_any_element()
      } else {
        let token = |kind: StatEmoji, text: String| {
          div()
            .flex()
            .items_center()
            .gap(px(3.0))
            .child(stat_emoji(kind, 14.0))
            .child(text)
        };
        let best = s
          .best_attempts
          .map(|b| b.to_string())
          .unwrap_or_else(|| "—".to_string());
        div()
          .flex()
          .items_center()
          .gap(px(6.0))
          .text_color(rgb(value_color))
          .child(token(StatEmoji::Wins, s.games_won.to_string()))
          .child(token(StatEmoji::Played, s.games_played.to_string()))
          .child("·")
          .child(token(StatEmoji::Rate, format!("{}%", s.win_rate_pct())))
          .child("·")
          .child(token(StatEmoji::Best, best))
          .into_any_element()
      };

      rows.push(
        div()
          .w_full()
          .flex()
          .justify_between()
          .flex_wrap()
          .items_center()
          .gap(px(8.0))
          .py(px(10.0))
          .border_t_1()
          .border_color(rgba(border_subtle(palette.muted)))
          .font_family(MONO_FONT)
          .text_xs()
          .child(
            div()
              .font_weight(FontWeight::BOLD)
              .text_color(rgb(label_color))
              .child(label.clone()),
          )
          .child(value),
      );
    }

    let back = div()
      .id("stats-back")
      .cursor_pointer()
      .px(px(16.0))
      .py(px(8.0))
      .rounded(px(8.0))
      .bg(rgb(palette.surface))
      .border_1()
      .border_color(rgba(border_subtle(palette.muted)))
      .font_family(MONO_FONT)
      .text_xs()
      .font_weight(FontWeight::BOLD)
      .text_color(rgb(palette.foreground))
      .child(t!("common.back").to_string())
      .on_click(cx.listener(|this, _, window, cx| {
        this.show_menu(window, cx);
      }));
    let reset = div()
      .id("stats-reset")
      .size(px(36.0))
      .flex_none()
      .flex()
      .items_center()
      .justify_center()
      .rounded(px(8.0))
      .bg(rgb(palette.surface))
      .border_1()
      .border_color(rgba(border_subtle(palette.muted)))
      .text_lg()
      .text_color(rgb(palette.foreground))
      .cursor_pointer()
      .child("↺")
      .tooltip(|window, cx| {
        gpui_kit::component::tooltip::Tooltip::new(t!("stats.reset").to_string()).build(window, cx)
      })
      .on_click(cx.listener(|this, _, _, cx| {
        this.confirm_stats_reset = true;
        cx.notify();
      }));

    div()
      .id("stats-scroll")
      .size_full()
      .min_h(px(0.0))
      .overflow_y_scroll()
      .flex()
      .flex_col()
      .items_center()
      .py(px(16.0))
      .px(px(20.0))
      .child(
        div()
          .w_full()
          .max_w(px(480.0))
          .flex()
          .flex_col()
          .flex_none()
          .gap(px(12.0))
          .child(
            div()
              .flex()
              .flex_wrap()
              .items_center()
              .justify_between()
              .gap(px(8.0))
              .child(
                div()
                  .font_family(MONO_FONT)
                  .text_lg()
                  .font_weight(FontWeight::BOLD)
                  .text_color(rgb(palette.accent))
                  .child(t!("stats.title").to_string()),
              )
              .child(
                div()
                  .flex()
                  .items_center()
                  .gap(px(8.0))
                  .child(reset)
                  .child(back),
              ),
          )
          .child(
            div()
              .flex()
              .flex_wrap()
              .gap(px(12.0))
              .font_family(MONO_FONT)
              .text_xs()
              .text_color(rgb(palette.foreground))
              .child(
                t!(
                  "stats.current_streak",
                  count = self.app.stats.current_streak
                )
                .to_string(),
              )
              .child("·")
              .child(t!("stats.best_streak", count = self.app.stats.best_streak).to_string()),
          )
          .child(div().flex().flex_col().children(rows)),
      )
      .into_any_element()
  }
}
