use ratatui::{
  Frame,
  buffer::{Buffer, CellDiffOption},
  crossterm::event::KeyCode,
  layout::{Alignment, Constraint, Layout, Rect},
  style::{Color, Modifier, Style},
  text::{Line, Span},
  widgets::{List, ListItem, ListState, Paragraph},
};
use rust_i18n::t;
use skyshield_core::app::{
  BUG_REPORT_URL, OLDBOI_URL, SITE_LABEL, SITE_URL, SUPPORT_SAVELIFE_URL, SUPPORT_U24_URL,
  VERSION_LABEL,
};
use skyshield_core::game::{
  Level,
  mission::{MissionConfig, MissionStats},
};
use skyshield_core::settings::Settings;
use std::num::NonZeroU16;

use super::{Screen, custom::CustomSetup, mission_screen, sprites::DisplayMode};

// Footer links share the desktop's localized labels (`menu.*_label`).
pub(super) fn home_links() -> [(String, &'static str); 5] {
  [
    (SITE_LABEL.to_string(), SITE_URL),
    (t!("menu.u24_label").to_string(), SUPPORT_U24_URL),
    (t!("menu.savelife_label").to_string(), SUPPORT_SAVELIFE_URL),
    (t!("menu.oldboi_label").to_string(), OLDBOI_URL),
    (t!("menu.bug_report_label").to_string(), BUG_REPORT_URL),
  ]
}

pub(super) fn draw_splash(
  frame: &mut Frame,
  area: Rect,
  selected: usize,
  stats: &MissionStats,
  mode: DisplayMode,
) {
  let title_lines = vec![Line::styled(
    t!("menu.brand").to_string(),
    Style::default()
      .fg(Color::Cyan)
      .add_modifier(Modifier::BOLD),
  )];

  let title_height = title_lines.len() as u16;
  let chunks = Layout::vertical([
    Constraint::Fill(1),
    Constraint::Length(title_height),
    Constraint::Length(2),
    Constraint::Length(1),
    Constraint::Length(1),
    Constraint::Length((Level::ALL.len() + 4) as u16),
    Constraint::Fill(1),
  ])
  .split(area);
  frame.render_widget(
    Paragraph::new(title_lines).alignment(Alignment::Center),
    chunks[1],
  );
  frame.render_widget(
    Paragraph::new(Span::styled(
      if mode.unicode {
        t!("cli.difficulty_header")
      } else {
        t!("nav.difficulty")
      }
      .to_string(),
      Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
    ))
    .alignment(Alignment::Center),
    chunks[3],
  );
  let menu_columns = Layout::horizontal([
    Constraint::Fill(1),
    Constraint::Length(18),
    Constraint::Fill(1),
  ])
  .split(chunks[5]);
  let mut items = Level::ALL
    .iter()
    .map(|level| {
      let style = if matches!(level, Level::Extreme) {
        Style::default().fg(Color::Red)
      } else {
        Style::default()
      };
      ListItem::new(level.label()).style(style)
    })
    .collect::<Vec<_>>();
  items.push(ListItem::new(t!("level.custom").to_string()).style(Style::default().fg(Color::Cyan)));
  items.push(ListItem::new(""));
  items.push(
    ListItem::new(t!("cli.stats_item", count = stats.totals(None).completed()).to_string())
      .style(Style::default().fg(Color::Green)),
  );
  items.push(
    ListItem::new(t!("cli.settings_title").to_string()).style(Style::default().fg(Color::Blue)),
  );
  let mut state = ListState::default().with_selected(Some(selected));
  frame.render_stateful_widget(
    List::new(items)
      .highlight_symbol(if mode.unicode { "▶ " } else { "> " })
      .highlight_style(Style::default().add_modifier(Modifier::BOLD)),
    menu_columns[1],
    &mut state,
  );
}

pub(super) fn handle_splash_key(
  selected: &mut usize,
  link: &mut Option<usize>,
  settings: &Settings,
  code: KeyCode,
) -> Option<Screen> {
  match code {
    // Tab toggles between the menu and the home links: entering focuses the
    // first link, pressing it again on the last link returns to the menu.
    KeyCode::Tab => {
      *link = match *link {
        None => Some(0),
        Some(current) if current + 1 < home_links().len() => Some(current + 1),
        Some(_) => None,
      };
    }
    _ if link.is_some() => match code {
      KeyCode::Left | KeyCode::Char('h') => {
        *link = Some(link.unwrap().saturating_sub(1));
      }
      KeyCode::Right | KeyCode::Char('l') => {
        *link = Some((link.unwrap() + 1).min(home_links().len() - 1));
      }
      KeyCode::Enter => {
        if let Some(index) = *link {
          open_external(home_links()[index].1);
        }
      }
      _ => {}
    },
    KeyCode::Up | KeyCode::Char('k') => {
      let mut next = selected.saturating_sub(1);
      if next == Level::ALL.len() + 1 {
        next = next.saturating_sub(1);
      }
      *selected = next;
    }
    KeyCode::Down | KeyCode::Char('j') => {
      let mut next = *selected + 1;
      if next == Level::ALL.len() + 1 {
        next += 1;
      }
      *selected = next.min(Level::ALL.len() + 3);
    }
    KeyCode::Enter => {
      if *selected < Level::ALL.len() {
        return Some(mission_screen(MissionConfig::preset(Level::ALL[*selected])));
      } else if *selected == Level::ALL.len() {
        return Some(Screen::CustomSetup(CustomSetup::default()));
      } else if *selected == Level::ALL.len() + 2 {
        return Some(Screen::Stats);
      } else if *selected == Level::ALL.len() + 3 {
        let selected = super::settings::language_index(settings.language);
        return Some(Screen::Settings { selected });
      }
    }
    _ => {}
  }
  None
}

// Terminal adapter of the shared version badge: version text plus a bug-report
// hyperlink, one row above the bottom border so it does not overwrite the frame.
pub(super) fn draw_version_badge(frame: &mut Frame, area: Rect) {
  let label = t!("menu.bug_report_label").to_string();
  let version_width = VERSION_LABEL.len() as u16;
  let bug_width = label.chars().count() as u16;
  let total = version_width + bug_width + 2;
  if area.width < total + 4 || area.height < 4 {
    return;
  }
  let y = area.bottom() - 2;
  let version_x = area.right() - version_width - 2;
  frame.render_widget(
    Paragraph::new(VERSION_LABEL).style(Style::default().fg(Color::DarkGray)),
    Rect::new(version_x, y, version_width, 1),
  );
  let _ = write_link(
    frame.buffer_mut(),
    version_x - bug_width - 2,
    y,
    &label,
    BUG_REPORT_URL,
    Style::default().fg(Color::DarkGray),
  );
}

pub(super) fn draw_home_links(frame: &mut Frame, area: Rect, focused: Option<usize>) {
  if area.width < 30 || area.height < 4 {
    return;
  }
  let y = area.bottom() - 2;
  let mut x = area.x + 2;
  for (index, (label, url)) in home_links().iter().enumerate() {
    let style = match focused {
      Some(focused) if focused == index => Style::default()
        .fg(home_links_focus_color(index))
        .underlined(),
      _ => Style::default().fg(Color::DarkGray),
    };
    if !write_link(frame.buffer_mut(), x, y, label, url, style) {
      break;
    }
    x = x.saturating_add(label.chars().count() as u16 + 2);
  }
}

fn home_links_focus_color(index: usize) -> Color {
  if index == 3 {
    return Color::Yellow;
  }
  if index == 4 {
    return Color::Red;
  }

  Color::Cyan
}

fn write_link(buffer: &mut Buffer, x: u16, y: u16, label: &str, url: &str, style: Style) -> bool {
  let width = label.chars().count() as u16;
  let Some(width) = NonZeroU16::new(width) else {
    return false;
  };
  if y >= buffer.area.height || x.saturating_add(width.get()) > buffer.area.right() {
    return false;
  }
  let Some(cell) = buffer.cell_mut((x, y)) else {
    return false;
  };
  let symbol = format!("\x1b]8;;{url}\x1b\\{label}\x1b]8;;\x1b\\");
  cell.set_symbol(&symbol).set_style(style);
  cell.set_diff_option(CellDiffOption::ForcedWidth(width));
  true
}

// Opens a URL in the system browser; non-fatal on unsupported platforms.
fn open_external(url: &str) {
  #[cfg(target_os = "macos")]
  let mut command = std::process::Command::new("open");
  #[cfg(target_os = "windows")]
  let mut command = std::process::Command::new("cmd");
  #[cfg(all(unix, not(target_os = "macos")))]
  let mut command = std::process::Command::new("xdg-open");

  #[cfg(target_os = "windows")]
  command.args(["/c", "start", "", url]);
  #[cfg(not(target_os = "windows"))]
  command.arg(url);

  let _ = command
    .stdin(std::process::Stdio::null())
    .stdout(std::process::Stdio::null())
    .stderr(std::process::Stdio::null())
    .spawn();
}
