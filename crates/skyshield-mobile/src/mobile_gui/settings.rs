use gpui::{App, Image, ImageFormat, ImageSource, RenderImage, SharedString, SvgRenderer, img};
use gpui_kit::component::{
  Disableable, FocusableExt, IndexPath, Sizable, Size,
  button::{Button, ButtonCustomVariant, ButtonVariants},
  menu::{DropdownMenu, PopupMenuItem},
  select::{Select, SelectEvent, SelectItem, SelectState},
};
use std::sync::{Arc, OnceLock};
#[cfg(test)]
use std::time::Duration;
use std::time::Instant;

use super::*;
use skyshield_components::gui_theme::on_fill_color;
use skyshield_components::gui_theme::{MissionIcon, SWITCH_DURATION, SwitchMotion, mission_icon};
use skyshield_core::game::mission::Movement;
use skyshield_core::settings::AmbientTrack;
use skyshield_core::settings::ambient_track_label;
use skyshield_locales::language_option_label;

#[derive(Clone)]
pub(super) struct LanguageOption(Option<Lang>);

impl SelectItem for LanguageOption {
  type Value = Option<Lang>;

  fn value(&self) -> &Self::Value {
    &self.0
  }

  fn title(&self) -> SharedString {
    language_option_label(self.0).into()
  }

  fn display_title(&self) -> Option<gpui::AnyElement> {
    Some(self.label().into_any_element())
  }

  fn render(&self, _: &mut Window, _: &mut App) -> impl IntoElement {
    self.label()
  }
}

impl LanguageOption {
  fn label(&self) -> impl IntoElement {
    div()
      .flex()
      .items_center()
      .gap(px(6.0))
      .text_sm()
      .child(
        div()
          .flex_none()
          .w(px(24.0))
          .flex()
          .justify_center()
          .child(img(ImageSource::Render(language_icon(self.0))).size(px(20.0))),
      )
      .child(div().min_w(px(0.0)).truncate().child(self.title()))
  }
}

fn language_icon(language: Option<Lang>) -> Arc<RenderImage> {
  // Mobile font stacks don't consistently render flag emoji or the globe.
  static ICONS: [OnceLock<Arc<RenderImage>>; Lang::ALL.len() + 1] =
    [const { OnceLock::new() }; Lang::ALL.len() + 1];
  let (index, shapes) = match language {
    None => (
      0,
      r##"<g fill="none" stroke="#3182CE" stroke-width="1.5"><circle cx="12" cy="12" r="9"/><ellipse cx="12" cy="12" rx="4" ry="9"/><path d="M3 12h18"/></g>"##,
    ),
    Some(Lang::En) => (
      1,
      r##"<clipPath id="flag"><path d="M0 4h24v16H0z"/></clipPath><g clip-path="url(#flag)"><path fill="#21468B" d="M0 4h24v16H0z"/><path stroke="white" stroke-width="3.4" d="m0 4 24 16m0-16L0 20"/><path stroke="#CE1126" stroke-width="1.2" d="m0 4 24 16m0-16L0 20"/><path stroke="white" stroke-width="6" d="M0 12h24M12 4v16"/><path stroke="#CE1126" stroke-width="3.5" d="M0 12h24M12 4v16"/></g>"##,
    ),
    Some(Lang::Uk) => (
      2,
      r##"<path fill="#0057B7" d="M0 4h24v8H0z"/><path fill="#FFD700" d="M0 12h24v8H0z"/>"##,
    ),
    Some(Lang::Fr) => (
      3,
      r##"<path fill="#002395" d="M0 4h8v16H0z"/><path fill="white" d="M8 4h8v16H8z"/><path fill="#ED2939" d="M16 4h8v16h-8z"/>"##,
    ),
    Some(Lang::Es) => (
      4,
      r##"<path fill="#AA151B" d="M0 4h24v16H0z"/><path fill="#F1BF00" d="M0 8h24v8H0z"/>"##,
    ),
    Some(Lang::Pl) => (
      5,
      r##"<path fill="white" d="M0 4h24v8H0z"/><path fill="#DC143C" d="M0 12h24v8H0z"/>"##,
    ),
  };
  ICONS[index]
    .get_or_init(|| {
      let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 24 24">{shapes}</svg>"#,
      );
      Image::from_bytes(ImageFormat::Svg, svg.into_bytes())
        .to_image_data(SvgRenderer::new(Arc::new(())))
        .expect("language icon must rasterize")
    })
    .clone()
}

