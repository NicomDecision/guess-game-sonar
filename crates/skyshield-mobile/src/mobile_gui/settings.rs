use gpui_kit::base::slider::SliderState;
use gpui_kit::component::{
  Disableable, IndexPath, Size,
  button::{Button, ButtonCustomVariant, ButtonVariants},
  select::{SelectEvent, SelectState},
};

use super::*;
use skyshield_components::controls::{
  button::{ActionButtonStyle, BackButtonVariant, action_button, back_button},
  choice_card::radio_card,
  layout::{field_row, section_label, setting_row},
  segmented::SegmentedControl,
  select::{
    LanguageIconStyle, LanguageOption, SelectOption, SelectStyle, language_options, select,
  },
  slider::{SliderControlProps, slider_control},
  stepper::{NumberStepper, number_stepper},
  switch::switch_row,
};
use skyshield_components::gui_theme::on_fill_color;
use skyshield_core::game::mission::Movement;
use skyshield_core::settings::{AmbientTrack, ambient_track_label};

pub(super) fn custom_config(app: &AppState) -> MissionConfig {
  match &app.screen {
    Screen::CustomSetup(config) => *config,
    _ => match app.transition.as_ref().map(|transition| &transition.target) {
      Some(Screen::CustomSetup(config)) => *config,
      _ => MissionConfig {
        movement: Movement::Still,
        ..MissionConfig::preset(Level::Easy)
      },
    },
  }
}

pub(super) type LanguagePicker = SelectState<Vec<LanguageOption>>;
pub(super) type AmbientTrackPicker = SelectState<Vec<SelectOption<AmbientTrack>>>;
pub(super) type MovementPicker = SelectState<Vec<SelectOption<Movement>>>;

