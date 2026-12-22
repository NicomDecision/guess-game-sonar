use ratatui::{
  style::{Color, Style},
  symbols::border,
  text::{Line, Span},
};
use serde::Deserialize;
use std::{collections::HashMap, sync::LazyLock};

use super::mission::TargetStatus;

#[derive(Clone, Copy)]
pub(super) struct DisplayMode {
  pub(super) unicode: bool,
  pub(super) color: bool,
  truecolor: bool,
  indexed: bool,
}

impl DisplayMode {
  pub(super) fn detect() -> Self {
    let term = std::env::var("TERM").unwrap_or_default();
    let locale = ["LC_ALL", "LC_CTYPE", "LANG"]
      .into_iter()
      .find_map(|key| std::env::var(key).ok().filter(|value| !value.is_empty()))
      .unwrap_or_default()
      .to_ascii_lowercase();
    let color =
      term != "dumb" && !std::env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty());
    Self {
      unicode: locale.contains("utf-8") || locale.contains("utf8"),
      color,
      truecolor: std::env::var("COLORTERM")
        .is_ok_and(|value| matches!(value.as_str(), "truecolor" | "24bit")),
      indexed: term.contains("256color"),
    }
  }

  #[cfg(test)]
  pub(super) fn for_test(rich: bool) -> Self {
    Self {
      unicode: rich,
      color: rich,
      truecolor: rich,
      indexed: false,
    }
  }

  pub(super) fn border_set(self) -> border::Set<'static> {
    if self.unicode {
      border::PLAIN
    } else {
      border::Set {
        top_left: "+",
        top_right: "+",
        bottom_left: "+",
        bottom_right: "+",
        vertical_left: "|",
        vertical_right: "|",
        horizontal_top: "-",
        horizontal_bottom: "-",
      }
    }
  }

  pub(super) fn target_symbol(self, status: TargetStatus) -> &'static str {
    if self.unicode && self.color {
      match status {
        TargetStatus::Hit(_) => "✹",
        TargetStatus::Active(_) => "▲",
        TargetStatus::Pending(_) => "△",
      }
    } else {
      ascii_symbol(status)
    }
  }

  pub(super) fn target_lines(
    self,
    targets: &[TargetStatus],
    width: u16,
    rows: usize,
  ) -> Vec<Line<'static>> {
    let width = usize::from(width);
    let columns = (width + 1) / (SPRITE_WIDTH + 1);
    if self.unicode
      && self.color
      && (self.truecolor || self.indexed)
      && width >= 32
      && rows >= targets.len().div_ceil(columns) * (SPRITE_HEIGHT / 2 + 1)
      && let Some(sprites) = targets
        .iter()
        .copied()
        .map(sprite)
        .collect::<Option<Vec<_>>>()
    {
      return sprites
        .chunks(columns)
        .zip(targets.chunks(columns))
        .flat_map(|(group, statuses)| {
          let labels = Line::from(
            statuses
              .iter()
              .map(|&status| format!("   {}     ", ascii_symbol(status)))
              .collect::<String>(),
          );
          (0..SPRITE_HEIGHT)
            .step_by(2)
            .map(move |y| {
              let mut spans = Vec::new();
              for (index, sprite) in group.iter().enumerate() {
                if index != 0 {
                  spans.push(Span::raw(" "));
                }
                for x in 0..SPRITE_WIDTH {
                  let top = sprite[y][x].as_deref().and_then(|pixel| self.pixel(pixel));
                  let bottom = sprite[y + 1][x]
                    .as_deref()
                    .and_then(|pixel| self.pixel(pixel));
                  let (glyph, fg, bg) = match (top, bottom) {
                    (None, None) => (" ", Color::Reset, Color::Reset),
                    (None, Some(bottom)) => ("▄", bottom, Color::Reset),
                    (Some(top), bottom) => ("▀", top, bottom.unwrap_or(Color::Reset)),
                  };
                  spans.push(Span::styled(glyph, Style::default().fg(fg).bg(bg)));
                }
              }
              Line::from(spans)
            })
            .chain(std::iter::once(labels))
        })
        .collect();
    }
    let columns = ((width + 1) / 4).max(1);
    targets
      .chunks(columns)
      .take(rows)
      .map(|group| {
        let mut spans = Vec::new();
        for &status in group {
          let color = match status {
            TargetStatus::Hit(_) => Color::Cyan,
            TargetStatus::Active(_) => Color::Yellow,
            TargetStatus::Pending(_) => Color::DarkGray,
          };
          spans.push(Span::styled(
            self.target_symbol(status),
            Style::default().fg(color),
          ));
          spans.push(Span::raw(" "));
        }
        Line::from(spans)
      })
      .collect()
  }

  fn pixel(self, hex: &str) -> Option<Color> {
    let rgb = u32::from_str_radix(hex.strip_prefix('#')?, 16).ok()?;
    let (r, g, b) = ((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8);
    let cube = |n: u8| ((u16::from(n) * 5 + 127) / 255) as u8;
    Some(if self.truecolor {
      Color::Rgb(r, g, b)
    } else {
      Color::Indexed(16 + cube(r) * 36 + cube(g) * 6 + cube(b))
    })
  }
}

fn ascii_symbol(status: TargetStatus) -> &'static str {
  match status {
    TargetStatus::Hit(_) => "[X]",
    TargetStatus::Active(_) => "[>]",
    TargetStatus::Pending(_) => "[.]",
  }
}

const SPRITE_WIDTH: usize = 10;
const SPRITE_HEIGHT: usize = 10;
type Sprite = [[Option<String>; SPRITE_WIDTH]; SPRITE_HEIGHT];

#[derive(Deserialize)]
struct Sheet {
  sprites: HashMap<String, Sprite>,
}

static SHEET: LazyLock<Option<Sheet>> = LazyLock::new(|| {
  serde_json::from_str(include_str!(
    "../../assets/neboshchyt/terminal/sprites.json"
  ))
  .ok()
});

fn sprite(status: TargetStatus) -> Option<&'static Sprite> {
  let sheet = SHEET.as_ref()?;
  match status {
    TargetStatus::Hit(id) => sheet.sprites.get(&format!("target_hit_{:02}", id + 1)),
    TargetStatus::Active(model) => sheet
      .sprites
      .get(&format!("target_active_{:02}", model + 1)),
    TargetStatus::Pending(model) => sheet.sprites.get(&format!("target_dim_{:02}", model + 1)),
  }
}