#[cfg(test)]
#[test]
fn every_language_icon_rasterizes_to_visible_pixels() {
  for language in std::iter::once(None).chain(Lang::ALL.map(Some)) {
    let icon = language_icon(language);
    let pixels = icon.as_bytes(0).expect("icon frame");
    assert!(pixels.as_chunks::<4>().0.iter().any(|pixel| pixel[3] != 0));
  }
}

pub(super) type LanguagePicker = SelectState<Vec<LanguageOption>>;

impl MobileSkyShield {
  pub(super) fn language_picker(
    language: Option<Lang>,
    window: &mut Window,
    cx: &mut Context<Self>,
  ) -> Entity<LanguagePicker> {
    let options: Vec<_> = std::iter::once(None)
      .chain(Lang::ALL.map(Some))
      .map(LanguageOption)
      .collect();
    let selected = options
      .iter()
      .position(|option| option.0 == language)
      .map(IndexPath::new);
    let picker = cx.new(|cx| SelectState::new(options, selected, window, cx));
    cx.subscribe(&picker, |this, _, event, cx| {
      if let SelectEvent::Confirm(Some(language)) = event {
        this.set_language(*language, cx);
      }
    })
    .detach();
    picker
  }

  pub(super) fn render_settings(
    &self,
    palette: GuiPalette,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    let section_label = |label: String| {
      div()
        .text_size(px(15.0))
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(palette.foreground))
        .child(label)
    };
    let control_height = 46.0;
    let language_label = t!("settings.language").to_string();
    let language_row = div()
      .flex()
      .flex_col()
      .gap(px(6.0))
      .child(section_label(language_label.clone()))
      .child(
        div().w_full().min_w(px(0.0)).h(px(control_height)).child(
          Select::new(&self.language_picker)
            .id("m-language-picker")
            .accessibility_label(language_label)
            .icon(mobile_icon(IconName::ChevronDown))
            .with_size(Size::Large)
            .focus_ring(false)
            .h(px(control_height))
            .text_sm()
            .rounded(px(8.0))
            .text_color(rgb(palette.foreground))
            .bg(rgb(palette.surface))
            .border_color(rgba(border_subtle(palette.muted))),
        ),
      );

    let theme_tile = |(theme, key): (ThemePref, &str)| {
      let selected = self.app.settings.theme.unwrap_or_default() == theme;
      div()
        .id(key.to_owned())
        .flex()
        .flex_col()
        .flex_1()
        .min_w(px(0.0))
        .p(px(10.0))
        .min_h(px(82.0))
        .rounded(px(8.0))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(if selected {
          rgb(palette.accent)
        } else {
          rgba(border_subtle(palette.muted))
        })
        .gap(px(6.0))
        .on_click(cx.listener(move |this, _, _, cx| this.set_theme(theme, cx)))
        .child(
          div()
            .flex()
            .items_center()
            .justify_between()
            .child(
              div()
                .w(px(THEME_PREVIEW_MAX_WIDTH))
                .aspect_ratio(THEME_PREVIEW_RATIO)
                .child(theme_preview(theme)),
            )
            .child(theme_radio(selected, palette)),
        )
        .child(
          div()
            .min_w(px(0.0))
            .text_sm()
            .text_color(rgb(palette.foreground))
            .child(t!(key).to_string()),
        )
    };
    let appearance_index = APPEARANCE_OPTIONS
      .iter()
      .position(|(appearance, _)| *appearance == self.app.settings.appearance)
      .unwrap_or_default();
    let appearance_switcher = AppearanceSwitcher {
      target: appearance_index as f32 / 2.0,
      reduced_motion: self.app.settings.reduced_motion,
      palette,
      buttons: APPEARANCE_OPTIONS.map(|(appearance, key)| {
        let selected = self.app.settings.appearance == appearance;
        Button::new(key)
          .ghost()
          .toggled(selected)
          .label(t!(key).to_string())
          .h(px(44.0))
          .flex_1()
          .min_w(px(0.0))
          .px(px(2.0))
          .rounded(px(10.0))
          .text_sm()
          .bg(rgba(0))
          .text_color(rgb(palette.foreground))
          .on_click(
            cx.listener(move |this, _, window, cx| this.set_appearance(appearance, window, cx)),
          )
          .into_any_element()
      }),
    };
    let theme_grid = div()
      .flex()
      .flex_col()
      .gap(px(10.0))
      .pt(px(12.0))
      .border_t_1()
      .border_color(rgba(border_subtle(palette.muted)))
      .child(section_label(t!("settings.theme").to_string()))
      .children(THEME_OPTIONS.chunks(2).map(|row| {
        div()
          .flex()
          .gap(px(8.0))
          .children(row.iter().copied().map(theme_tile))
      }));

