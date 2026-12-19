use gpui::{App, SharedString};
use gpui_kit::component::{
  FocusableExt, IndexPath, Sizable, Size,
  select::{Select, SelectEvent, SelectItem, SelectState},
};

use super::*;
use crate::i18n::{language_option_icon, language_option_label};

#[derive(Clone)]
pub(super) struct LanguageOption(Option<Lang>);

impl SelectItem for LanguageOption {
  type Value = Option<Lang>;

  fn value(&self) -> &Self::Value {
    &self.0
  }

  fn title(&self) -> SharedString {
    language_option_label(self.0).into()
  }

  fn display_title(&self) -> Option<gpui::AnyElement> {
    Some(self.label().into_any_element())
  }

  fn render(&self, _: &mut Window, _: &mut App) -> impl IntoElement {
    self.label()
  }
}

impl LanguageOption {
  fn label(&self) -> impl IntoElement {
    div()
      .flex()
      .items_center()
      .gap(px(6.0))
      .text_sm()
      .child(
        div()
          .flex_none()
          .w(px(24.0))
          .text_center()
          .child(language_option_icon(self.0)),
      )
      .child(div().min_w(px(0.0)).truncate().child(self.title()))
  }
}

pub(super) type LanguagePicker = SelectState<Vec<LanguageOption>>;

impl MobileGuessGameSonar {
  pub(super) fn language_picker(
    language: Option<Lang>,
    window: &mut Window,
    cx: &mut Context<Self>,
  ) -> Entity<LanguagePicker> {
    let options: Vec<_> = std::iter::once(None)
      .chain(Lang::ALL.map(Some))
      .map(LanguageOption)
      .collect();
    let selected = options
      .iter()
      .position(|option| option.0 == language)
      .map(IndexPath::new);
    let picker = cx.new(|cx| SelectState::new(options, selected, window, cx));
    cx.subscribe(&picker, |this, _, event, cx| {
      if let SelectEvent::Confirm(Some(language)) = event {
        this.set_language(*language, cx);
      }
    })
    .detach();
    picker
  }

  pub(super) fn render_settings(
    &self,
    palette: GuiPalette,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    let section_label = |label: String| {
      div()
        .font_family(MONO_FONT)
        .text_xs()
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(palette.foreground))
        .child(label)
    };
    let language_label = t!("settings.language").to_string();
    let language_row = div()
      .flex()
      .items_center()
      .justify_between()
      .gap(px(12.0))
      .child(section_label(language_label.clone()).flex_none())
      .child(
        div()
          .flex_1()
          .min_w(px(0.0))
          .max_w(px(256.0))
          .h(px(44.0))
          .child(
            Select::new(&self.language_picker)
              .id("m-language-picker")
              .accessibility_label(language_label)
              .with_size(Size::Large)
              .focus_ring(false)
              .h(px(44.0))
              .text_sm()
              .text_color(rgb(palette.foreground))
              .bg(rgb(palette.surface))
              .border_color(rgba(border_subtle(palette.muted))),
          ),
      );

    let preview_panel = |preview: GuiPalette| {
      div()
        .flex()
        .flex_1()
        .min_w(px(0.0))
        .items_center()
        .justify_center()
        .child(
          div()
            .size(px(26.0))
            .rounded_full()
            .border_1()
            .border_color(rgb(preview.accent))
            .flex()
            .items_center()
            .justify_center()
            .child(div().size(px(5.0)).rounded_full().bg(rgb(preview.accent))),
        )
    };
    let theme_tile = |(theme, key): (Option<ThemePref>, &str)| {
      let selected = self.app.settings.theme == theme;
      let preview_palette = GuiPalette::for_theme(theme, false);
      let preview = div()
        .relative()
        .flex()
        .h(px(52.0))
        .rounded(px(5.0))
        .overflow_hidden()
        .bg(rgb(preview_palette.background))
        .when(theme.is_none(), |preview| {
          preview.child(crate::gui_theme::system_preview_split())
        })
        .child(preview_panel(preview_palette))
        .when(theme.is_none(), |preview| {
          preview.child(preview_panel(GuiPalette::new(true)))
        });
      div()
        .id(key.to_owned())
        .flex()
        .flex_col()
        .flex_1()
        .min_w(px(0.0))
        .gap(px(6.0))
        .p(px(6.0))
        .rounded(px(8.0))
        .border_1()
        .border_color(if selected {
          rgb(palette.accent)
        } else {
          rgba(border_subtle(palette.muted))
        })
        .bg(rgb(palette.surface))
        .child(preview)
        .child(
          div()
            .flex()
            .items_start()
            .justify_between()
            .gap(px(2.0))
            .child(section_label(t!(key).to_string()).min_w(px(0.0)))
            .when(selected, |label| {
              label.child(
                div()
                  .flex_none()
                  .text_xs()
                  .text_color(rgb(palette.accent))
                  .child("✓"),
              )
            }),
        )
        .on_click(cx.listener(move |this, _, window, cx| this.set_theme(theme, window, cx)))
    };
    let theme_grid = div()
      .flex()
      .flex_col()
      .gap(px(8.0))
      .pt(px(12.0))
      .border_t_1()
      .border_color(rgba(border_subtle(palette.muted)))
      .child(section_label(t!("settings.theme").to_string()))
      .children(THEME_OPTIONS.chunks(3).map(|row| {
        div()
          .flex()
          .gap(px(8.0))
          .children(row.iter().copied().map(theme_tile))
      }));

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
          .flex()
          .flex_col()
          .flex_none()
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
          .child(theme_grid)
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
          .flex()
          .flex_col()
          .flex_none()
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
      .into_any_element()
  }
}
