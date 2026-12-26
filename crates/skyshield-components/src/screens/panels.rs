use crate::gui_theme::GuiPalette;
use gpui::{IntoElement, ParentElement, Styled, div, px, rgb};

pub fn panel_column() -> gpui::Div {
  div()
    .w_full()
    .max_w(px(430.0))
    .flex()
    .flex_col()
    .flex_none()
    .gap(px(12.0))
}

pub fn panel_heading(palette: GuiPalette, title: String, back: impl IntoElement) -> gpui::Div {
  div()
    .flex()
    .min_h(px(50.0))
    .items_center()
    .gap(px(8.0))
    .child(back)
    .child(
      div()
        .flex_1()
        .min_w(px(0.0))
        .pb(px(8.0))
        .border_b_1()
        .border_color(rgb(palette.accent))
        .text_color(rgb(palette.foreground))
        .text_center()
        .font_family("Neboshchyt Pixel")
        .text_size(px(23.0))
        .child(title),
    )
}
