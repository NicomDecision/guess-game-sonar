use crate::gui_theme::{
  GuiPalette, THEME_PREVIEW_MAX_WIDTH, THEME_PREVIEW_RATIO, accent_soft, border_subtle,
  theme_preview, theme_radio,
};
use gpui::{ElementId, InteractiveElement, ParentElement, Stateful, Styled, div, px, rgb, rgba};
use gpui_kit::prelude::FluentBuilder as _;
use skyshield_core::settings::ThemePref;

pub fn radio_card(
  id: impl Into<ElementId>,
  theme: ThemePref,
  label: String,
  selected: bool,
  palette: GuiPalette,
  hoverable: bool,
) -> Stateful<gpui::Div> {
  div()
    .id(id)
    .when(hoverable, |card| {
      card
        .cursor_pointer()
        .hover(|s| s.bg(rgba(accent_soft(palette.accent))))
    })
    .flex()
    .flex_col()
    .flex_1()
    .min_w(px(0.0))
    .p(px(10.0))
    .min_h(px(82.0))
    .rounded(px(8.0))
    .bg(rgb(palette.surface))
    .border_1()
    .border_color(if selected {
      rgb(palette.accent)
    } else {
      rgba(border_subtle(palette.muted))
    })
    .gap(px(6.0))
    .child(
      div()
        .flex()
        .items_center()
        .justify_between()
        .child(
          div()
            .w(px(THEME_PREVIEW_MAX_WIDTH))
            .aspect_ratio(THEME_PREVIEW_RATIO)
            .child(theme_preview(theme)),
        )
        .child(theme_radio(selected, palette)),
    )
    .child(
      div()
        .min_w(px(0.0))
        .text_sm()
        .text_color(rgb(palette.foreground))
        .child(label),
    )
}
