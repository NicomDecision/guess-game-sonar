use super::*;

impl MobileGuessGameSonar {
  pub(super) fn render_settings(
    &self,
    palette: GuiPalette,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    let option_style = |label: String, selected: bool| {
      div()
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
        .child(label)
    };
    let section_label = |label: String| {
      div()
        .font_family(MONO_FONT)
        .text_xs()
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(palette.muted))
        .child(label)
    };

    let language_row = div()
      .w_full()
      .flex()
      .flex_col()
      .gap(px(6.0))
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
            )
            .id("m-lang-follow")
            .on_click(cx.listener(|this, _, _, cx| this.set_language(None, cx))),
          )
          .child(
            option_style(
              t!("settings.english").to_string(),
              self.app.settings.language == Some(Lang::En),
            )
            .id("m-lang-en")
            .on_click(cx.listener(|this, _, _, cx| this.set_language(Some(Lang::En), cx))),
          )
          .child(
            option_style(
              t!("settings.ukrainian").to_string(),
              self.app.settings.language == Some(Lang::Uk),
            )
            .id("m-lang-uk")
            .on_click(cx.listener(|this, _, _, cx| this.set_language(Some(Lang::Uk), cx))),
          )
          .child(
            option_style(
              t!("settings.french").to_string(),
              self.app.settings.language == Some(Lang::Fr),
            )
            .id("m-lang-fr")
            .on_click(cx.listener(|this, _, _, cx| this.set_language(Some(Lang::Fr), cx))),
          )
          .child(
            option_style(
              t!("settings.spanish").to_string(),
              self.app.settings.language == Some(Lang::Es),
            )
            .id("m-lang-es")
            .on_click(cx.listener(|this, _, _, cx| this.set_language(Some(Lang::Es), cx))),
          ),
      );

    let theme_row =
      div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(section_label(t!("settings.theme").to_string()))
        .child(
          div()
            .flex()
            .flex_wrap()
            .gap(px(8.0))
            .child(
              option_style(
                t!("settings.follow_system").to_string(),
                self.app.settings.theme.is_none(),
              )
              .id("m-theme-follow")
              .on_click(cx.listener(|this, _, window, cx| this.set_theme(None, window, cx))),
            )
            .child(
              option_style(
                t!("settings.theme_dark").to_string(),
                self.app.settings.theme == Some(ThemePref::Abyss),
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
              )
              .id("m-theme-blossom")
              .on_click(cx.listener(|this, _, window, cx| {
                this.set_theme(Some(ThemePref::Blossom), window, cx)
              })),
            ),
        );

    let back = div()
      .id("m-settings-back")
      .px(px(14.0))
      .py(px(8.0))
      .rounded(px(8.0))
      .bg(rgb(palette.accent))
      .font_family(MONO_FONT)
      .text_xs()
      .font_weight(FontWeight::BOLD)
      .text_color(rgb(palette.background))
      .child(t!("common.back").to_string())
      .on_click(cx.listener(|this, _, _, cx| this.close_settings(cx)));

    div()
      .flex_1()
      .w_full()
      .flex()
      .items_center()
      .justify_center()
      .px(px(16.0))
      .child(
        div()
          .w_full()
          .max_w(px(340.0))
          .flex()
          .flex_col()
          .gap(px(12.0))
          .child(
            div()
              .font_family(MONO_FONT)
              .text_base()
              .font_weight(FontWeight::BOLD)
              .text_color(rgb(palette.accent))
              .child(t!("settings.title").to_string()),
          )
          .child(language_row)
          .child(theme_row)
          .child(div().flex().child(back)),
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

    div()
      .flex_1()
      .w_full()
      .flex()
      .items_center()
      .justify_center()
      .px(px(16.0))
      .child(
        div()
          .w_full()
          .max_w(px(340.0))
          .flex()
          .flex_col()
          .gap(px(10.0))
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
              .justify_between()
              .items_center()
              .px(px(12.0))
              .py(px(8.0))
              .rounded(px(8.0))
              .bg(rgb(palette.surface))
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
                        if let Screen::CustomSetup { min, .. } = &mut this.app.screen {
                          *min = min.saturating_sub(5).max(1);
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
                          *min = (*min + 5).min(max.saturating_sub(1));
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
              .px(px(12.0))
              .py(px(8.0))
              .rounded(px(8.0))
              .bg(rgb(palette.surface))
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
                          *max = max.saturating_sub(10).max(min.saturating_add(1));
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
                        if let Screen::CustomSetup { max, .. } = &mut this.app.screen {
                          *max = (*max + 10).min(250);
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
              .px(px(12.0))
              .py(px(8.0))
              .rounded(px(8.0))
              .bg(rgb(palette.surface))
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
                          *max_attempts = match *max_attempts {
                            Some(n) if n > 1 => Some(n - 1),
                            Some(_) => None,
                            None => Some(20),
                          };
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
                          *max_attempts = match *max_attempts {
                            Some(n) => Some((n + 1).min(50)),
                            None => Some(1),
                          };
                          cx.notify();
                        }
                      })),
                  ),
              ),
          )
          .child(
            div()
              .flex()
              .gap(px(10.0))
              .mt(px(6.0))
              .child(
                div()
                  .id("m-custom-start")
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
                  })),
              )
              .child(
                div()
                  .id("m-custom-back")
                  .px(px(14.0))
                  .py(px(8.0))
                  .rounded(px(8.0))
                  .bg(rgb(palette.surface))
                  .border_1()
                  .border_color(rgba(border_subtle(palette.muted)))
                  .font_family(MONO_FONT)
                  .text_xs()
                  .text_color(rgb(palette.muted))
                  .child(t!("common.back").to_string())
                  .on_click(cx.listener(|this, _, _, cx| {
                    this.app.screen = Screen::Menu { selected: 0 };
                    cx.notify();
                  })),
              ),
          ),
      )
      .into_any_element()
  }
}
