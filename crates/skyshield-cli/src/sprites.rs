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
          let mut label_spans = Vec::new();
          for (index, &status) in statuses.iter().enumerate() {
            if index != 0 {
              label_spans.push(Span::raw(" "));
            }
            let color = match status {
              TargetStatus::Hit(_) => Color::Cyan,
              TargetStatus::Active(_) => Color::Yellow,
              TargetStatus::Pending(_) => Color::DarkGray,
            };
            let symbol = self.target_symbol(status);
            // Centre the glyph under its 10-cell sprite column.
            let pad = (SPRITE_WIDTH - 1) / 2;
            label_spans.push(Span::styled(
              format!("{}{symbol}", " ".repeat(pad)),
              Style::default().fg(color),
            ));
          }
          let labels = Line::from(label_spans);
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
    // Detailed ASCII sprites when the terminal has room; otherwise compact badges.
    if !self.unicode {
      let ascii_columns = (width + 1) / (ASCII_WIDTH + 1);
      if ascii_columns > 0 {
        return targets
          .chunks(ascii_columns)
          .take(rows)
          .flat_map(|group| self.ascii_rows(group))
          .collect();
      }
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

  fn ascii_rows(self, group: &[TargetStatus]) -> Vec<Line<'static>> {
    let mut lines = Vec::with_capacity(ASCII_HEIGHT + 1);
    for row in 0..ASCII_HEIGHT {
      let mut spans = Vec::new();
      for (index, &status) in group.iter().enumerate() {
        if index != 0 {
          spans.push(Span::raw(" "));
        }
        let sprite = ascii_sprite(status);
        spans.push(Span::styled(
          sprite[row].to_string(),
          self.sprite_style(status),
        ));
      }
      lines.push(Line::from(spans));
    }

    // Status legend line under the row of sprites.
    let mut spans = Vec::new();
    for (index, &status) in group.iter().enumerate() {
      if index != 0 {
        spans.push(Span::raw(" "));
      }
      let symbol = ascii_symbol(status);
      let pad = (ASCII_WIDTH - symbol.len()) / 2;
      spans.push(Span::styled(
        format!("{}{symbol}", " ".repeat(pad)),
        self.sprite_style(status),
      ));
    }
    lines.push(Line::from(spans));
    lines
  }

  fn sprite_style(self, status: TargetStatus) -> Style {
    if self.color {
      Style::default().fg(ascii_status_color(status))
    } else {
      Style::default()
    }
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

fn ascii_status_color(status: TargetStatus) -> Color {
  match status {
    TargetStatus::Hit(_) => Color::Cyan,
    TargetStatus::Active(_) => Color::Yellow,
    TargetStatus::Pending(_) => Color::DarkGray,
  }
}

const ASCII_WIDTH: usize = 9;
const ASCII_HEIGHT: usize = 5;

type AsciiSprite = [&'static str; ASCII_HEIGHT];

// Radar-target silhouettes rendered in plain ASCII. Each row is ASCII_WIDTH
// columns; ' ' is blank, everything else marks the silhouette.
fn ascii_sprite(status: TargetStatus) -> &'static AsciiSprite {
  match status {
    TargetStatus::Hit(_) => &ASCII_HIT,
    TargetStatus::Active(_) => &ASCII_ACTIVE,
    TargetStatus::Pending(_) => &ASCII_PENDING,
  }
}

const ASCII_PENDING: AsciiSprite = [
  "   .:.   ",
  "  .:::.  ",
  "..:::::..",
  "  .:::.  ",
  "   .:.   ",
];

const ASCII_ACTIVE: AsciiSprite = [
  "  .----. ",
  " /      \\",
  "(   <>   )",
  " \\      /",
  "  '----' ",
];

const ASCII_HIT: AsciiSprite = [
  "\\       /",
  " \\  X  / ",
  "  ( # )  ",
  " /  X  \\",
  "/       \\",
];

const SPRITE_WIDTH: usize = 10;
const SPRITE_HEIGHT: usize = 10;
type Sprite = [[Option<String>; SPRITE_WIDTH]; SPRITE_HEIGHT];

#[derive(Deserialize)]
struct Sheet {
  sprites: HashMap<String, Sprite>,
}

static SHEET: LazyLock<Option<Sheet>> = LazyLock::new(|| {
  serde_json::from_str(include_str!("../assets/neboshchyt/terminal/sprites.json")).ok()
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
