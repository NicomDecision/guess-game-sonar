use crate::gui_theme::{GuiPalette, accent_soft};
use crate::mission_assets::meter_segments;
use gpui::{
  AnyElement, InteractiveElement, IntoElement, ParentElement, SharedString, Styled, div, px, rgb,
  rgba,
};
use gpui_kit::base::slider::{Slider, SliderIndicator, SliderState, SliderTrack};
use gpui_kit::component::slider::Slider as StyledSlider;
use gpui_kit::prelude::FluentBuilder as _;

/// Single- or dual-thumb continuous slider styled with the app palette.
pub fn slider(
  state: &gpui::Entity<SliderState>,
  accessibility_label: impl Into<SharedString>,
  disabled: bool,
  palette: GuiPalette,
) -> impl IntoElement {
  StyledSlider::new(state)
    .disabled(disabled)
    .accessibility_label(accessibility_label)
    .bg(rgb(palette.accent))
    .text_color(rgb(palette.foreground))
}

fn filled_segments(percentage: f32, count: usize) -> usize {
  (percentage.clamp(0.0, 1.0) * count as f32).ceil() as usize
}

pub struct SliderControlProps {
  pub label: String,
  pub value_text: String,
  pub segments: usize,
  pub bar_width: f32,
  pub value_width: f32,
  pub enabled: bool,
  pub available: bool,
  pub palette: GuiPalette,
}

pub fn slider_control(
  state: &gpui::Entity<SliderState>,
  props: SliderControlProps,
  cx: &gpui::App,
) -> [AnyElement; 3] {
  let value = state.read(cx).value().end();
  let min = state.read(cx).min_value();
  let max = state.read(cx).max_value();
  let step = state.read(cx).step_value();
  let segments = meter_segments(
    props.segments,
    filled_segments(state.read(cx).percentage().end, props.segments),
    props.palette,
  )
  .gap(gpui_kit::relative(0.012))
  .when(!props.enabled || !props.available, |bar| bar.opacity(0.45));
  let interactive = props.enabled && props.available;
  let bar = div()
    .id(("slider", state.entity_id()))
    .relative()
    .w(px(props.bar_width))
    .flex_shrink(1.0)
    .min_w(px(28.0))
    .when(interactive, |bar| {
      let state = state.clone();
      bar
        .tab_index(0)
        .focus_visible(|style| style.bg(rgba(accent_soft(props.palette.accent))))
        .on_key_down(move |event, window, cx| {
          let next = match event.keystroke.key.as_str() {
            "left" | "down" => (value - step).max(min),
            "right" | "up" => (value + step).min(max),
            "home" => min,
            "end" => max,
            _ => return,
          };
          cx.stop_propagation();
          state.update(cx, |state, cx| state.set_value(next, window, cx));
        })
    })
    .child(
      Slider::new(state)
        .accessibility_label(props.label.clone())
        .disabled(!interactive)
        .child(
          SliderTrack::new(state)
            .relative()
            .w_full()
            .h(px(44.0))
            .disabled(!interactive)
            .when(interactive, |track| track.cursor_pointer())
            .child(
              SliderIndicator::new(state)
                .absolute()
                .top_0()
                .left_0()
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
      .child(props.label)
      .into_any_element(),
    bar.into_any_element(),
    div()
      .w(px(props.value_width))
      .flex_none()
      .text_center()
      .font_weight(gpui::FontWeight::BOLD)
      .text_size(px(15.0))
      .child(props.value_text)
      .into_any_element(),
  ]
}

#[cfg(test)]
mod tests {
  use super::filled_segments;

  #[test]
  fn segmented_fill_tracks_slider_percentage() {
    assert_eq!(filled_segments(0.0, 10), 0);
    assert_eq!(filled_segments(0.1, 10), 1);
    assert_eq!(filled_segments(0.11, 10), 2);
    assert_eq!(filled_segments(1.0, 10), 10);
  }
}
