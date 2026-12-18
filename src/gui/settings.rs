use gpui_kit::prelude::FluentBuilder;

use super::*;

impl GuessGameSonarApp {
  pub(super) fn render_settings(&self, palette: GuiPalette, cx: &mut Context<Self>) -> AnyElement {
    let option_style = |label: String, selected: bool, theme: Option<ThemePref>| {
      div()
        .cursor_pointer()
        .flex()
        .items_center()
        .gap(px(8.0))
        .px(px(14.0))
        .py(px(8.0))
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
            .w(px(136.0))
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
            .id("lang-follow")
            .on_click(cx.listener(|this, _, _, cx| this.set_language(None, cx))),
          )
          .child(
            option_style(
              t!("settings.english").to_string(),
              self.app.settings.language == Some(Lang::En),
              None,
            )
            .id("lang-en")
            .on_click(cx.listener(|this, _, _, cx| this.set_language(Some(Lang::En), cx))),
          )
          .child(
            option_style(
              t!("settings.ukrainian").to_string(),
              self.app.settings.language == Some(Lang::Uk),
              None,
            )
            .id("lang-uk")
            .on_click(cx.listener(|this, _, _, cx| this.set_language(Some(Lang::Uk), cx))),
          )
          .child(
            option_style(
              t!("settings.french").to_string(),
              self.app.settings.language == Some(Lang::Fr),
              None,
            )
            .id("lang-fr")
            .on_click(cx.listener(|this, _, _, cx| this.set_language(Some(Lang::Fr), cx))),
          )
          .child(
            option_style(
              t!("settings.spanish").to_string(),
              self.app.settings.language == Some(Lang::Es),
              None,
            )
            .id("lang-es")
            .on_click(cx.listener(|this, _, _, cx| this.set_language(Some(Lang::Es), cx))),
          ),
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
              .id("theme-follow")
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
              .id("theme-dark")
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
              .id("theme-light")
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
              .id("theme-magma")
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
              .id("theme-solstice")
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
              .id("theme-voltaic")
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
              .id("theme-cypress")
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
              .id("theme-blossom")
              .on_click(cx.listener(|this, _, window, cx| {
                this.set_theme(Some(ThemePref::Blossom), window, cx)
              })),
            ),
        );

    let back = div()
      .id("settings-back")
      .cursor_pointer()
      .px(px(16.0))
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
      .on_click(cx.listener(|this, _, window, cx| {
        this.close_settings(window, cx);
      }));

    div()
      .id("settings-scroll")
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
          .gap(px(14.0))
          .child(
            div()
              .flex()
              .items_center()
              .justify_between()
              .gap(px(8.0))
              .child(
                div()
                  .font_family(MONO_FONT)
                  .text_lg()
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
  ) -> AnyElement {
    type StepperAction = Box<dyn Fn(&mut GuessGameSonarApp, &mut Context<GuessGameSonarApp>)>;
    let stepper = |id_dec: &'static str,
                   id_inc: &'static str,
                   label: String,
                   val: String,
                   on_dec: StepperAction,
                   on_inc: StepperAction| {
      div()
        .flex()
        .justify_between()
        .items_center()
        .py(px(10.0))
        .border_t_1()
        .border_color(rgba(border_subtle(palette.muted)))
        .font_family(MONO_FONT)
        .text_xs()
        .child(div().text_color(rgb(palette.muted)).child(label))
        .child(
          div()
            .flex()
            .items_center()
            .gap(px(10.0))
            .child(
              div()
                .id(id_dec)
                .cursor_pointer()
                .px(px(10.0))
                .py(px(4.0))
                .rounded(px(6.0))
                .bg(rgb(palette.background))
                .text_color(rgb(palette.foreground))
                .child("-")
                .on_click(cx.listener(move |this, _, _, cx| {
                  on_dec(this, cx);
                })),
            )
            .child(
              div()
                .min_w(px(56.0))
                .flex()
                .justify_center()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(palette.accent))
                .child(val),
            )
            .child(
              div()
                .id(id_inc)
                .cursor_pointer()
                .px(px(10.0))
                .py(px(4.0))
                .rounded(px(6.0))
                .bg(rgb(palette.background))
                .text_color(rgb(palette.foreground))
                .child("+")
                .on_click(cx.listener(move |this, _, _, cx| {
                  on_inc(this, cx);
                })),
            ),
        )
    };

    let tries_label = max_attempts
      .map(|a| a.to_string())
      .unwrap_or_else(|| t!("common.unlimited").to_string());

    let back = div()
      .id("custom-back")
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
    let start = div()
      .id("custom-start")
      .cursor_pointer()
      .px(px(16.0))
      .py(px(8.0))
      .rounded(px(8.0))
      .bg(rgb(palette.accent))
      .font_family(MONO_FONT)
      .text_xs()
      .font_weight(FontWeight::BOLD)
      .text_color(rgb(palette.background))
      .child(t!("custom.start").to_string())
      .on_click(cx.listener(move |this, _, window, cx| {
        this.start_custom_game(min, max, max_attempts, window, cx);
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
          .child(stepper(
            "min-dec",
            "min-inc",
            t!("custom.min").to_string(),
            min.to_string(),
            Box::new(|this, cx| {
              if let Screen::CustomSetup { min, max, .. } = &mut this.app.screen {
                *min = step_min(*min, *max, Step::Down);
                cx.notify();
              }
            }),
            Box::new(|this, cx| {
              if let Screen::CustomSetup { min, max, .. } = &mut this.app.screen {
                *min = step_min(*min, *max, Step::Up);
                cx.notify();
              }
            }),
          ))
          .child(stepper(
            "max-dec",
            "max-inc",
            t!("custom.max").to_string(),
            max.to_string(),
            Box::new(|this, cx| {
              if let Screen::CustomSetup { min, max, .. } = &mut this.app.screen {
                *max = step_max(*min, *max, Step::Down);
                cx.notify();
              }
            }),
            Box::new(|this, cx| {
              if let Screen::CustomSetup { min, max, .. } = &mut this.app.screen {
                *max = step_max(*min, *max, Step::Up);
                cx.notify();
              }
            }),
          ))
          .child(stepper(
            "tries-dec",
            "tries-inc",
            t!("custom.tries").to_string(),
            tries_label,
            Box::new(|this, cx| {
              if let Screen::CustomSetup { max_attempts, .. } = &mut this.app.screen {
                *max_attempts = step_attempts(*max_attempts, Step::Down);
                cx.notify();
              }
            }),
            Box::new(|this, cx| {
              if let Screen::CustomSetup { max_attempts, .. } = &mut this.app.screen {
                *max_attempts = step_attempts(*max_attempts, Step::Up);
                cx.notify();
              }
            }),
          )),
      )
      .into_any_element()
  }
}
