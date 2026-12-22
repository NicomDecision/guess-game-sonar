use crate::gui_theme::{GuiPalette, SWITCH_DURATION, SwitchMotion, on_fill_color};
use gpui::{App, IntoElement, ParentElement, RenderOnce, Styled, Window, div, px, rgb};
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_kit::prelude::FluentBuilder as _;
use std::time::Instant;

#[derive(IntoElement)]
pub struct Switch {
  id: &'static str,
  enabled: bool,
  reduced_motion: bool,
  palette: GuiPalette,
}

impl Switch {
  pub fn new(id: &'static str, enabled: bool, reduced_motion: bool, palette: GuiPalette) -> Self {
    Self {
      id,
      enabled,
      reduced_motion,
      palette,
    }
  }
}

impl RenderOnce for Switch {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let now = Instant::now();
    let state = window.use_keyed_state(
      (gpui::ElementId::from("arcade-switch"), self.id),
      cx,
      |_, _| SwitchMotion {
        target: if self.enabled { 1.0 } else { 0.0 },
        from: if self.enabled { 1.0 } else { 0.0 },
        started: now - SWITCH_DURATION,
      },
    );
    let reduced_motion = self.reduced_motion || cx.reduce_motion();
    let position = state.update(cx, |state, _| {
      state.update(
        if self.enabled { 1.0 } else { 0.0 },
        reduced_motion,
        now,
        false,
      )
    });
    if !reduced_motion && now.duration_since(state.read(cx).started) < SWITCH_DURATION {
      window.request_animation_frame();
    }
    div()
      .relative()
      .flex_none()
      .w(px(48.0))
      .h(px(26.0))
      .border_1()
      .border_color(rgb(if self.enabled {
        self.palette.accent
      } else {
        self.palette.muted
      }))
      .bg(rgb(if self.enabled {
        self.palette.accent
      } else {
        self.palette.surface
      }))
      .child(
        div()
          .absolute()
          .left(px(3.0 + 22.0 * position))
          .top(px(3.0))
          .w(px(20.0))
          .h(px(18.0))
          .bg(rgb(if self.enabled {
            on_fill_color(self.palette.accent)
          } else {
            self.palette.muted
          }))
          .child(
            div()
              .mx(px(2.0))
              .mt(px(2.0))
              .h(px(2.0))
              .bg(rgb(self.palette.foreground).opacity(0.45)),
          ),
      )
  }
}

pub fn switch_row(
  id: &'static str,
  label: String,
  enabled: bool,
  palette: GuiPalette,
  reduced_motion: bool,
  cx: &App,
) -> Button {
  Button::new(id)
    .custom(ButtonCustomVariant::new(cx).foreground(rgb(palette.foreground).into()))
    .accessibility_label(label.clone())
    .toggled(enabled)
    .w_full()
    .min_h(px(44.0))
    .h_auto()
    .px(px(0.0))
    .py(px(6.0))
    .rounded_none()
    .child(
      div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .text_size(px(15.0))
        .when(!label.is_empty(), |row| {
          row.child(div().min_w(px(0.0)).child(label))
        })
        .child(Switch::new(id, enabled, reduced_motion, palette)),
    )
}
