use super::*;

impl GuessGameSonarApp {
  pub(super) fn render_menu(
    &self,
    palette: GuiPalette,
    selected: usize,
    cx: &mut Context<Self>,
    fade: ScreenFade,
  ) -> AnyElement {
    let sweep_angle = (self.app.tick as f32 * 0.025) % std::f32::consts::TAU;
    let stroke_color: Hsla = rgba(with_alpha(palette.accent, 0x38)).into();
    let sweep_color: Hsla = rgba(with_alpha(palette.accent, 0x24)).into();

    let radar_bg = canvas(
      |_, _, _| {},
      move |bounds, _, window, _| {
        let cx = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
        let cy = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
        let max_r = f32::from(bounds.size.width).min(f32::from(bounds.size.height)) * 0.46;
        if max_r <= 0.0 {
          return;
        }

        for scale in [0.35_f32, 0.68, 1.0] {
          paint_circle_stroke(window, cx, cy, max_r * scale, 1.0, stroke_color);
        }

        let mut cross = PathBuilder::stroke(px(1.0));
        cross.move_to(point(bounds.origin.x, px(cy)));
        cross.line_to(point(bounds.origin.x + bounds.size.width, px(cy)));
        cross.move_to(point(px(cx), bounds.origin.y));
        cross.line_to(point(px(cx), bounds.origin.y + bounds.size.height));
        if let Ok(path) = cross.build() {
          window.paint_path(path, stroke_color);
        }

        paint_radar_sweep(window, cx, cy, max_r, sweep_angle, sweep_color);
      },
    )
    .size_full()
    .absolute()
    .top_0()
    .left_0();

    // While morphing, the transition overlay owns the radar, so the steady
    // canvas is skipped to avoid drawing it twice.
    let radar = matches!(fade, ScreenFade::None).then(|| radar_bg.into_any_element());

    let mut cards = div().w_full().flex().flex_col().gap(px(11.0));
    for (index, &level) in Level::ALL.iter().enumerate() {
      let badge = level.difficulty_meta();
      let is_selected = index == selected;
      let extreme = matches!(level, Level::Extreme);

      cards = cards.child(
        div()
          .id(("diff-card", index))
          .w_full()
          .px(px(18.0))
          .py(px(14.0))
          .rounded(px(16.0))
          .border_1()
          .border_color(if extreme {
            rgb(palette.hot)
          } else if is_selected {
            rgb(palette.accent)
          } else {
            rgba(border_strong(palette.accent))
          })
          .bg(if extreme {
            rgba(with_alpha(palette.hot, 0x1C))
          } else if is_selected {
            rgba(accent_soft(palette.accent))
          } else {
            rgb(palette.surface_elevated)
          })
          .cursor_pointer()
          .hover(|s| {
            if extreme {
              s.border_color(rgb(palette.hot))
                .bg(rgba(with_alpha(palette.hot, 0x2A)))
            } else {
              s.border_color(rgb(palette.accent))
                .bg(rgba(accent_soft(palette.accent)))
            }
          })
          .flex()
          .flex_col()
          .gap(px(4.0))
          .child(
            div()
              .flex()
              .items_center()
              .justify_between()
              .child(
                div()
                  .font_family(MONO_FONT)
                  .text_base()
                  .font_weight(FontWeight::BOLD)
                  .text_color(rgb(palette.foreground))
                  .child(level.label()),
              )
              .child(
                div()
                  .px(px(10.0))
                  .py(px(2.0))
                  .rounded_full()
                  .bg(rgba(accent_soft(palette.accent)))
                  .font_family(MONO_FONT)
                  .font_weight(FontWeight::BOLD)
                  .text_xs()
                  .text_color(rgb(if extreme { palette.hot } else { palette.accent }))
                  .child(badge),
              ),
          )
          .on_click(cx.listener(move |this, _, window, cx| {
            this.start_game(level, window, cx);
          })),
      );
    }

    let content = div()
      .relative()
      .w_full()
      .max_w(px(420.0))
      .flex()
      .flex_col()
      .items_center()
      .child(
        div()
          .font_family(MONO_FONT)
          .font_weight(FontWeight::EXTRA_BOLD)
          .text_size(px(44.0))
          .line_height(px(44.0))
          .text_color(rgb(palette.foreground))
          .child(t!("menu.wordmark_top").to_string()),
      )
      .child(
        div()
          .font_family(MONO_FONT)
          .font_weight(FontWeight::EXTRA_BOLD)
          .text_size(px(44.0))
          .line_height(px(44.0))
          .text_color(rgb(palette.accent))
          .mb(px(10.0))
          .child(t!("menu.wordmark_bottom").to_string()),
      )
      .child(
        div()
          .font_family(MONO_FONT)
          .text_xs()
          .text_color(rgb(palette.muted))
          .mb(px(22.0))
          .child(t!("menu.tagline").to_string()),
      )
      .child(
        div()
          .font_family(MONO_FONT)
          .text_xs()
          .font_weight(FontWeight::BOLD)
          .text_color(rgb(palette.accent))
          .mb(px(14.0))
          .child(t!("menu.select_difficulty").to_string()),
      )
      .child(cards)
      .child(
        div()
          .flex()
          .gap(px(12.0))
          .mt(px(14.0))
          .child(
            div()
              .id("menu-custom")
              .cursor_pointer()
              .px(px(16.0))
              .py(px(8.0))
              .rounded(px(8.0))
              .bg(rgb(palette.surface))
              .border_1()
              .border_color(rgba(border_subtle(palette.muted)))
              .hover(|s| s.border_color(rgb(palette.accent)))
              .font_family(MONO_FONT)
              .text_xs()
              .font_weight(FontWeight::BOLD)
              .text_color(rgb(palette.accent))
              .child(t!("menu.custom").to_string())
              .on_click(cx.listener(|this, _, _, cx| {
                this.app.screen = Screen::CustomSetup {
                  min: CUSTOM_DEFAULT_MIN,
                  max: CUSTOM_DEFAULT_MAX,
                  max_attempts: CUSTOM_DEFAULT_ATTEMPTS,
                };
                cx.notify();
              })),
          )
          .child(
            div()
              .id("menu-stats")
              .cursor_pointer()
              .px(px(16.0))
              .py(px(8.0))
              .rounded(px(8.0))
              .bg(rgb(palette.surface))
              .border_1()
              .border_color(rgba(border_subtle(palette.muted)))
              .hover(|s| s.border_color(rgb(palette.accent)))
              .font_family(MONO_FONT)
              .text_xs()
              .font_weight(FontWeight::BOLD)
              .text_color(rgb(palette.foreground))
              .child(t!("menu.stats", count = self.app.stats.current_streak).to_string())
              .on_click(cx.listener(|this, _, window, cx| {
                this.begin_transition(Screen::Stats, window, cx);
              })),
          ),
      );

    let content = match fade {
      ScreenFade::None => content.into_any_element(),
      ScreenFade::Out => content
        .with_animation("menu-content-out", content_out_anim(), |el, d| {
          el.opacity(1.0 - d)
        })
        .into_any_element(),
      ScreenFade::In => content
        .with_animation("menu-content-in", content_in_anim(), |el, d| el.opacity(d))
        .into_any_element(),
    };

    div()
      .relative()
      .flex_1()
      .w_full()
      .overflow_hidden()
      .flex()
      .items_center()
      .justify_center()
      .px(px(20.0))
      .py(px(24.0))
      .children(radar)
      .child(content)
      .into_any_element()
  }
}
