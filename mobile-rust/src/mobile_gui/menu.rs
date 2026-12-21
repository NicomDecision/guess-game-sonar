use super::*;
use crate::game::mission::MissionConfig;
use crate::gui_theme::{MissionIcon, mission_icon};

macro_rules! menu_png {
  ($path:literal) => {{
    use gpui_kit::{Image, ImageFormat, RenderImage, SvgRenderer, img};
    use std::sync::{Arc, OnceLock};
    static IMAGE: OnceLock<Option<Arc<RenderImage>>> = OnceLock::new();
    IMAGE
      .get_or_init(|| {
        Image::from_bytes(
          ImageFormat::Png,
          include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/neboshchyt/",
            $path
          ))
          .to_vec(),
        )
        .to_image_data(SvgRenderer::new(Arc::new(())))
        .ok()
      })
      .as_ref()
      .map(|image| img(image.clone()))
  }};
}

impl MobileGuessGameSonar {
  pub(super) fn render_menu(
    &self,
    palette: GuiPalette,
    cx: &mut Context<Self>,
    fade: ScreenFade,
  ) -> gpui::AnyElement {
    let intro = if matches!(self.app.screen, Screen::Splash) {
      self.app.transition.as_ref()
    } else {
      None
    };
    let reveal = |index| intro.map_or((1.0, 1.0), |transition| transition.splash_reveal(index));
    let (_, footer_opacity) = reveal(3);
    let gear = div()
      .id("home-settings")
      .opacity(reveal(0).1)
      .absolute()
      .top_0()
      .right_0()
      .size(px(44.0))
      .flex()
      .items_center()
      .justify_center()
      .border_1()
      .border_color(rgba(border_strong(palette.accent)))
      .rounded(px(12.0))
      .cursor_pointer()
      .hover(|s| s.border_color(rgb(palette.accent)))
      .children(mission_icon(MissionIcon::Settings, 26.0, palette))
      .on_click(cx.listener(|this, _, _, cx| this.open_settings(cx)));

    let skyline = if palette.background < 0x808080 {
      menu_png!("branding/skyline_dark.png")
    } else {
      menu_png!("branding/skyline_light.png")
    };
    let mut content = div()
      .w_full()
      .max_w(px(398.0))
      .flex_none()
      .flex()
      .flex_col()
      .gap(px(12.0))
      .child(
        div()
          .relative()
          .min_h(px(246.0))
          .pt(px(mission_assets::MENU_BRAND_TOP))
          .pb(px(68.0))
          .flex()
          .flex_col()
          .items_center()
          .children(skyline.map(|image| {
            image
              .absolute()
              .bottom_0()
              .w_full()
              .h(px(76.0))
              .opacity(0.5 * reveal(0).1)
          }))
          .child(
            div()
              .opacity(
                if intro.is_some_and(|transition| transition.splash_flight() < 1.0) {
                  0.0
                } else {
                  1.0
                },
              )
              .child(mission_assets::brand(palette, false)),
          )
          .child(gear),
      );

    for (index, level) in Level::ALL.into_iter().enumerate() {
      let config = MissionConfig::preset(level);
      let (icon, accent) = match level {
        Level::Easy => (MissionIcon::Training, palette.accent),
        Level::Medium => (MissionIcon::Patrol, palette.accent),
        Level::Hard => (MissionIcon::Night, palette.warm),
        Level::Extreme => (MissionIcon::LastLine, palette.warm),
      };
      let selected = false;
      let attempts = config
        .attempt_budget
        .map_or_else(|| "∞".into(), |n| n.to_string());
      let (stripe, opacity) = reveal(index);
      content = content.child(
        div()
          .relative()
          .child(
            div()
              .opacity(opacity)
              .id(("mode", index))
              .relative()
              .min_h(px(84.0))
              .px(px(12.0))
              .py(px(8.0))
              .rounded(px(14.0))
              .border_1()
              .border_color(if selected {
                rgb(accent)
              } else {
                rgba(border_strong(accent))
              })
              .bg(if selected {
                rgba(accent_soft(accent))
              } else {
                rgb(palette.surface_elevated)
              })
              .hover(|s| s.border_color(rgb(accent)))
              .flex()
              .items_center()
              .gap(px(12.0))
              .cursor_pointer()
              .child(
                div()
                  .absolute()
                  .left_0()
                  .top_0()
                  .bottom_0()
                  .w(px(6.0))
                  .rounded(px(14.0))
                  .bg(rgb(accent)),
              )
              .children(mission_icon(icon, 44.0, palette))
              .child(
                div()
                  .flex_1()
                  .min_w_0()
                  .text_size(px(15.0))
                  .text_color(rgb(palette.muted))
                  .child(
                    div()
                      .font_weight(FontWeight::BOLD)
                      .text_size(px(18.0))
                      .text_color(rgb(palette.foreground))
                      .child(level.label()),
                  )
                  .child(format!(
                    "{}: {}–{}",
                    t!("play.range"),
                    config.min,
                    config.max
                  ))
                  .child(format!(
                    "{}: {} · {}: {attempts}",
                    t!("custom.target_count"),
                    config.target_count,
                    t!("play.guesses")
                  )),
              )
              .children(mission_icon(MissionIcon::ChevronRight, 18.0, palette))
              .on_click(cx.listener(move |this, _, _, cx| {
                if matches!(this.app.screen, Screen::Splash) {
                  this.finish_transition(cx);
                }
                this.start_game(level, cx);
              })),
          )
          .children((stripe > 0.0 && opacity < 1.0).then(|| {
            div()
              .absolute()
              .left_0()
              .top_0()
              .bottom_0()
              .w(px(6.0))
              .rounded(px(14.0))
              .bg(rgb(accent))
              .opacity(stripe * (1.0 - opacity))
          })),
      );
    }

    let footer_button = |id, label: String, icon: Option<gpui_kit::Img>| {
      div()
        .id(id)
        .min_h(px(48.0))
        .px(px(8.0))
        .rounded(px(12.0))
        .border_1()
        .border_color(rgba(border_strong(palette.accent)))
        .bg(rgb(palette.surface))
        .text_size(px(15.0))
        .text_center()
        .text_color(rgb(palette.foreground))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .cursor_pointer()
        .hover(|s| s.border_color(rgb(palette.accent)))
        .children(icon.map(|icon| icon.size(px(24.0)).flex_none()))
        .child(div().min_w_0().child(label))
    };
    let content = content.child(
      div()
        .opacity(footer_opacity)
        .grid()
        .grid_cols(2)
        .gap(px(12.0))
        .mt(px(16.0))
        .child(
          footer_button(
            "mobile-custom",
            t!("custom.title").to_string(),
            mission_icon(MissionIcon::Sliders, 24.0, palette),
          )
          .on_click(cx.listener(|this, _, _, cx| {
            if matches!(this.app.screen, Screen::Splash) {
              this.finish_transition(cx);
            }
            if let Some(target) = this.app.custom_setup_target() {
              this.begin_transition(target, cx);
            }
          })),
        )
        .child(
          footer_button(
            "mobile-stats",
            t!("stats.title").to_string(),
            mission_icon(MissionIcon::Stats, 24.0, palette),
          )
          .on_click(cx.listener(|this, _, _, cx| {
            if matches!(this.app.screen, Screen::Splash) {
              this.finish_transition(cx);
            }
            this.begin_transition(Screen::Stats, cx);
          })),
        ),
    );
    let content = match fade {
      ScreenFade::None => content.into_any_element(),
      ScreenFade::Out => content
        .with_animation("menu-content-out", content_out_anim(), |el, d| {
          el.opacity(1.0 - d)
        })
        .into_any_element(),
      ScreenFade::In => content
        .with_animation("menu-content-in", content_in_anim(), |el, d| el.opacity(d))
        .into_any_element(),
    };

    div()
      .id("menu-scroll")
      .flex_1()
      .w_full()
      .min_h_0()
      .overflow_y_scroll()
      .flex()
      .flex_col()
      .items_center()
      .px(px(12.0))
      .pt(px(mission_assets::MENU_TOP))
      .pb(px(16.0 + bottom_inset()))
      .child(content)
      .into_any_element()
  }
}
