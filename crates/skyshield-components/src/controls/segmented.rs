use crate::gui_theme::{GuiPalette, SWITCH_DURATION, SwitchMotion, border_strong};
use gpui::{
  AnyElement, App, IntoElement, ParentElement, RenderOnce, Styled, Window, div, px, relative, rgb,
  rgba,
};
use std::time::Instant;

#[derive(IntoElement)]
pub struct SegmentedControl {
  id: &'static str,
  selected: usize,
  palette: GuiPalette,
  reduced_motion: bool,
  buttons: Vec<AnyElement>,
}

impl SegmentedControl {
  pub fn new(id: &'static str, selected: usize, palette: GuiPalette, reduced_motion: bool) -> Self {
    Self {
      id,
      selected,
      palette,
      reduced_motion,
      buttons: Vec::new(),
    }
  }

  pub fn buttons(mut self, buttons: impl IntoIterator<Item = AnyElement>) -> Self {
    self.buttons = buttons.into_iter().collect();
    self
  }
}

impl RenderOnce for SegmentedControl {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let now = Instant::now();
    let state = window.use_keyed_state(
      (gpui::ElementId::from("segmented-control"), self.id),
      cx,
      |_, _| SwitchMotion {
        target: self.selected as f32,
        from: self.selected as f32,
        started: now - SWITCH_DURATION,
      },
    );
    let reduced_motion = self.reduced_motion || cx.reduce_motion();
    let position = state.update(cx, |state, _| {
      state.update(self.selected as f32, reduced_motion, now, true)
    });
    if !reduced_motion && now.duration_since(state.read(cx).started) < SWITCH_DURATION {
      window.request_animation_frame();
    }
    let count = self.buttons.len().max(1) as f32;
    div()
      .w_full()
      .p(px(2.0))
      .rounded(px(12.0))
      .border_1()
      .border_color(rgba(border_strong(self.palette.muted)))
      .bg(rgb(self.palette.surface))
      .child(
        div()
          .relative()
          .flex()
          .items_center()
          .child(
            div()
              .absolute()
              .left(relative(position / count))
              .w(relative(1.0 / count))
              .h(px(44.0))
              .rounded(px(10.0))
              .border_1()
              .border_color(rgb(self.palette.accent)),
          )
          .children(self.buttons),
      )
  }
}