    let current_track = self.app.settings.ambient_track;
    let track_app = cx.weak_entity();
    let ambient_track_row = div()
      .flex()
      .items_center()
      .justify_between()
      .gap(px(8.0))
      .py(px(6.0))
      .border_b_1()
      .border_color(rgba(border_strong(palette.muted)))
      .child(
        div()
          .flex_1()
          .min_w(px(0.0))
          .text_size(px(15.0))
          .text_color(rgb(palette.foreground))
          .child(t!("settings.ambient_track").to_string()),
      )
      .child(
        Button::new("m-settings-ambient-track")
          .outline()
          .flex_none()
          .min_w(px(146.0))
          .h(px(44.0))
          .rounded(px(8.0))
          .bg(rgb(palette.surface))
          .border_color(rgba(border_subtle(palette.muted)))
          .text_color(rgb(palette.foreground))
          .text_sm()
          .accessibility_label(format!(
            "{}: {}",
            t!("settings.ambient_track"),
            ambient_track_label(current_track)
          ))
          .label(ambient_track_label(current_track))
          .disabled(
            self.app.audio_availability() == skyshield_core::audio::Availability::Unavailable,
          )
          .dropdown_menu(move |menu, _, _| {
            AmbientTrack::ALL.into_iter().fold(menu, |menu, track| {
              let app = track_app.clone();
              menu.item(
                PopupMenuItem::new(ambient_track_label(track))
                  .checked(track == current_track)
                  .on_click(move |_, _, cx| {
                    let _ = app.update(cx, |this, cx| {
                      this.app.set_ambient_track(track);
                      cx.notify();
                    });
                  }),
              )
            })
          }),
      );
    let mut ambient_track_row = Some(ambient_track_row);

    let back = panel_back("m-settings-back", palette)
      .on_click(cx.listener(|this, _, _, cx| this.close_settings(cx)));

