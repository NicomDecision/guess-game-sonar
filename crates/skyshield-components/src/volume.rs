use crate::controls::slider::{SliderControlProps, slider_control};
use crate::gui_theme::GuiPalette;
use gpui::AnyElement;
use gpui_kit::base::slider::SliderState;

pub fn volume_control(
  state: &gpui::Entity<SliderState>,
  label: String,
  enabled: bool,
  available: bool,
  palette: GuiPalette,
  cx: &gpui::App,
) -> [AnyElement; 3] {
  let volume = state.read(cx).value().end() as u8;
  slider_control(
    state,
    SliderControlProps {
      label,
      value_text: format!("{volume}%"),
      segments: 10,
      bar_width: 110.0,
      value_width: 40.0,
      enabled,
      available,
      palette,
    },
    cx,
  )
}