impl MobileSkyShield {
  pub(super) fn language_picker(
    language: Option<Lang>,
    window: &mut Window,
    cx: &mut Context<Self>,
  ) -> Entity<LanguagePicker> {
    let options = language_options(LanguageIconStyle::Raster);
    let selected = options
      .iter()
      .position(|option| option.language() == language)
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

  pub(super) fn ambient_track_picker(
    track: AmbientTrack,
    window: &mut Window,
    cx: &mut Context<Self>,
  ) -> Entity<AmbientTrackPicker> {
    let options: Vec<_> = AmbientTrack::ALL
      .into_iter()
      .map(|track| SelectOption::new(track, ambient_track_label(track)))
      .collect();
    let selected = AmbientTrack::ALL
      .iter()
      .position(|option| *option == track)
      .map(IndexPath::new);
    let picker = cx.new(|cx| SelectState::new(options, selected, window, cx));
    cx.subscribe(&picker, |this, _, event, cx| {
      if let SelectEvent::Confirm(Some(track)) = event {
        this.app.set_ambient_track(*track);
        cx.notify();
      }
    })
    .detach();
    picker
  }

  pub(super) fn movement_picker(
    config: MissionConfig,
    window: &mut Window,
    cx: &mut Context<Self>,
  ) -> Entity<MovementPicker> {
    let choices = [
      Movement::Still,
      Movement::Slow,
      Movement::OnMiss,
      Movement::Continuous,
    ];
    let options: Vec<_> = choices
      .into_iter()
      .map(|movement| {
        let label = CustomField::Movement.value(MissionConfig { movement, ..config });
        SelectOption::new(movement, label)
      })
      .collect();
    let selected = choices
      .iter()
      .position(|movement| *movement == config.movement)
      .map(IndexPath::new);
    let picker = cx.new(|cx| SelectState::new(options, selected, window, cx));
    cx.subscribe(&picker, move |this, _, event, cx| {
      if let SelectEvent::Confirm(Some(movement)) = event {
        let movement = *movement;
        for _ in 0..choices.len() {
          if !matches!(this.app.screen, Screen::CustomSetup(current) if current.movement != movement) {
            break;
          }
          this.app.step_custom(CustomField::Movement, Step::Up);
        }
        cx.notify();
      }
    })
    .detach();
    picker
  }

  pub(super) fn volume_sliders(app: &AppState, cx: &mut Context<Self>) -> [Entity<SliderState>; 2] {
    [
      (true, app.settings.music_volume),
      (false, app.settings.effects_volume),
    ]
    .map(|(music, volume)| {
      let state = cx.new(|_| {
        SliderState::new()
          .step(10.0)
          .default_value(f32::from(volume.min(100)))
      });
      cx.observe(&state, move |this, state, cx| {
        let volume = state.read(cx).value().end() as u8;
        this.app.set_audio_volume(music, volume);
        cx.notify();
      })
      .detach();
      state
    })
  }

  pub(super) fn time_slider(seconds: u64, cx: &mut Context<Self>) -> Entity<SliderState> {
    let state = cx.new(|_| {
      SliderState::new()
        .max(600.0)
        .step(5.0)
        .default_value(seconds.min(600) as f32)
    });
    cx.observe(&state, |this, state, cx| {
      let seconds = state.read(cx).value().end() as u64;
      this
        .app
        .set_custom_time_limit((seconds > 0).then_some(seconds));
      cx.notify();
    })
    .detach();
    state
  }

  pub(super) fn render_settings(
    &self,
    palette: GuiPalette,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    let control_height = 46.0;
    let language_label = t!("settings.language").to_string();
    let language_row = div()
      .flex()
      .flex_col()
      .gap(px(6.0))
      .child(section_label(language_label.clone(), palette))
      .child(
        div()
          .w_full()
          .min_w(px(0.0))
          .h(px(control_height))
          .child(select(
            &self.language_picker,
            "m-language-picker",
            language_label,
            SelectStyle::new(palette, control_height)
              .size(Size::Large)
              .icon(mobile_icon(IconName::ChevronDown)),
          )),
      );

    let theme_grid = div()
      .flex()
      .flex_col()
      .gap(px(10.0))
      .pt(px(12.0))
      .border_t_1()
      .border_color(rgba(border_subtle(palette.muted)))
      .child(section_label(t!("settings.theme").to_string(), palette))
      .children(THEME_OPTIONS.chunks(2).map(|row| {
        div()
          .flex()
          .gap(px(8.0))
          .children(row.iter().copied().map(|(theme, key)| {
            let selected = self.app.settings.theme.unwrap_or_default() == theme;
            radio_card(
              key.to_owned(),
              theme,
              t!(key).to_string(),
              selected,
              palette,
              false,
            )
            .on_click(cx.listener(move |this, _, _, cx| this.set_theme(theme, cx)))
          }))
      }));

    let appearance_index = APPEARANCE_OPTIONS
      .iter()
      .position(|(appearance, _)| self.app.settings.appearance == *appearance)
      .unwrap_or_default();
    let appearance_switcher = SegmentedControl::new(
      "appearance-switcher",
      appearance_index,
      palette,
      self.app.settings.reduced_motion,
    )
    .buttons(APPEARANCE_OPTIONS.map(|(appearance, key)| {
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
    }));

    let current_track = self.app.settings.ambient_track;
    let ambient_track_row = field_row(palette)
      .child(
        div()
          .flex_1()
          .min_w(px(0.0))
          .text_size(px(15.0))
          .text_color(rgb(palette.foreground))
          .child(t!("settings.ambient_track").to_string()),
      )
      .child(
        div().w(px(170.0)).flex_none().child(select(
          &self.ambient_track_picker,
          "m-settings-ambient-track",
          format!(
            "{}: {}",
            t!("settings.ambient_track"),
            ambient_track_label(current_track)
          ),
          SelectStyle::new(palette, 44.0)
            .size(Size::Large)
            .icon(mobile_icon(IconName::ChevronDown))
            .disabled(
              self.app.audio_availability() == skyshield_core::audio::Availability::Unavailable,
            ),
        )),
      );
    let mut ambient_track_row = Some(ambient_track_row);

    let back = back_button(
      "m-settings-back",
      t!("common.back").to_string(),
      palette,
      BackButtonVariant::Icon,
      cx,
    )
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
                self.app.settings.reduced_motion,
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

              let row = setting_row(palette);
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
          }))
          .child(
            div().py(px(8.0)).child(
              action_button(
                "m-settings-restart-tutorial",
                t!("settings.start_tutorial").to_string(),
                ActionButtonStyle::modal(palette)
                  .bg(palette.surface)
                  .text_color(palette.foreground)
                  .border(false)
                  .full_width(true),
              )
              .hover(move |style| style.bg(rgb(palette.surface_elevated)))
              .active(move |style| style.bg(rgb(palette.surface_elevated)))
              .on_click(cx.listener(|this, _, _, cx| this.launch_tutorial(cx))),
            ),
          ),
      )
      .into_any_element()
  }

  pub(super) fn render_custom_setup(
    &self,
    palette: GuiPalette,
    config: MissionConfig,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    let back = back_button(
      "m-custom-back",
      t!("common.back").to_string(),
      palette,
      BackButtonVariant::Icon,
      cx,
    )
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

    panel_scroll("custom-scroll")
      .child(
        panel_column()
          .child(panel_heading(palette, t!("custom.title").to_string(), back))
          .children(
            CustomField::ALL
              .into_iter()
              .enumerate()
              .map(|(index, field)| match field {
                CustomField::Movement => div()
                  .flex()
                  .items_center()
                  .justify_between()
                  .gap(px(8.0))
                  .min_h(px(58.0))
                  .border_b_1()
                  .border_color(rgba(border_strong(palette.muted)))
                  .child(
                    div()
                      .flex_1()
                      .min_w(px(0.0))
                      .text_sm()
                      .child(CustomField::Movement.label()),
                  )
                  .child(
                    div().w(px(180.0)).flex_none().child(select(
                      &self.movement_picker,
                      "custom-movement",
                      CustomField::Movement.label(),
                      SelectStyle::new(palette, 44.0)
                        .size(Size::Large)
                        .icon(mobile_icon(IconName::ChevronDown)),
                    )),
                  )
                  .into_any_element(),
                CustomField::TimeLimit => {
                  let time_text = config.time_limit.map_or_else(
                    || "∞".to_string(),
                    |limit| t!("custom.seconds", seconds = limit.as_secs()).to_string(),
                  );
                  let toggle = switch_row(
                    "custom-time-limit",
                    String::new(),
                    config.time_limit.is_some(),
                    palette,
                    self.app.settings.reduced_motion,
                    cx,
                  )
                  .accessibility_label(CustomField::TimeLimit.label())
                  .w(px(48.0))
                  .flex_none()
                  .on_click(cx.listener(|this, _, window, cx| {
                    let enabled = matches!(
                      this.app.screen,
                      Screen::CustomSetup(current) if current.time_limit.is_some()
                    );
                    let seconds = if enabled { 0 } else { 5 };
                    this
                      .app
                      .set_custom_time_limit((seconds > 0).then_some(seconds));
                    this
                      .time_slider
                      .update(cx, |state, cx| state.set_value(seconds as f32, window, cx));
                    cx.notify();
                  }));
                  div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .min_h(px(58.0))
                    .border_b_1()
                    .border_color(rgba(border_strong(palette.muted)))
                    .children(slider_control(
                      &self.time_slider,
                      SliderControlProps {
                        label: CustomField::TimeLimit.label(),
                        value_text: time_text,
                        segments: 10,
                        bar_width: 110.0,
                        value_width: 56.0,
                        enabled: config.time_limit.is_some(),
                        available: true,
                        palette,
                      },
                      cx,
                    ))
                    .child(toggle)
                    .into_any_element()
                }
                _ => number_stepper(
                  NumberStepper {
                    down_id: "custom-step-down",
                    up_id: "custom-step-up",
                    index,
                    label: div()
                      .flex_1()
                      .min_w(px(0.0))
                      .text_sm()
                      .child(field.label())
                      .into_any_element(),
                    value: div()
                      .min_w(px(56.0))
                      .flex_1()
                      .text_center()
                      .font_weight(FontWeight::BOLD)
                      .text_size(px(22.0))
                      .child(field.value(config))
                      .into_any_element(),
                    accessibility_base: field.label(),
                    wide: false,
                    palette,
                  },
                  cx.listener(move |this, _, _, cx| {
                    this.app.step_custom(field, Step::Down);
                    cx.notify();
                  }),
                  cx.listener(move |this, _, _, cx| {
                    this.app.step_custom(field, Step::Up);
                    cx.notify();
                  }),
                  cx,
                ),
              }),
          )
          .child(start),
      )
      .into_any_element()
  }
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
