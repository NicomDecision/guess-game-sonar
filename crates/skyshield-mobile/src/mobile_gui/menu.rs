use super::*;
use skyshield_components::controls::button::{ActionButtonStyle, action_button};
use skyshield_components::gui_theme::{MissionIcon, mission_icon};
use skyshield_core::game::mission::MissionConfig;
use std::time::Duration;

impl MobileSkyShield {
  pub(super) fn render_menu(
    &self,
    palette: GuiPalette,
    available_height: f32,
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

    let reduced_motion = cx.reduce_motion() || self.app.settings.reduced_motion;
    let city_elapsed = (!reduced_motion).then(|| {
      self
        .menu_frame
        .map_or(Duration::ZERO, |frame| frame.elapsed())
    });
    let content_height =
      (available_height - mission_assets::MENU_TOP - 16.0).max(mission_assets::MENU_MIN_HEIGHT);
    let mut content = div()
      .w_full()
      .max_w(px(398.0))
      .h(px(content_height))
      .flex()
      .flex_col()
      .gap(px(12.0))
      .child(
        div()
          .relative()
          .flex_none()
          .min_h(px(246.0))
          .pt(px(mission_assets::MENU_BRAND_TOP))
          .pb(px(68.0))
          .flex()
          .flex_col()
          .items_center()
          .child(
            div()
              .absolute()
              .bottom_0()
              .left_0()
              .right_0()
              .opacity(reveal(0).1)
              .child(mission_assets::home_city(palette, city_elapsed)),
          )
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
        Level::Extreme => (MissionIcon::LastLine, palette.hot),
      };
      let selected = false;
      let attempts = config
        .attempt_budget
        .map_or_else(|| "∞".into(), |n| n.to_string());
      let (stripe, opacity) = reveal(index);
      content = content.child(
        div()
          .relative()
          .h(px(mission_assets::MENU_CARD_MAX_HEIGHT))
          .min_h(px(mission_assets::MENU_CARD_MIN_HEIGHT))
          .flex_shrink(1.0)
          .child(
            div()
              .opacity(opacity)
              .id(("mode", index))
              .relative()
              .h_full()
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
      action_button(id, label, ActionButtonStyle::menu(palette).icon(icon))
    };
    let content = content.child(div().flex_1().min_h(px(0.0)));
    let content = content.child(
      div()
        .opacity(footer_opacity)
        .flex_none()
        .debug_selector(|| "home-footer".into())
        .grid()
        .grid_cols(2)
        .gap(px(12.0))
        .child(
          footer_button(
            "mobile-custom",
            t!("custom.title").to_string(),
            mission_icon(MissionIcon::Sliders, 24.0, palette),
          )
          .on_click(cx.listener(|this, _, window, cx| {
            if matches!(this.app.screen, Screen::Splash) {
              this.finish_transition(cx);
            }
            if let Some(target) = this.app.custom_setup_target() {
              if let Screen::CustomSetup(config) = target {
                this.movement_picker = Self::movement_picker(config, window, cx);
                this.time_slider =
                  Self::time_slider(config.time_limit.map_or(0, |limit| limit.as_secs()), cx);
              }
              this.begin_transition(target, cx);
            }
          })),
        )
        .child(
          footer_button(
            "mobile-stats",
            t!("menu.statistics").to_string(),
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
    let content = content.child(
      div()
        .opacity(footer_opacity)
        .flex_none()
        .w_full()
        .child(skyshield_components::corner_links::home_links(palette)),
    );
    let fade_duration = self.content_fade_duration();
    let content = match fade {
      ScreenFade::None => content.into_any_element(),
      ScreenFade::Out => content
        .with_animation(
          "menu-content-out",
          content_out_anim_for(fade_duration),
          |el, d| el.opacity(1.0 - d),
        )
        .into_any_element(),
      ScreenFade::In => content
        .with_animation(
          "menu-content-in",
          content_in_anim_for(fade_duration),
          |el, d| el.opacity(d),
        )
        .into_any_element(),
    };

    div()
      .id("menu-scroll")
      .flex_1()
      .w_full()
      .min_h_0()
      .mb(px(bottom_inset()))
      .overflow_y_scroll()
      .flex()
      .flex_col()
      .items_center()
      .px(px(12.0))
      .pt(px(mission_assets::MENU_TOP))
      .pb(px(16.0))
      .child(content)
      .into_any_element()
  }
}
