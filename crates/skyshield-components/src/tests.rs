use crate::controls::checkbox::{checkbox, checkbox_row};
use crate::gui_theme::GuiPalette;
use gpui::{
  Context, IntoElement, ParentElement, Render, Styled, TestAppContext, VisualTestContext, Window,
  div,
};

struct Fixture;

impl Render for Fixture {
  fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    div()
      .flex()
      .flex_col()
      .child(checkbox("plain", true, GuiPalette::new(false), cx))
      .child(checkbox("off", false, GuiPalette::new(true), cx))
      .child(checkbox_row(
        "row",
        "Label".into(),
        true,
        GuiPalette::new(false),
        cx,
      ))
      .child(checkbox_row(
        "empty",
        String::new(),
        false,
        GuiPalette::new(false),
        cx,
      ))
  }
}

#[gpui::test]
fn checkbox_and_checkbox_row_render_checked_and_unchecked(cx: &mut TestAppContext) {
  cx.update(gpui_kit::init);
  let window = cx.open_window(gpui::size(gpui::px(320.0), gpui::px(300.0)), |_, _| Fixture);
  let mut visual = VisualTestContext::from_window(*window, cx);
  visual.update(|window, cx| {
    let _ = window.draw(cx);
  });
}
