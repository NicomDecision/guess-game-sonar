use super::settings::{panel_heading, panel_scroll};
use super::*;
use skyshield_components::controls::button::{BackButtonVariant, back_button};

impl SkyShieldApp {
  pub(super) fn render_stats(
    &self,
    palette: GuiPalette,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    let back = back_button(
      "stats-back",
      t!("common.back").to_string(),
      palette,
      BackButtonVariant::Icon,
      cx,
    )
    .on_click(cx.listener(|this, _, window, cx| this.show_menu(window, cx)));
    let reset = div()
      .id("stats-reset")
      .size(px(44.0))
      .flex_none()
      .flex()
      .items_center()
      .justify_center()
      .rounded(px(12.0))
      .bg(rgb(palette.surface))
      .border_1()
      .border_color(rgb(palette.hot))
      .text_lg()
      .text_color(rgb(palette.hot))
      .cursor_pointer()
      .child("↺")
      .tooltip(|window, cx| {
        gpui_kit::component::tooltip::Tooltip::new(t!("stats.reset").to_string()).build(window, cx)
      })
      .on_click(cx.listener(|this, _, _, cx| {
        this.confirm_stats_reset = true;
        cx.notify();
      }));

    panel_scroll("stats-scroll")
      .child(skyshield_components::screens::stats::content(
        &self.app,
        palette,
        panel_heading(palette, t!("stats.title").to_string(), back),
        reset,
      ))
      .into_any_element()
  }
}
