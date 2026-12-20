use gpui_kit::component::{
  FocusableExt, IndexPath, Sizable, Size,
  button::{Button, ButtonVariants},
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

impl GuessGameSonarApp {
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

  pub(super) fn render_settings(&self, palette: GuiPalette, cx: &mut Context<Self>) -> AnyElement {
    let section_label = |label: String| {
      div()
        .font_family(MONO_FONT)
        .text_xs()
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(palette.foreground))
        .child(label)
    };
    let control_height = 32.0;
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
          .max_w(px(180.0))
          .h(px(control_height))
          .child(
            Select::new(&self.language_picker)
              .id("language-picker")
              .accessibility_label(language_label)
              .with_size(Size::Medium)
              .focus_ring(false)
              .h(px(control_height))
              .text_sm()
              .rounded(px(8.0))
              .text_color(rgb(palette.foreground))
              .bg(rgb(palette.surface))
              .border_color(rgba(border_subtle(palette.muted))),
          ),
      );

    let theme_tile = |(theme, key): (ThemePref, &str)| {
      let selected = self.app.settings.theme.unwrap_or_default() == theme;
      div()
        .id(key.to_owned())
        .cursor_pointer()
        .flex()
        .flex_col()
        .flex_1()
        .min_w(px(0.0))
        .max_w(px(THEME_PREVIEW_MAX_WIDTH))
        .gap(px(6.0))
        .on_click(cx.listener(move |this, _, _, cx| this.set_theme(theme, cx)))
        .child(
          div()
            .flex()
            .items_center()
            .min_h(px(36.0))
            .gap(px(6.0))
            .child(theme_radio(selected, palette))
            .child(
              div()
                .min_w(px(0.0))
                .font_family(MONO_FONT)
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(if selected {
                  palette.foreground
                } else {
                  palette.muted
                }))
                .child(t!(key).to_string()),
            ),
        )
        .child(
          div()
            .relative()
            .w_full()
            .aspect_ratio(THEME_PREVIEW_RATIO)
            .rounded(px(8.0))
            .overflow_hidden()
            .border_1()
            .border_color(if selected {
              rgb(palette.accent)
            } else {
              rgba(border_subtle(palette.muted))
            })
            .child(theme_preview(theme)),
        )
    };
    let selected_index = APPEARANCE_OPTIONS
      .iter()
      .position(|(appearance, _)| *appearance == self.app.settings.appearance)
      .unwrap_or(0);
    let indicator = div()
      .absolute()
      .top(px(1.0))
      .w(px(57.0))
      .h(px(control_height - 4.0))
      .rounded(px(6.0))
      .border_1()
      .border_color(rgba(with_alpha(palette.foreground, 0x30)))
      .bg(rgba(with_alpha(palette.foreground, 0x20)));
    let indicator = if cx.reduce_motion() {
      indicator
        .left(px(1.0 + selected_index as f32 * 59.0))
        .into_any_element()
    } else {
      indicator
        .with_spring(
          "appearance-indicator",
          gpui::SpringAnimation::new(gpui::SpringConfig::new(320.0, 34.0, 1.0))
            .to(1.0 + selected_index as f32 * 59.0),
          |indicator, left| indicator.left(px(left)),
        )
        .into_any_element()
    };
    let appearance_switcher = div()
      .relative()
      .flex()
      .items_center()
      .gap(px(2.0))
      .p(px(1.0))
      .rounded(px(8.0))
      .border_1()
      .border_color(rgba(border_subtle(palette.muted)))
      .bg(rgb(palette.surface))
      .child(indicator)
      .children(
        APPEARANCE_OPTIONS
          .iter()
          .enumerate()
          .map(|(index, (appearance, key))| {
            let appearance = *appearance;
            let key = *key;
            let selected = selected_index == index;
            Button::new(key)
              .ghost()
              .toggled(selected)
              .label(t!(key).to_string())
              .h(px(control_height - 4.0))
              .w(px(57.0))
              .px(px(4.0))
              .rounded(px(6.0))
              .border_1()
              .border_color(rgba(0))
              .bg(rgba(0))
              .text_xs()
              .font_weight(FontWeight::SEMIBOLD)
              .text_color(rgb(if selected {
                palette.foreground
              } else {
                palette.muted
              }))
              .on_click(
                cx.listener(move |this, _, window, cx| this.set_appearance(appearance, window, cx)),
              )
          }),
      );
    let theme_grid = div()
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
          .child(appearance_switcher),
      )
      .children(THEME_OPTIONS.chunks(2).map(|row| {
        div()
          .flex()
          .gap(px(8.0))
          .children(row.iter().copied().map(theme_tile))
      }));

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
          .flex()
          .flex_col()
          .flex_none()
          .gap(px(14.0))
          .child(
            div()
              .font_family(MONO_FONT)
              .text_lg()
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
          .flex()
          .flex_col()
          .flex_none()
          .gap(px(12.0))
          .child(
            div()
              .font_family(MONO_FONT)
              .text_lg()
              .font_weight(FontWeight::BOLD)
              .text_color(rgb(palette.accent))
              .child(t!("custom.title").to_string()),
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
          ))
          .child(
            div()
              .flex()
              .flex_wrap()
              .gap(px(8.0))
              .child(start)
              .child(back),
          ),
      )
      .into_any_element()
  }
}