    panel_scroll("settings-scroll")
      .child(
        panel_column()
          .child(panel_heading(
            palette,
            t!("settings.title").to_string(),
            back,
          ))
          .child(language_row)
          .child(appearance_switcher)
          .child(theme_grid)
          .child(div().flex().flex_col().children({
            let mut rows = Vec::new();
            for (id, enabled) in [
              ("settings.ambient_sound", self.app.settings.ambient_sound),
              ("settings.sound_effects", self.app.settings.audio_enabled),
              ("settings.vibration", self.app.settings.vibration_enabled),
              ("settings.reduced_motion", self.app.settings.reduced_motion),
            ] {
              use skyshield_core::audio::Availability;

              let audio = matches!(id, "settings.ambient_sound" | "settings.sound_effects");
              let music = id == "settings.ambient_sound";
              let label = t!(id).to_string();
              let suffix = match self.app.audio_availability() {
                Availability::Unavailable if audio => Some("settings.audio_unavailable"),
                _ => None,
              };
              let switch_label =
                suffix.map_or_else(|| label.clone(), |key| format!("{label} · {}", t!(key)));
              let toggle = switch_row(
                id,
                if audio {
                  String::new()
                } else {
                  switch_label.clone()
                },
                enabled && suffix.is_none(),
                palette,
                Some(self.app.settings.reduced_motion),
                cx,
              )
              .accessibility_label(switch_label.clone())
              .disabled(suffix.is_some())
              .on_click(cx.listener(move |this, _, _, cx| {
                if audio {
                  this.app.toggle_audio_setting(music);
                } else if id == "settings.vibration" {
                  this.app.toggle_vibration_setting();
                } else {
                  this.app.settings.reduced_motion = !enabled;
                  this.app.persist_settings();
                }
                cx.notify();
              }));

              let row = div()
                .border_b_1()
                .border_color(rgba(border_strong(palette.muted)));
              let row = if audio {
                row
                  .flex()
                  .items_center()
                  .py(px(6.0))
                  .gap(px(8.0))
                  .children(super::volume::volume_control(
                    &self.volume_sliders[usize::from(!music)],
                    switch_label,
                    enabled,
                    suffix.is_none(),
                    palette,
                    cx,
                  ))
                  .child(toggle.w(px(48.0)).flex_none())
              } else {
                row.child(toggle)
              };
              rows.push(row);
              if id == "settings.ambient_sound"
                && let Some(picker) = ambient_track_row.take()
              {
                rows.push(picker);
              }
            }
            rows
          })),
      )
      .into_any_element()
  }

  pub(super) fn render_custom_setup(
    &self,
    palette: GuiPalette,
    config: MissionConfig,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    let back = panel_back("m-custom-back", palette)
      .on_click(cx.listener(|this, _, _, cx| this.show_menu(cx)));
    let fill = rgb(palette.accent).into();
    let start = Button::new("m-custom-start")
      .custom(
        ButtonCustomVariant::new(cx)
          .color(fill)
          .hover(fill)
          .active(fill)
          .foreground(rgb(on_fill_color(palette.accent)).into()),
      )
      .w_full()
      .h(px(52.0))
      .rounded(px(12.0))
      .bg(rgb(palette.accent))
      .text_color(rgb(on_fill_color(palette.accent)))
      .font_weight(FontWeight::BOLD)
      .text_lg()
      .label(t!("custom.start").to_string())
      .on_click(cx.listener(|this, _, _, cx| this.start_custom_game(cx)));

    let movement_picker = {
      let app = cx.weak_entity();
      let choices = [
        Movement::Still,
        Movement::Slow,
        Movement::OnMiss,
        Movement::Continuous,
      ];
      Button::new("custom-movement")
        .ghost()
        .h(px(44.0))
        .flex_1()
        .min_w(px(0.0))
        .px(px(2.0))
        .text_sm()
        .accessibility_label(CustomField::Movement.label())
        .label(CustomField::Movement.value(config))
        .dropdown_menu(move |menu, _, _| choices.into_iter().fold(menu, |menu, movement| {
          let app = app.clone();
          let label = CustomField::Movement.value(MissionConfig { movement, ..config });
          menu.item(PopupMenuItem::new(label).checked(movement == config.movement)
            .on_click(move |_, _, cx| {
              let _ = app.update(cx, |this, cx| {
                for _ in 0..choices.len() {
                  if !matches!(this.app.screen, Screen::CustomSetup(current) if current.movement != movement) {
                    break;
                  }
                  this.app.step_custom(CustomField::Movement, Step::Up);
                }
                cx.notify();
              });
            }))
        }))
    };
    let timer_switch = switch_row(
      "custom-time-limit",
      CustomField::TimeLimit.label(),
      config.time_limit.is_some(),
      palette,
      Some(self.app.settings.reduced_motion),
      cx,
    )
    .on_click(cx.listener(|this, _, _, cx| {
      let Screen::CustomSetup(config) = this.app.screen else {
        return;
      };
      if let Some(mut previous) = config.time_limit {
        loop {
          this.app.step_custom(CustomField::TimeLimit, Step::Down);
          let Screen::CustomSetup(current) = this.app.screen else {
            break;
          };
          let Some(next) = current.time_limit.filter(|next| *next < previous) else {
            break;
          };
          previous = next;
        }
      } else {
        this.app.step_custom(CustomField::TimeLimit, Step::Up);
      }
      cx.notify();
    }));
    let mut movement_picker = Some(movement_picker);
    let mut timer_switch = Some(timer_switch);

    panel_scroll("custom-scroll")
      .child(
        panel_column()
          .child(panel_heading(palette, t!("custom.title").to_string(), back))
          .children(
            CustomField::ALL
              .into_iter()
              .enumerate()
              .map(|(index, field)| {
                let step = |direction, id, symbol| {
                  super::volume::step_button(
                    (id, index),
                    symbol,
                    format!("{} {symbol}", field.label()),
                    palette,
                    cx,
                  )
                  .on_click(cx.listener(move |this, _, _, cx| {
                    this.app.step_custom(field, direction);
                    cx.notify();
                  }))
                };
                let wide = matches!(field, CustomField::Movement | CustomField::TimeLimit);
                div()
                  .flex()
                  .items_center()
                  .justify_between()
                  .gap(px(8.0))
                  .min_h(px(58.0))
                  .when(wide, |row| row.flex_col().items_start())
                  .border_b_1()
                  .border_color(rgba(border_strong(palette.muted)))
                  .children(match field {
                    CustomField::TimeLimit => {
                      timer_switch.take().map(IntoElement::into_any_element)
                    }
                    _ => Some(
                      div()
                        .flex_1()
                        .min_w(px(0.0))
                        .text_sm()
                        .child(field.label())
                        .into_any_element(),
                    ),
                  })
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
                      .child(step(Step::Down, "custom-step-down", "−"))
                      .child(
                        if let Some(picker) = matches!(field, CustomField::Movement)
                          .then(|| movement_picker.take())
                          .flatten()
                        {
                          picker.into_any_element()
                        } else {
                          div()
                            .min_w(px(56.0))
                            .flex_1()
                            .text_center()
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(if wide { 15.0 } else { 22.0 }))
                            .child(field.value(config))
                            .into_any_element()
                        },
                      )
                      .child(step(Step::Up, "custom-step-up", "+")),
                  )
              }),
          )
          .child(start),
      )
      .into_any_element()
  }
}

