use gpui::{App, Image, ImageFormat, ImageSource, RenderImage, SharedString, SvgRenderer, img};
use gpui_kit::component::{
  FocusableExt, IndexPath, Sizable, Size,
  button::{Button, ButtonVariants},
  select::{Select, SelectEvent, SelectItem, SelectState},
};
use std::sync::{Arc, OnceLock};

use super::*;
use crate::gui_theme::on_fill_color;
use crate::i18n::language_option_label;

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
          .flex()
          .justify_center()
          .child(img(ImageSource::Render(language_icon(self.0))).size(px(20.0))),
      )
      .child(div().min_w(px(0.0)).truncate().child(self.title()))
  }
}

fn language_icon(language: Option<Lang>) -> Arc<RenderImage> {
  // Mobile font stacks don't consistently render flag emoji or the globe.
  static ICONS: [OnceLock<Arc<RenderImage>>; 5] = [const { OnceLock::new() }; 5];
  let (index, shapes) = match language {
    None => (
      0,
      r##"<g fill="none" stroke="#3182CE" stroke-width="1.5"><circle cx="12" cy="12" r="9"/><ellipse cx="12" cy="12" rx="4" ry="9"/><path d="M3 12h18"/></g>"##,
    ),
    Some(Lang::En) => (
      1,
      r##"<clipPath id="flag"><path d="M0 4h24v16H0z"/></clipPath><g clip-path="url(#flag)"><path fill="#21468B" d="M0 4h24v16H0z"/><path stroke="white" stroke-width="3.4" d="m0 4 24 16m0-16L0 20"/><path stroke="#CE1126" stroke-width="1.2" d="m0 4 24 16m0-16L0 20"/><path stroke="white" stroke-width="6" d="M0 12h24M12 4v16"/><path stroke="#CE1126" stroke-width="3.5" d="M0 12h24M12 4v16"/></g>"##,
    ),
    Some(Lang::Uk) => (
      2,
      r##"<path fill="#0057B7" d="M0 4h24v8H0z"/><path fill="#FFD700" d="M0 12h24v8H0z"/>"##,
    ),
    Some(Lang::Fr) => (
      3,
      r##"<path fill="#002395" d="M0 4h8v16H0z"/><path fill="white" d="M8 4h8v16H8z"/><path fill="#ED2939" d="M16 4h8v16h-8z"/>"##,
    ),
    Some(Lang::Es) => (
      4,
      r##"<path fill="#AA151B" d="M0 4h24v16H0z"/><path fill="#F1BF00" d="M0 8h24v8H0z"/>"##,
    ),
  };
  ICONS[index]
    .get_or_init(|| {
      let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 24 24">{shapes}</svg>"#,
      );
      Image::from_bytes(ImageFormat::Svg, svg.into_bytes())
        .to_image_data(SvgRenderer::new(Arc::new(())))
        .expect("language icon must rasterize")
    })
    .clone()
}

