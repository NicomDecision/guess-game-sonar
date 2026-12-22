use crate::gui_theme::GuiPalette;
use gpui::{
  InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px, rgb,
  svg,
};
use rust_i18n::t;
use skyshield_core::app::{
  OLDBOI_URL, SITE_LABEL, SITE_URL, SUPPORT_SAVELIFE_URL, SUPPORT_U24_URL, VERSION_LABEL,
};

const ICON_SIZE: f32 = 24.0;
const HIT_SIZE: f32 = 44.0;
const SAVELIFE_ICON: &[u8] = include_bytes!("../assets/neboshchyt/icons/savelife.svg");
const U24_ICON: &[u8] = include_bytes!("../assets/neboshchyt/icons/u24.svg");
const OLD_BOI_ICON: &[u8] = include_bytes!("../assets/neboshchyt/icons/oldboi.svg");

pub fn home_links(palette: GuiPalette) -> impl IntoElement {
  div()
    .id("home-links")
    .w_full()
    .flex()
    .items_center()
    .justify_between()
    .gap(px(2.0))
    .text_xs()
    .text_color(rgb(palette.muted))
    .child(
      div()
        .flex()
        .items_center()
        .gap(px(2.0))
        .child(
          div()
            .id("home-site-link")
            .debug_selector(|| "home-site-link".into())
            .flex_none()
            .h(px(HIT_SIZE))
            .min_h(px(HIT_SIZE))
            .px(px(4.0))
            .flex()
            .items_center()
            .cursor_pointer()
            .text_color(rgb(palette.muted))
            .aria_label(SITE_LABEL)
            .hover(|style| style.text_color(rgb(palette.accent)))
            .active(|style| style.text_color(rgb(palette.accent)))
            .on_click(|_, _, cx| cx.open_url(SITE_URL))
            .child(SITE_LABEL),
        )
        .child(icon_link(
          "home-savelife-link",
          SAVELIFE_ICON,
          t!("menu.savelife_label").to_string(),
          SUPPORT_SAVELIFE_URL,
          palette,
        ))
        .child(icon_link(
          "home-u24-link",
          U24_ICON,
          t!("menu.u24_label").to_string(),
          SUPPORT_U24_URL,
          palette,
        ))
        .child(icon_link(
          "home-oldboi-link",
          OLD_BOI_ICON,
          t!("menu.oldboi_label").to_string(),
          OLDBOI_URL,
          palette,
        )),
    )
    .child(
      div()
        .debug_selector(|| "home-version".into())
        .child(VERSION_LABEL),
    )
}

fn icon_link(
  id: &'static str,
  icon: &'static [u8],
  label: String,
  url: &'static str,
  palette: GuiPalette,
) -> impl IntoElement {
  div()
    .id(id)
    .debug_selector(move || id.into())
    .group(id)
    .size(px(HIT_SIZE))
    .flex()
    .items_center()
    .justify_center()
    .cursor_pointer()
    .aria_label(label)
    .on_click(move |_, _, cx| cx.open_url(url))
    .child(
      svg()
        .data(icon)
        .size(px(ICON_SIZE))
        .flex_shrink_0()
        .text_color(rgb(palette.muted))
        .group_hover(id, |style| style.text_color(rgb(palette.accent))),
    )
}

#[cfg(test)]
mod tests {
  use super::*;
  use gpui::{Context, Modifiers, Render, TestAppContext, VisualTestContext, Window, size};

  struct Fixture;

  impl Render for Fixture {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
      div()
        .relative()
        .size_full()
        .child(home_links(GuiPalette::new(false)))
    }
  }

  #[gpui::test]
  fn corner_links_open_external_urls(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let window = cx.open_window(size(px(430.0), px(880.0)), |_, _| Fixture);
    let mut visual = VisualTestContext::from_window(*window, cx);
    visual.update(|window, cx| {
      let _ = window.draw(cx);
    });
    for (selector, url) in [
      ("home-site-link", SITE_URL),
      ("home-savelife-link", SUPPORT_SAVELIFE_URL),
      ("home-u24-link", SUPPORT_U24_URL),
      ("home-oldboi-link", OLDBOI_URL),
    ] {
      let bounds = visual
        .debug_bounds(selector)
        .expect("corner link must be laid out");
      visual.simulate_click(bounds.center(), Modifiers::default());
      assert_eq!(visual.opened_url().as_deref(), Some(url));
    }
    let site = visual.debug_bounds("home-site-link").expect("site link");
    let icon = visual
      .debug_bounds("home-savelife-link")
      .expect("icon link");
    assert_eq!(site.size.height, icon.size.height);
  }
}