pub(super) fn panel_back(id: &'static str, palette: GuiPalette) -> Button {
  Button::new(id)
    .outline()
    .size(px(44.0))
    .flex_none()
    .p(px(0.0))
    .rounded(px(12.0))
    .bg(rgb(palette.background))
    .border_color(rgba(border_strong(palette.muted)))
    .text_color(rgb(palette.foreground))
    .accessibility_label(t!("common.back").to_string())
    .child(mission_icon(MissionIcon::Back, 20.0, palette).map_or_else(
      || div().child("←").into_any_element(),
      IntoElement::into_any_element,
    ))
}

pub(super) fn panel_scroll(id: &'static str) -> gpui::Stateful<gpui::Div> {
  div()
    .id(id)
    .size_full()
    .min_h(px(0.0))
    .overflow_y_scroll()
    .flex()
    .flex_col()
    .items_center()
    .px(px(12.0))
    .pt(px(16.0))
    .pb(px(16.0 + bottom_inset() + VERSION_BADGE_CLEARANCE))
}

pub(super) fn panel_column() -> gpui::Div {
  div()
    .w_full()
    .max_w(px(430.0))
    .flex()
    .flex_col()
    .flex_none()
    .gap(px(12.0))
}

pub(super) fn panel_heading(
  palette: GuiPalette,
  title: String,
  back: impl IntoElement,
) -> gpui::Div {
  div()
    .flex()
    .min_h(px(50.0))
    .items_center()
    .gap(px(8.0))
    .child(back)
    .child(
      div()
        .flex_1()
        .min_w(px(0.0))
        .pb(px(8.0))
        .border_b_1()
        .border_color(rgb(palette.accent))
        .text_color(rgb(palette.foreground))
        .text_center()
        .font_family("Neboshchyt Pixel")
        .text_size(px(23.0))
        .child(title),
    )
}

