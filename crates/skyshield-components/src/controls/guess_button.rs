use crate::gui_theme::{GuiPalette, accent_soft, border_strong, with_alpha};
use gpui::{
  Div, ElementId, FontWeight, InteractiveElement, ParentElement, Stateful,
  StatefulInteractiveElement as _, Styled, div, px, rgb, rgba,
};

pub struct GuessButtonStyle {
  palette: GuiPalette,
  height: f32,
  winner: bool,
  revealed: bool,
  selected: bool,
  disabled: bool,
  hoverable: bool,
}

impl GuessButtonStyle {
  pub fn new(palette: GuiPalette, height: f32) -> Self {
    Self {
      palette,
      height,
      winner: false,
      revealed: false,
      selected: false,
      disabled: false,
      hoverable: true,
    }
  }

  pub fn winner(mut self, winner: bool) -> Self {
    self.winner = winner;
    self
  }

  pub fn revealed(mut self, revealed: bool) -> Self {
    self.revealed = revealed;
    self
  }

  pub fn selected(mut self, selected: bool) -> Self {
    self.selected = selected;
    self
  }

  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }

  pub fn hoverable(mut self, hoverable: bool) -> Self {
    self.hoverable = hoverable;
    self
  }
}

pub fn guess_button(
  id: impl Into<ElementId>,
  number: u8,
  style: GuessButtonStyle,
) -> Stateful<Div> {
  let interactive = !style.disabled && !style.winner && !style.revealed;
  let border = if style.winner {
    rgb(style.palette.win)
  } else if style.revealed {
    rgb(style.palette.hot)
  } else if style.selected && !style.disabled {
    rgb(style.palette.foreground)
  } else {
    rgba(border_strong(style.palette.accent))
  };
  let background = if style.winner {
    rgba(with_alpha(style.palette.win, 0x2E))
  } else if style.revealed {
    rgba(with_alpha(style.palette.hot, 0x2E))
  } else {
    rgb(style.palette.surface)
  };
  let text = if style.winner {
    style.palette.win
  } else if style.revealed {
    style.palette.hot
  } else {
    style.palette.foreground
  };
  let mut button = div()
    .id(id)
    .h(px(style.height))
    .rounded(px(12.0))
    .border_1()
    .border_color(border)
    .bg(background)
    .flex()
    .items_center()
    .justify_center()
    .text_size(px(22.0))
    .font_weight(FontWeight::EXTRA_BOLD)
    .text_color(rgb(text))
    .child(number.to_string());
  if style.disabled && !style.winner && !style.revealed {
    button = button.opacity(0.55);
  }
  if interactive {
    button = button
      .cursor_pointer()
      .active(|s| s.bg(rgba(accent_soft(style.palette.accent))));
    if style.hoverable {
      button = button.hover(|s| {
        s.border_color(rgb(style.palette.accent))
          .bg(rgba(accent_soft(style.palette.accent)))
      });
    }
  }
  button
}
