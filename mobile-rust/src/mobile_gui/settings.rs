use super::*;

impl MobileGuessGameSonar {
  pub(super) fn render_settings(
    &self,
    palette: GuiPalette,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    let option_style = |label: String, selected: bool, theme: Option<ThemePref>| {
      div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .min_h(px(44.0))
        .px(px(12.0))
        .py(px(6.0))
        .rounded(px(8.0))
        .border_1()
        .border_color(if selected {
          rgb(palette.accent)
        } else {
          rgba(border_subtle(palette.muted))
        })
        .bg(if selected {
          rgba(accent_soft(palette.accent))
        } else {
          rgb(palette.surface)
        })
        .font_family(MONO_FONT)
        .text_xs()
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(if selected {
          palette.accent
        } else {
          palette.foreground
        }))
        .when_some(theme, |tile, theme| {
          let preview = GuiPalette::for_theme(Some(theme), true);
          tile
            .w(px(122.0))
            .flex_none()
            .flex_col()
            .items_stretch()
            .p(px(6.0))
            .child(
              div()
                .h(px(58.0))
                .rounded(px(5.0))
                .bg(rgb(preview.background))
                .flex()
                .items_center()
                .justify_center()
                .gap(px(8.0))
                .child(
                  div()
                    .size(px(36.0))
                    .rounded_full()
                    .border_1()
                    .border_color(rgb(preview.accent))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                      div()
                        .size(px(22.0))
                        .rounded_full()
                        .border_1()
                        .border_color(rgb(preview.accent))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(div().size(px(5.0)).rounded_full().bg(rgb(preview.accent))),
                    ),
                )
                .child(
                  div().flex().flex_col().gap(px(4.0)).children(
                    [preview.accent, preview.surface]
                      .map(|color| div().w(px(22.0)).h(px(8.0)).rounded(px(3.0)).bg(rgb(color))),
                  ),
                ),
            )
        })
        .child(
          div()
            .flex()
            .justify_between()
            .gap(px(4.0))
            .child(label)
            .child(
              div()
                .w(px(12.0))
                .flex_none()
                .child(if selected { "✓" } else { "" }),
            ),
        )
    };
    let section_label = |label: String| {
      div()
        .font_family(MONO_FONT)
        .text_xs()
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(palette.foreground))
        .child(label)
    };

    let language_row = div()
      .flex()
      .flex_col()
      .gap(px(8.0))
      .child(section_label(t!("settings.language").to_string()))
      .child(
        div()
          .flex()
          .flex_wrap()
          .gap(px(8.0))
          .child(
            option_style(
              t!("settings.follow_system").to_string(),
              self.app.settings.language.is_none(),
              None,
            )
            .id("m-lang-follow")
            .on_click(cx.listener(|this, _, _, cx| this.set_language(None, cx))),
          )
          .children(Lang::ALL.into_iter().map(|lang| {
            let (label, id) = language_option(lang);
            option_style(label, self.app.settings.language == Some(lang), None)
              .id(id)
              .on_click(cx.listener(move |this, _, _, cx| this.set_language(Some(lang), cx)))
          })),
      );

    let theme_row =
      div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .pt(px(12.0))
        .border_t_1()
        .border_color(rgba(border_subtle(palette.muted)))
        .child(
          div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(section_label(t!("settings.theme").to_string()))
            .child(
              option_style(
                t!("settings.follow_system").to_string(),
                self.app.settings.theme.is_none(),
                None,
              )
              .id("m-theme-follow")
              .on_click(cx.listener(|this, _, window, cx| this.set_theme(None, window, cx))),
            ),
        )
        .child(
          div()
            .flex()
            .flex_wrap()
            .gap(px(8.0))
            .child(
              option_style(
                t!("settings.theme_dark").to_string(),
                self.app.settings.theme == Some(ThemePref::Abyss),
                Some(ThemePref::Abyss),
              )
              .id("m-theme-dark")
              .on_click(
                cx.listener(|this, _, window, cx| {
                  this.set_theme(Some(ThemePref::Abyss), window, cx)
                }),
              ),
            )
            .child(
              option_style(
                t!("settings.theme_light").to_string(),
                self.app.settings.theme == Some(ThemePref::Arctic),
                Some(ThemePref::Arctic),
              )
              .id("m-theme-light")
              .on_click(cx.listener(|this, _, window, cx| {
                this.set_theme(Some(ThemePref::Arctic), window, cx)
              })),
            )
            .child(
              option_style(
                t!("settings.theme_magma").to_string(),
                self.app.settings.theme == Some(ThemePref::Magma),
                Some(ThemePref::Magma),
              )
              .id("m-theme-magma")
              .on_click(
                cx.listener(|this, _, window, cx| {
                  this.set_theme(Some(ThemePref::Magma), window, cx)
                }),
              ),
            )
            .child(
              option_style(
                t!("settings.theme_solstice").to_string(),
                self.app.settings.theme == Some(ThemePref::Solstice),
                Some(ThemePref::Solstice),
              )
              .id("m-theme-solstice")
              .on_click(cx.listener(|this, _, window, cx| {
                this.set_theme(Some(ThemePref::Solstice), window, cx)
              })),
            )
            .child(
              option_style(
                t!("settings.theme_voltaic").to_string(),
                self.app.settings.theme == Some(ThemePref::Voltaic),
                Some(ThemePref::Voltaic),
              )
              .id("m-theme-voltaic")
              .on_click(cx.listener(|this, _, window, cx| {
                this.set_theme(Some(ThemePref::Voltaic), window, cx)
              })),
            )
            .child(
              option_style(
                t!("settings.theme_cypress").to_string(),
                self.app.settings.theme == Some(ThemePref::Cypress),
                Some(ThemePref::Cypress),
              )
              .id("m-theme-cypress")
              .on_click(cx.listener(|this, _, window, cx| {
                this.set_theme(Some(ThemePref::Cypress), window, cx)
              })),
            )
            .child(
              option_style(
                t!("settings.theme_blossom").to_string(),
                self.app.settings.theme == Some(ThemePref::Blossom),
                Some(ThemePref::Blossom),
              )
              .id("m-theme-blossom")
              .on_click(cx.listener(|this, _, window, cx| {
                this.set_theme(Some(ThemePref::Blossom), window, cx)
              })),
            ),
        );

    let back = div()
      .id("m-settings-back")
      .min_h(px(44.0))
      .flex()
      .items_center()
      .px(px(14.0))
      .py(px(8.0))
      .rounded(px(8.0))
      .border_1()
      .border_color(rgba(border_subtle(palette.muted)))
      .bg(rgb(palette.surface))
      .font_family(MONO_FONT)
      .text_xs()
      .font_weight(FontWeight::BOLD)
      .text_color(rgb(palette.foreground))
      .child(t!("common.back").to_string())
      .on_click(cx.listener(|this, _, _, cx| this.close_settings(cx)));

    div()
      .id("settings-scroll")
      .size_full()
      .min_h(px(0.0))
      .overflow_y_scroll()
      .flex()
      .flex_col()
      .items_center()
      .py(px(16.0))
      .px(px(16.0))
      .child(
        div()
          .w_full()
          .max_w(px(340.0))
          .flex()
          .flex_col()
          .flex_none()
          .gap(px(12.0))
          .child(
            div()
              .flex()
              .items_center()
              .justify_between()
              .gap(px(8.0))
              .child(
                div()
                  .font_family(MONO_FONT)
                  .text_base()
                  .font_weight(FontWeight::BOLD)
                  .text_color(rgb(palette.accent))
                  .child(t!("settings.title").to_string()),
              )
              .child(back),
          )
          .child(language_row)
          .child(theme_row),
      )
      .into_any_element()
  }

  pub(super) fn render_custom_setup(
    &self,
    palette: GuiPalette,
    min: u8,
    max: u8,
    max_attempts: Option<usize>,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    let tries_label = max_attempts
      .map(|a| a.to_string())
      .unwrap_or_else(|| t!("common.unlimited").to_string());

    let back = div()
      .id("m-custom-back")
      .min_h(px(44.0))
      .flex()
      .items_center()
      .py(px(10.0))
      .border_t_1()
      .border_color(rgba(border_subtle(palette.muted)))
      .font_family(MONO_FONT)
      .text_xs()
      .font_weight(FontWeight::BOLD)
      .text_color(rgb(palette.foreground))
      .child(t!("common.back").to_string())
      .on_click(cx.listener(|this, _, _, cx| {
        this.app.screen = Screen::Menu { selected: 0 };
        cx.notify();
      }));
    let start = div()
      .id("m-custom-start")
      .min_h(px(44.0))
      .flex()
      .items_center()
      .px(px(14.0))
      .py(px(8.0))
      .rounded(px(8.0))
      .bg(rgb(palette.accent))
      .font_family(MONO_FONT)
      .text_xs()
      .font_weight(FontWeight::BOLD)
      .text_color(rgb(palette.background))
      .child(t!("custom.start_short").to_string())
      .on_click(cx.listener(move |this, _, _, cx| {
        this.start_custom_game(min, max, max_attempts, cx);
      }));

    div()
      .id("custom-scroll")
      .size_full()
      .min_h(px(0.0))
      .overflow_y_scroll()
      .flex()
      .flex_col()
      .items_center()
      .py(px(16.0))
      .px(px(16.0))
      .child(
        div()
          .w_full()
          .max_w(px(340.0))
          .flex()
          .flex_col()
          .flex_none()
          .gap(px(10.0))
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
                  .text_base()
                  .font_weight(FontWeight::BOLD)
                  .text_color(rgb(palette.accent))
                  .child(t!("custom.title").to_string()),
              )
              .child(
                div()
                  .flex()
                  .flex_wrap()
                  .gap(px(8.0))
                  .child(back)
                  .child(start),
              ),
          )
          .child(
            div()
              .flex()
              .justify_between()
              .items_center()
              .py(px(10.0))
              .border_t_1()
              .border_color(rgba(border_subtle(palette.muted)))
              .font_family(MONO_FONT)
              .text_xs()
              .child(format!("{}: {min}", t!("custom.min")))
              .child(
                div()
                  .flex()
                  .gap(px(8.0))
                  .child(
                    div()
                      .id("m-min-dec")
                      .px(px(10.0))
                      .py(px(4.0))
                      .bg(rgb(palette.background))
                      .rounded(px(6.0))
                      .child("-")
                      .on_click(cx.listener(|this, _, _, cx| {
                        if let Screen::CustomSetup { min, max, .. } = &mut this.app.screen {
                          *min = step_min(*min, *max, Step::Down);
                          cx.notify();
                        }
                      })),
                  )
                  .child(
                    div()
                      .id("m-min-inc")
                      .px(px(10.0))
                      .py(px(4.0))
                      .bg(rgb(palette.background))
                      .rounded(px(6.0))
                      .child("+")
                      .on_click(cx.listener(|this, _, _, cx| {
                        if let Screen::CustomSetup { min, max, .. } = &mut this.app.screen {
                          *min = step_min(*min, *max, Step::Up);
                          cx.notify();
                        }
                      })),
                  ),
              ),
          )
          .child(
            div()
              .flex()
              .justify_between()
              .items_center()
              .py(px(10.0))
              .border_t_1()
              .border_color(rgba(border_subtle(palette.muted)))
              .font_family(MONO_FONT)
              .text_xs()
              .child(format!("{}: {max}", t!("custom.max")))
              .child(
                div()
                  .flex()
                  .gap(px(8.0))
                  .child(
                    div()
                      .id("m-max-dec")
                      .px(px(10.0))
                      .py(px(4.0))
                      .bg(rgb(palette.background))
                      .rounded(px(6.0))
                      .child("-")
                      .on_click(cx.listener(|this, _, _, cx| {
                        if let Screen::CustomSetup { min, max, .. } = &mut this.app.screen {
                          *max = step_max(*min, *max, Step::Down);
                          cx.notify();
                        }
                      })),
                  )
                  .child(
                    div()
                      .id("m-max-inc")
                      .px(px(10.0))
                      .py(px(4.0))
                      .bg(rgb(palette.background))
                      .rounded(px(6.0))
                      .child("+")
                      .on_click(cx.listener(|this, _, _, cx| {
                        if let Screen::CustomSetup { min, max, .. } = &mut this.app.screen {
                          *max = step_max(*min, *max, Step::Up);
                          cx.notify();
                        }
                      })),
                  ),
              ),
          )
          .child(
            div()
              .flex()
              .justify_between()
              .items_center()
              .py(px(10.0))
              .border_t_1()
              .border_color(rgba(border_subtle(palette.muted)))
              .font_family(MONO_FONT)
              .text_xs()
              .child(format!("{}: {tries_label}", t!("custom.tries")))
              .child(
                div()
                  .flex()
                  .gap(px(8.0))
                  .child(
                    div()
                      .id("m-tries-dec")
                      .px(px(10.0))
                      .py(px(4.0))
                      .bg(rgb(palette.background))
                      .rounded(px(6.0))
                      .child("-")
                      .on_click(cx.listener(|this, _, _, cx| {
                        if let Screen::CustomSetup { max_attempts, .. } = &mut this.app.screen {
                          *max_attempts = step_attempts(*max_attempts, Step::Down);
                          cx.notify();
                        }
                      })),
                  )
                  .child(
                    div()
                      .id("m-tries-inc")
                      .px(px(10.0))
                      .py(px(4.0))
                      .bg(rgb(palette.background))
                      .rounded(px(6.0))
                      .child("+")
                      .on_click(cx.listener(|this, _, _, cx| {
                        if let Screen::CustomSetup { max_attempts, .. } = &mut this.app.screen {
                          *max_attempts = step_attempts(*max_attempts, Step::Up);
                          cx.notify();
                        }
                      })),
                  ),
              ),
          ),
      )
      .into_any_element()
  }
}

// Label and stable element id for one language, listed by `Lang::ALL`.
fn language_option(lang: Lang) -> (String, &'static str) {
  match lang {
    Lang::En => (t!("settings.english").to_string(), "m-lang-en"),
    Lang::Uk => (t!("settings.ukrainian").to_string(), "m-lang-uk"),
    Lang::Fr => (t!("settings.french").to_string(), "m-lang-fr"),
    Lang::Es => (t!("settings.spanish").to_string(), "m-lang-es"),
  }
}
