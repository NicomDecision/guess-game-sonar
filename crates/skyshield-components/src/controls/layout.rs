use crate::gui_theme::{GuiPalette, border_strong};
use gpui::{Div, FontWeight, ParentElement, Styled, div, px, rgb, rgba};

pub fn section_label(label: String, palette: GuiPalette) -> Div {
  div()
    .text_size(px(15.0))
    .font_weight(FontWeight::BOLD)
    .text_color(rgb(palette.foreground))
    .child(label)
}

pub fn setting_row(palette: GuiPalette) -> Div {
  div()
    .border_b_1()
    .border_color(rgba(border_strong(palette.muted)))
}

pub fn field_row(palette: GuiPalette) -> Div {
  div()
    .flex()
    .items_center()
    .justify_between()
    .gap(px(8.0))
    .py(px(6.0))
    .border_b_1()
    .border_color(rgba(border_strong(palette.muted)))
}
