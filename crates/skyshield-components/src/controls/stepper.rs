use crate::gui_theme::{GuiPalette, border_strong};
use gpui::{
  AnyElement, App, ClickEvent, IntoElement, ParentElement, Styled, Window, div, px, rgb, rgba,
};
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_kit::prelude::FluentBuilder as _;

pub fn step_button(
  id: impl Into<gpui::ElementId>,
  sign: &'static str,
  label: String,
  palette: GuiPalette,
  cx: &App,
) -> Button {
  let surface = rgb(palette.surface).into();
  Button::new(id)
    .custom(
      ButtonCustomVariant::new(cx)
        .color(surface)
        .foreground(rgb(palette.accent).into())
        .hover(surface)
        .active(surface),
    )
    .accessibility_label(label)
    .size(px(44.0))
    .flex_none()
    .p(px(0.0))
    .rounded(px(10.0))
    .bg(surface)
    .text_size(px(22.0))
    .child(sign)
}

pub struct NumberStepper {
  pub down_id: &'static str,
  pub up_id: &'static str,
  pub index: usize,
  pub label: AnyElement,
  pub value: AnyElement,
  pub accessibility_base: String,
  pub wide: bool,
  pub palette: GuiPalette,
}

pub fn number_stepper(
  stepper: NumberStepper,
  on_down: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
  on_up: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
  cx: &App,
) -> AnyElement {
  let NumberStepper {
    down_id,
    up_id,
    index,
    label,
    value,
    accessibility_base,
    wide,
    palette,
  } = stepper;
  let down = step_button(
    (down_id, index),
    "−",
    format!("{accessibility_base} −"),
    palette,
    cx,
  )
  .on_click(on_down);
  let up = step_button(
    (up_id, index),
    "+",
    format!("{accessibility_base} +"),
    palette,
    cx,
  )
  .on_click(on_up);
  div()
    .flex()
    .items_center()
    .justify_between()
    .gap(px(8.0))
    .min_h(px(58.0))
    .when(wide, |row| row.flex_col().items_start())
    .border_b_1()
    .border_color(rgba(border_strong(palette.muted)))
    .child(label)
    .child(
      div()
        .flex()
        .items_center()
        .justify_between()
        .min_w(px(146.0))
        .when(wide, |input| input.w_full())
        .rounded(px(12.0))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgba(border_strong(palette.muted)))
        .child(down)
        .child(value)
        .child(up),
    )
    .into_any_element()
}
