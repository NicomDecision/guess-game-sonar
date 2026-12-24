use crate::gui_theme::GuiPalette;
use crate::version_badge::version_badge;
use gpui::{
  InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px, rgb,
  svg,
};
use rust_i18n::t;
use skyshield_core::app::{
  OLDBOI_URL, SITE_LABEL, SITE_URL, SUPPORT_SAVELIFE_URL, SUPPORT_U24_URL,
};

const ICON_SIZE: f32 = 24.0;
const OLD_BOI_WIDTH: f32 = 48.0;
const OLD_BOI_HEIGHT: f32 = ICON_SIZE;
const NICOMUA_WIDTH: f32 = 68.0;
const NICOMUA_HEIGHT: f32 = ICON_SIZE;
const HIT_SIZE: f32 = 44.0;
const ICON_PADDING: f32 = 4.0;
const SAVELIFE_ICON: &[u8] = include_bytes!("../assets/neboshchyt/icons/savelife.svg");
const U24_ICON: &[u8] = include_bytes!("../assets/neboshchyt/icons/u24.svg");
const OLD_BOI_ICON: &[u8] = include_bytes!("../assets/neboshchyt/icons/oldboi.svg");
const NICOMUA_ICON: &[u8] = include_bytes!("../assets/neboshchyt/icons/nicomua.svg");

pub fn home_links(palette: GuiPalette) -> impl IntoElement {
  div()
    .id("home-links")
    .w_full()
    .flex()
    .items_center()
    .justify_between()
    .gap(px(2.0))
    .text_sm()
    .text_color(rgb(palette.muted))
    .child(
      div()
        .flex()
        .items_center()
        .gap(px(2.0))
        .child(icon_link(
          palette,
          IconLink {
            id: "home-site-link",
            icon: NICOMUA_ICON,
            label: SITE_LABEL.to_string(),
            url: SITE_URL,
            width: NICOMUA_WIDTH,
            height: NICOMUA_HEIGHT,
            hover_color: palette.accent,
            dim: 1.0,
          },
        ))
        .child(icon_link(
          palette,
          IconLink {
            id: "home-u24-link",
            icon: U24_ICON,
            label: t!("menu.u24_label").to_string(),
            url: SUPPORT_U24_URL,
            width: ICON_SIZE,
            height: ICON_SIZE,
            hover_color: palette.accent,
            dim: 1.0,
          },
        ))
        .child(icon_link(
          palette,
          IconLink {
            id: "home-savelife-link",
            icon: SAVELIFE_ICON,
            label: t!("menu.savelife_label").to_string(),
            url: SUPPORT_SAVELIFE_URL,
            width: ICON_SIZE,
            height: ICON_SIZE,
            hover_color: palette.accent,
            dim: 1.0,
          },
        ))
        .child(icon_link(
          palette,
          IconLink {
            id: "home-oldboi-link",
            icon: OLD_BOI_ICON,
            label: t!("menu.oldboi_label").to_string(),
            url: OLDBOI_URL,
            width: OLD_BOI_WIDTH,
            height: OLD_BOI_HEIGHT,
            hover_color: palette.warm,
            dim: 1.0,
          },
        )),
    )
    .child(version_badge(palette))
}

struct IconLink {
  id: &'static str,
  icon: &'static [u8],
  label: String,
  url: &'static str,
  width: f32,
  height: f32,
  hover_color: u32,
  dim: f32,
}

fn icon_link(palette: GuiPalette, link: IconLink) -> impl IntoElement {
  let IconLink {
    id,
    icon,
    label,
    url,
    width,
    height,
    hover_color,
    dim,
  } = link;
  div()
    .id(id)
    .debug_selector(move || id.into())
    .group(id)
    .h(px(HIT_SIZE))
    .min_h(px(HIT_SIZE))
    .px(px(ICON_PADDING))
    .flex()
    .flex_none()
    .items_center()
    .justify_center()
    .cursor_pointer()
    .aria_label(label)
    .on_click(move |_, _, cx| cx.open_url(url))
    .child(
      svg()
        .data(icon)
        .w(px(width))
        .h(px(height))
        .flex_shrink_0()
        .text_color(rgb(palette.muted))
        .opacity(dim)
        .group_hover(id, |style| style.text_color(rgb(hover_color)).opacity(1.0)),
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
        .flex()
        .flex_col()
        .justify_end()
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
      ("home-bug-link", skyshield_core::app::BUG_REPORT_URL),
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
    let bug = visual.debug_bounds("home-bug-link").expect("bug link");
    let version = visual.debug_bounds("home-version").expect("version badge");
    assert!(
      version.right() <= bug.left(),
      "bug: {bug:?}, version: {version:?}"
    );
    assert!(
      bug.center().y >= version.top() && bug.center().y <= version.bottom(),
      "bug must share the version row: bug: {bug:?}, version: {version:?}"
    );
  }
}
