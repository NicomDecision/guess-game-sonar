use crate::gui_theme::{GuiPalette, accent_soft};
use gpui_kit::base::slider::{Slider, SliderIndicator, SliderState, SliderTrack};
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use skyshield_core::app::AppState;

pub fn step_button(
  id: impl Into<gpui::ElementId>,
  sign: &'static str,
  label: String,
  palette: GuiPalette,
  cx: &gpui::App,
) -> Button {
  let surface = rgb(palette.surface).into();
  Button::new(id)
    .custom(
      ButtonCustomVariant::new(cx)
        .color(surface)
        .foreground(rgb(palette.accent).into())
        .hover(surface)
        .active(surface),
    )
    .accessibility_label(label)
    .size(px(44.0))
    .flex_none()
    .p(px(0.0))
    .rounded(px(10.0))
    .bg(surface)
    .text_size(px(22.0))
    .child(sign)
}

pub fn volume_sliders<T: 'static>(
  app: &AppState,
  app_state: impl Fn(&mut T) -> &mut AppState + Copy + 'static,
  cx: &mut Context<T>,
) -> [Entity<SliderState>; 2] {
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
      app_state(this).set_audio_volume(music, volume);
      cx.notify();
    })
    .detach();
    state
  })
}

pub fn volume_control(
  state: &Entity<SliderState>,
  label: String,
  enabled: bool,
  available: bool,
  palette: GuiPalette,
  cx: &gpui_kit::App,
) -> [gpui_kit::AnyElement; 3] {
  let volume = state.read(cx).value().end() as u8;
  let segments = FluentBuilder::when(
    super::mission_assets::meter_segments(10, usize::from(volume).div_ceil(10), palette)
      .gap(gpui_kit::relative(0.012)),
    !enabled || !available,
    |bar| bar.opacity(0.45),
  );
  let bar = div()
    .id(("volume", state.entity_id()))
    .w(px(110.0))
    .flex_shrink(1.0)
    .min_w(px(28.0))
    .when(available, |bar| {
      let state = state.clone();
      bar
        .tab_index(0)
        .focus_visible(|style| style.bg(rgba(accent_soft(palette.accent))))
        .on_key_down(move |event, window, cx| {
          let next = match event.keystroke.key.as_str() {
            "left" | "down" => volume.saturating_sub(10),
            "right" | "up" => (volume + 10).min(100),
            "home" => 0,
            "end" => 100,
            _ => return,
          };
          cx.stop_propagation();
          state.update(cx, |state, cx| state.set_value(f32::from(next), window, cx));
        })
    })
    .child(
      Slider::new(state)
        .accessibility_label(label.clone())
        .disabled(!available)
        .child(
          SliderTrack::new(state)
            .relative()
            .disabled(!available)
            .when(available, |track| track.cursor_pointer())
            .child(
              SliderIndicator::new(state)
                .w_full()
                .h(px(44.0))
                .flex()
                .items_center()
                .child(segments),
            ),
        ),
    );
  [
    div()
      .flex_1()
      .min_w(px(0.0))
      .truncate()
      .text_size(px(15.0))
      .child(label)
      .into_any_element(),
    bar.into_any_element(),
    div()
      .w(px(40.0))
      .flex_none()
      .text_center()
      .font_weight(FontWeight::BOLD)
      .text_size(px(15.0))
      .child(format!("{volume}%"))
      .into_any_element(),
  ]
}
