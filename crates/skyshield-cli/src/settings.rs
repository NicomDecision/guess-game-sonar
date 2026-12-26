use ratatui::{
  Frame,
  crossterm::event::KeyCode,
  layout::{Alignment, Rect},
  style::{Color, Modifier, Style},
  text::{Line, Span},
  widgets::{Block, Borders, Clear, Paragraph, Wrap},
};
use rust_i18n::t;
use skyshield_core::settings::Settings;
use skyshield_locales::{self as i18n, Lang};
use std::path::Path;

use super::{popup_rect, sprites::DisplayMode};

pub(super) const EFFECTS_SETTING: usize = Lang::ALL.len() + 1;
pub(super) const AMBIENT_SETTING: usize = EFFECTS_SETTING + 1;
pub(super) const AMBIENT_TRACK_SETTING: usize = AMBIENT_SETTING + 1;

pub(super) fn language_index(language: Option<Lang>) -> usize {
  language
    .and_then(|lang| Lang::ALL.iter().position(|candidate| *candidate == lang))
    .map(|index| index + 1)
    .unwrap_or(0)
}

pub(super) fn draw_settings(
  frame: &mut Frame,
  area: Rect,
  selected: usize,
  settings: &Settings,
  mode: DisplayMode,
) {
  let mut options: Vec<String> = std::iter::once(t!("cli.language_follow").to_string())
    .chain(Lang::ALL.iter().map(|lang| cli_language_label(*lang)))
    .collect();
  for (label, enabled, volume) in [
    (
      t!("settings.sound_effects"),
      settings.audio_enabled,
      settings.effects_volume,
    ),
    (
      t!("settings.ambient_sound"),
      settings.ambient_sound,
      settings.music_volume,
    ),
  ] {
    let mark = if enabled { "[x]" } else { "[ ]" };
    options.push(format!("{mark} {label} · {}%", volume.min(100)));
  }
  options.push(format!(
    "{}: {}",
    t!("settings.ambient_track"),
    skyshield_core::settings::ambient_track_label(settings.ambient_track)
  ));
  let current = language_index(settings.language);
  let help = t!("cli.settings_help")
    .lines()
    .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
    .collect::<Vec<_>>()
    .join("\n");
  let width = area.width.min(54).saturating_sub(2) as usize;
  let help_height: usize = help
    .lines()
    .map(|line| {
      let mut rows = 1;
      let mut used = 0;
      for word in line.split_whitespace() {
        let len = Line::from(word).width();
        if used > 0 && used + 1 + len > width {
          rows += 1;
          used = 0;
        }
        if width > 0 && len > width {
          rows += (len - 1) / width;
          used = (len - 1) % width + 1;
        } else {
          used += usize::from(used > 0) + len;
        }
      }
      rows
    })
    .sum();
  let full_height = options.len() + help_height + 5;
  let popup = popup_rect(area, 54, full_height.min(u16::MAX as usize) as u16);
  let inner = popup.height.saturating_sub(2) as usize;
  let help_rows = help_height.min(inner.saturating_sub(1));
  let compact = inner < full_height - 2;
  let option_rows = if compact {
    inner.saturating_sub(help_rows)
  } else {
    options.len()
  };
  let start = selected.saturating_add(1).saturating_sub(option_rows);
  let mut lines = Vec::new();
  if !compact {
    lines.push(Line::from(
      t!("cli.settings_current", language = language_label(settings)).to_string(),
    ));
    lines.push(Line::from(""));
  }
  for (index, label) in options.iter().enumerate().skip(start).take(option_rows) {
    let style = if index == selected {
      Style::default()
        .fg(Color::Yellow)
        .add_modifier(Modifier::BOLD)
    } else {
      Style::default()
    };
    let mark = if index == selected {
      ">"
    } else if index == current {
      "*"
    } else {
      " "
    };
    lines.push(Line::from(Span::styled(format!("{mark} {label}"), style)));
  }
  if !compact {
    lines.push(Line::from(""));
  }
  frame.render_widget(Clear, popup);
  frame.render_widget(
    Block::default()
      .title(t!("cli.settings_title").to_string())
      .borders(Borders::ALL)
      .border_set(mode.border_set()),
    popup,
  );
  let content = Rect::new(
    popup.x.saturating_add(1),
    popup.y.saturating_add(1),
    popup.width.saturating_sub(2),
    popup.height.saturating_sub(2),
  );
  let help_area = Rect::new(
    content.x,
    content.bottom().saturating_sub(help_rows as u16),
    content.width,
    help_rows as u16,
  );
  let options_area = Rect::new(
    content.x,
    content.y,
    content.width,
    content.height.saturating_sub(help_rows as u16),
  );
  frame.render_widget(
    Paragraph::new(lines).alignment(Alignment::Center),
    options_area,
  );
  frame.render_widget(
    Paragraph::new(help)
      .alignment(Alignment::Center)
      .wrap(Wrap { trim: true }),
    help_area,
  );
}

pub(super) fn handle_settings_key(
  selected: &mut usize,
  settings: &mut Settings,
  settings_path: Option<&Path>,
  code: KeyCode,
) -> bool {
  match code {
    KeyCode::Up | KeyCode::Char('k') => *selected = selected.saturating_sub(1),
    KeyCode::Down | KeyCode::Char('j') => *selected = (*selected + 1).min(AMBIENT_TRACK_SETTING),
    KeyCode::Left | KeyCode::Right
      if matches!(
        *selected,
        EFFECTS_SETTING | AMBIENT_SETTING | AMBIENT_TRACK_SETTING
      ) =>
    {
      if *selected == AMBIENT_TRACK_SETTING {
        settings.ambient_track = settings.ambient_track.step(code == KeyCode::Right);
      } else {
        settings.adjust_volume(*selected == AMBIENT_SETTING, code == KeyCode::Right);
      }
      if let Some(path) = settings_path {
        settings.save(path);
      }
    }
    KeyCode::Enter => {
      let mut return_to_splash = false;
      match *selected {
        EFFECTS_SETTING => settings.audio_enabled = !settings.audio_enabled,
        AMBIENT_SETTING => settings.ambient_sound = !settings.ambient_sound,
        AMBIENT_TRACK_SETTING => settings.ambient_track = settings.ambient_track.step(true),
        index => {
          settings.language = index
            .checked_sub(1)
            .and_then(|index| Lang::ALL.get(index))
            .copied();
          i18n::apply(settings.language);
          return_to_splash = true;
        }
      }
      if let Some(path) = settings_path {
        settings.save(path);
      }
      return return_to_splash;
    }
    _ => {}
  }
  false
}

fn language_label(settings: &Settings) -> String {
  match settings.language {
    None => t!("cli.language_follow").to_string(),
    Some(lang) => cli_language_label(lang),
  }
}

fn cli_language_label(lang: Lang) -> String {
  match lang {
    Lang::En => t!("cli.language_en").to_string(),
    Lang::Uk => t!("cli.language_uk").to_string(),
    Lang::Fr => t!("cli.language_fr").to_string(),
    Lang::Es => t!("cli.language_es").to_string(),
    Lang::Pl => t!("cli.language_pl").to_string(),
  }
}