#[cfg(test)]
#[test]
fn arcade_switch_steps_reverses_and_stops_for_reduced_motion() {
  let start = Instant::now();
  let mut motion = SwitchMotion {
    target: 0.0,
    from: 0.0,
    started: start - SWITCH_DURATION,
  };
  assert_eq!(motion.update(1.0, false, start, false), 0.0);
  let halfway = start + Duration::from_millis(75);
  assert_eq!(motion.update(1.0, false, halfway, false), 0.5);
  assert_eq!(motion.update(0.0, false, halfway, false), 0.5);
  assert_eq!(
    motion.update(0.0, false, halfway + SWITCH_DURATION, false),
    0.0
  );
  let restart = halfway + SWITCH_DURATION;
  assert_eq!(motion.update(1.0, false, restart, false), 0.0);
  assert_eq!(
    motion.update(1.0, true, restart + Duration::from_millis(30), false),
    1.0
  );
  assert_eq!(
    motion.update(1.0, false, restart + Duration::from_millis(30), false),
    1.0
  );
}

#[cfg(test)]
#[test]
fn appearance_indicator_retargets_and_respects_reduced_motion() {
  let start = Instant::now();
  let mut motion = SwitchMotion {
    target: 0.0,
    from: 0.0,
    started: start - SWITCH_DURATION,
  };
  assert_eq!(motion.update(1.0, false, start, true), 0.0);
  let halfway = start + SWITCH_DURATION / 2;
  assert_eq!(motion.update(1.0, false, halfway, true), 0.5);
  assert_eq!(motion.update(0.0, false, halfway, true), 0.5);
  assert_eq!(
    motion.update(0.5, false, halfway + SWITCH_DURATION, true),
    0.0
  );
  assert_eq!(
    motion.update(0.5, false, halfway + SWITCH_DURATION * 2, true),
    0.5
  );
  assert_eq!(
    motion.update(1.0, true, halfway + SWITCH_DURATION * 2, true),
    1.0
  );
  assert_eq!(
    motion.update(1.0, false, halfway + SWITCH_DURATION * 2, true),
    1.0
  );
}

#[derive(IntoElement)]
struct AppearanceSwitcher {
  target: f32,
  reduced_motion: bool,
  palette: GuiPalette,
  buttons: [gpui::AnyElement; 3],
}

impl gpui::RenderOnce for AppearanceSwitcher {
  fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let now = Instant::now();
    let state = window.use_keyed_state("appearance-switcher", cx, |_, _| SwitchMotion {
      target: self.target,
      from: self.target,
      started: now - SWITCH_DURATION,
    });
    let reduced_motion = self.reduced_motion || cx.reduce_motion();
    let position = state.update(cx, |state, _| {
      state.update(self.target, reduced_motion, now, true)
    });
    if !reduced_motion && now.duration_since(state.read(cx).started) < SWITCH_DURATION {
      window.request_animation_frame();
    }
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
              .left(gpui::relative(position * 2.0 / 3.0))
              .w(gpui::relative(1.0 / 3.0))
              .h(px(44.0))
              .rounded(px(10.0))
              .border_1()
              .border_color(rgb(self.palette.accent)),
          )
          .children(self.buttons),
      )
  }
}

#[derive(IntoElement)]
struct ArcadeSwitch {
  id: &'static str,
  enabled: bool,
  reduced_motion: bool,
  palette: GuiPalette,
}

impl gpui::RenderOnce for ArcadeSwitch {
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

fn switch_row(
  id: &'static str,
  label: String,
  enabled: bool,
  palette: GuiPalette,
  reduced_motion: Option<bool>,
  cx: &App,
) -> Button {
  let track = div()
    .flex()
    .flex_none()
    .items_center()
    .w(px(48.0))
    .h(px(26.0))
    .px(px(3.0))
    .rounded_full()
    .border_1()
    .border_color(rgb(if enabled {
      palette.accent
    } else {
      palette.muted
    }))
    .bg(rgb(if enabled {
      palette.accent
    } else {
      palette.surface
    }))
    .when(enabled, |track| track.justify_end())
    .child(div().size(px(18.0)).rounded_full().bg(rgb(if enabled {
      on_fill_color(palette.accent)
    } else {
      palette.muted
    })));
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
        .when_some(reduced_motion, |row, reduced_motion| {
          row.child(ArcadeSwitch {
            id,
            enabled,
            reduced_motion,
            palette,
          })
        })
        .when(reduced_motion.is_none(), |row| row.child(track)),
    )
}
