use crate::gui_theme::{GuiPalette, MissionIcon, mission_icon};
use gpui::{AnyElement, App, IntoElement, ParentElement, Styled, div, px, rgb};
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_kit::prelude::FluentBuilder as _;

fn checkbox_box(checked: bool, palette: GuiPalette) -> AnyElement {
  div()
    .flex_none()
    .size(px(22.0))
    .rounded(px(6.0))
    .border_1()
    .border_color(rgb(if checked {
      palette.accent
    } else {
      palette.muted
    }))
    .bg(rgb(if checked {
      palette.accent
    } else {
      palette.surface
    }))
    .flex()
    .items_center()
    .justify_center()
    .children(
      checked
        .then(|| mission_icon(MissionIcon::Check, 16.0, palette))
        .flatten(),
    )
    .into_any_element()
}

fn checkbox_button(
  id: &'static str,
  label: String,
  checked: bool,
  palette: GuiPalette,
  cx: &App,
) -> Button {
  let mut button = Button::new(id)
    .custom(ButtonCustomVariant::new(cx).foreground(rgb(palette.foreground).into()))
    .toggled(checked)
    .min_h(px(44.0))
    .w_full()
    .px(px(0.0))
    .py(px(6.0))
    .rounded_none()
    .child(
      div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(10.0))
        .text_size(px(15.0))
        .child(checkbox_box(checked, palette))
        .when(!label.is_empty(), |row| {
          row.child(div().min_w(px(0.0)).child(label.clone()))
        }),
    );
  if !label.is_empty() {
    button = button.accessibility_label(label);
  }
  button
}

pub fn checkbox(id: &'static str, checked: bool, palette: GuiPalette, cx: &App) -> Button {
  checkbox_button(id, String::new(), checked, palette, cx)
}

pub fn checkbox_row(
  id: &'static str,
  label: String,
  checked: bool,
  palette: GuiPalette,
  cx: &App,
) -> Button {
  checkbox_button(id, label, checked, palette, cx)
}