#[cfg(test)]
#[test]
fn every_language_icon_rasterizes_to_visible_pixels() {
  for language in std::iter::once(None).chain(Lang::ALL.map(Some)) {
    let icon = language_icon(language);
    let pixels = icon.as_bytes(0).expect("icon frame");
    assert!(pixels.as_chunks::<4>().0.iter().any(|pixel| pixel[3] != 0));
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
    let control_height = MIN_TOUCH_SIZE + 4.0;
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
              .id("m-language-picker")
              .accessibility_label(language_label)
              .icon(mobile_icon(IconName::ChevronDown))
              .with_size(Size::Large)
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
        .flex()
        .flex_col()
        .flex_1()
        .min_w(px(0.0))
        .p(px(8.0))
        .rounded(px(8.0))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(if selected {
          rgb(palette.accent)
        } else {
          rgba(border_subtle(palette.muted))
        })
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
            .max_w(px(THEME_PREVIEW_MAX_WIDTH))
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
    // The indicator and buttons must use the same segment width.
    const SEGMENT_WIDTH: f32 = 72.0;
    const SEGMENT_GAP: f32 = 2.0;
    let selected_index = APPEARANCE_OPTIONS
      .iter()
      .position(|(appearance, _)| *appearance == self.app.settings.appearance)
      .unwrap_or(0);
    let indicator = div()
      .absolute()
      .top(px(1.0))
      .w(px(SEGMENT_WIDTH))
      .h(px(control_height - 4.0))
      .rounded(px(6.0))
      .border_1()
      .border_color(rgba(with_alpha(palette.foreground, 0x30)))
      .bg(rgba(with_alpha(palette.foreground, 0x20)));
    let indicator = if cx.reduce_motion() || self.app.settings.reduced_motion {
      indicator
        .left(px(
          1.0 + selected_index as f32 * (SEGMENT_WIDTH + SEGMENT_GAP),
        ))
        .into_any_element()
    } else {
      indicator
        .with_spring(
          "appearance-indicator",
          gpui::SpringAnimation::new(gpui::SpringConfig::new(320.0, 34.0, 1.0))
            .to(1.0 + selected_index as f32 * (SEGMENT_WIDTH + SEGMENT_GAP)),
          |indicator, left| indicator.left(px(left)),
        )
        .into_any_element()
    };
    let appearance_switcher = div()
      .relative()
      .flex()
      .items_center()
      .gap(px(SEGMENT_GAP))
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
              .w(px(SEGMENT_WIDTH))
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

    let back = back_button("m-settings-back", palette)
      .on_click(cx.listener(|this, _, _, cx| this.close_settings(cx)));

    div()
      .id("settings-scroll")
      .size_full()
      .min_h(px(0.0))
      .overflow_y_scroll()
      .flex()
      .flex_col()
      .items_center()
      .pt(px(16.0))
      .pb(px(16.0 + bottom_inset()))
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
              .pb(px(8.0))
              .border_b_1()
              .border_color(rgb(palette.accent))
              .child(t!("settings.title").to_string()),
          )
          .child(language_row)
          .child(theme_grid)
          .children(
            [
              ("settings.ambient_sound", self.app.settings.ambient_sound),
              ("settings.sound_effects", self.app.settings.audio_enabled),
              ("settings.reduced_motion", self.app.settings.reduced_motion),
            ]
            .into_iter()
            .map(|(key, enabled)| {
              let label = t!(key).to_string();
              Button::new(format!("m-{key}"))
                .outline()
                .h(px(MIN_TOUCH_SIZE))
                .accessibility_label(label.clone())
                .label(format!("{label}    {}", if enabled { "●" } else { "○" }))
                .on_click(cx.listener(move |this, _, _, cx| {
                  match key {
                    "settings.ambient_sound" => this.app.settings.ambient_sound = !enabled,
                    "settings.sound_effects" => this.app.settings.audio_enabled = !enabled,
                    _ => this.app.settings.reduced_motion = !enabled,
                  }
                  this.app.persist_settings();
                  this.app.sync_audio();
                  cx.notify();
                }))
            }),
          )
          .child(div().flex().child(back)),
      )
      .into_any_element()
  }

  pub(super) fn render_custom_setup(
    &self,
    palette: GuiPalette,
    config: MissionConfig,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    let back = back_button("m-custom-back", palette).on_click(cx.listener(|this, _, _, cx| {
      this.app.screen = Screen::Menu { selected: 0 };
      cx.notify();
    }));
    let start = touch_target()
      .id("m-custom-start")
      .px(px(14.0))
      .py(px(8.0))
      .rounded(px(8.0))
      .bg(rgb(palette.accent))
      .font_family(MONO_FONT)
      .text_xs()
      .font_weight(FontWeight::BOLD)
      .text_color(rgb(on_fill_color(palette.accent)))
      .child(t!("custom.start_short").to_string())
      .on_click(cx.listener(|this, _, _, cx| {
        this.start_custom_game(cx);
      }));

    let step_button = |id, symbol| {
      touch_target()
        .id(id)
        .bg(rgb(palette.surface))
        .rounded(px(8.0))
        .border_1()
        .border_color(rgba(border_strong(palette.accent)))
        .text_color(rgb(palette.foreground))
        .text_base()
        .font_weight(FontWeight::BOLD)
        .active(|style| style.bg(rgba(accent_soft(palette.accent))))
        .child(symbol)
    };
    let stepper = |label: String, value: String, down, up| {
      div()
        .flex()
        .justify_between()
        .items_center()
        .gap(px(8.0))
        .py(px(6.0))
        .border_t_1()
        .border_color(rgba(border_subtle(palette.muted)))
        .font_family(MONO_FONT)
        .text_xs()
        .child(div().min_w_0().text_color(rgb(palette.muted)).child(label))
        .child(
          div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.0))
            .p(px(4.0))
            .rounded(px(8.0))
            .bg(rgb(palette.surface))
            .border_1()
            .border_color(rgba(border_subtle(palette.muted)))
            .child(down)
            .child(
              div()
                .w(px(104.0))
                .text_center()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(palette.accent))
                .child(value),
            )
            .child(up),
        )
    };

    div()
      .id("custom-scroll")
      .size_full()
      .min_h(px(0.0))
      .overflow_y_scroll()
      .flex()
      .flex_col()
      .items_center()
      .pt(px(16.0))
      .pb(px(16.0 + bottom_inset()))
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
              .pb(px(8.0))
              .border_b_1()
              .border_color(rgb(palette.accent))
              .child(t!("custom.title").to_string()),
          )
          .children(
            CustomField::ALL
              .into_iter()
              .enumerate()
              .map(|(index, field)| {
                let down = step_button(("custom-step-down", index), "−").on_click(cx.listener(
                  move |this, _, _, cx| {
                    this.app.step_custom(field, Step::Down);
                    cx.notify();
                  },
                ));
                let up = step_button(("custom-step-up", index), "+").on_click(cx.listener(
                  move |this, _, _, cx| {
                    this.app.step_custom(field, Step::Up);
                    cx.notify();
                  },
                ));
                stepper(field.label(), field.value(config), down, up)
              }),
          )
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
