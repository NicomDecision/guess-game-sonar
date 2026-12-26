use ratatui::{
  Frame,
  crossterm::event::KeyCode,
  layout::{Alignment, Constraint, Layout, Rect},
  style::{Color, Modifier, Style},
  text::Line,
  widgets::{Block, Borders, Cell, Clear, Paragraph, Row, Table, Wrap},
};
use rust_i18n::t;
use skyshield_core::achievements::{AchievementId, Achievements};
use skyshield_core::game::{
  CUSTOM_KEY, Level,
  mission::{MissionStats, MissionTotals},
};
use skyshield_core::settings::write_json_reset;
use std::path::Path;

use super::{mission, popup_rect, sprites::DisplayMode};

pub(super) fn handle_stats_key(code: KeyCode, confirm_reset: &mut bool, scroll: &mut usize) {
  match code {
    KeyCode::Char('r') | KeyCode::Char('R') => *confirm_reset = true,
    KeyCode::Up => *scroll = scroll.saturating_sub(1),
    KeyCode::Down => *scroll = (*scroll + 1).min(AchievementId::ALL.len() - 1),
    _ => {}
  }
}

pub(super) fn handle_reset_key(
  code: KeyCode,
  stats: &mut MissionStats,
  achievements: &mut Achievements,
  path: Option<&Path>,
) -> bool {
  if !matches!(
    code,
    KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter
  ) {
    return false;
  }
  *stats = MissionStats::default();
  if let Some(path) = path {
    write_json_reset(path, stats);
  }
  achievements.reset();
  true
}

pub(super) fn draw_reset_confirm(frame: &mut Frame, mode: DisplayMode) {
  let popup = popup_rect(frame.area(), 50, 7);
  frame.render_widget(Clear, popup);
  let text = format!(
    "{}\n\nEnter: {}  Esc: {}",
    t!("stats.reset_body"),
    t!("stats.reset_confirm"),
    t!("common.cancel")
  );
  frame.render_widget(
    Paragraph::new(text).wrap(Wrap { trim: true }).block(
      Block::default()
        .title(t!("stats.reset_title").to_string())
        .borders(Borders::ALL)
        .border_set(mode.border_set()),
    ),
    popup,
  );
}

pub(super) fn notification_cue(
  previous: &mut Option<AchievementId>,
  current: Option<AchievementId>,
  effects_enabled: bool,
) -> bool {
  let play = current.is_some() && current != *previous && effects_enabled;
  *previous = current;
  play
}

pub(super) fn achievement_name(id: AchievementId, achievements: &Achievements) -> String {
  if id.is_secret() && !achievements.is_unlocked(id) {
    return t!("achievements.secret.name").to_string();
  }
  let key = format!("achievements.{}.name", id.id());
  t!(&key).to_string()
}

pub(super) fn draw_achievements(
  frame: &mut Frame,
  stats: &MissionStats,
  achievements: &Achievements,
  scroll: usize,
  mode: DisplayMode,
) {
  let area = frame.area();
  frame.render_widget(Clear, area);
  let short = area.height <= 14;
  if short && scroll == 0 {
    draw_stats(frame, area, stats, mode, true);
    return;
  }
  let achievement_area = if short {
    area
  } else {
    let chunks = Layout::vertical([Constraint::Length(12), Constraint::Min(0)]).split(area);
    draw_stats(frame, chunks[0], stats, mode, false);
    chunks[1]
  };
  let block = Block::default()
    .title(format!(
      "{} {}",
      t!("achievements.title"),
      if mode.unicode { "[↑↓]" } else { "[^v]" }
    ))
    .borders(Borders::ALL)
    .border_set(mode.border_set());
  let inner = block.inner(achievement_area);
  frame.render_widget(block, achievement_area);
  let lines = AchievementId::ALL
    .iter()
    .skip(if short { scroll - 1 } else { scroll })
    .map(|&id| {
      let marker = if achievements.is_unlocked(id) {
        "[x]"
      } else {
        "[ ]"
      };
      Line::from(format!("{marker} {}", achievement_name(id, achievements)))
    })
    .collect::<Vec<_>>();
  frame.render_widget(Paragraph::new(lines), inner);
}

pub(super) fn draw_achievement_notification(
  frame: &mut Frame,
  id: AchievementId,
  mode: DisplayMode,
) {
  let area = frame.area();
  let popup = Rect::new(area.x, area.y, area.width.min(50), area.height.min(3));
  frame.render_widget(Clear, popup);
  let block = Block::default()
    .title(t!("achievements.unlocked").to_string())
    .borders(Borders::ALL)
    .border_set(mode.border_set());
  let key = format!("achievements.{}.name", id.id());
  let label = t!(&key).to_string();
  frame.render_widget(Paragraph::new(label).block(block), popup);
}

// Colour-coded table view of per-mission and overall statistics, in a wider
// modal so columns stay aligned instead of wrapping onto the wrong row.
pub(super) fn draw_stats(
  frame: &mut Frame,
  area: Rect,
  stats: &MissionStats,
  mode: DisplayMode,
  short: bool,
) {
  let header = Row::new(vec![
    Cell::from(""),
    Cell::from(t!("cli.stats_col_played").to_string()),
    Cell::from(t!("cli.stats_col_won").to_string()),
    Cell::from(t!("cli.stats_col_rate").to_string()),
    Cell::from(t!("cli.stats_col_best").to_string()),
    Cell::from(t!("cli.stats_col_hits").to_string()),
  ])
  .style(
    Style::default()
      .fg(Color::DarkGray)
      .add_modifier(Modifier::BOLD),
  );

  let mut rows = vec![stat_row(
    t!("cli.stats_total").as_ref(),
    stats.totals(None),
    mode,
    true,
  )];
  for level in Level::ALL {
    rows.push(stat_row(
      &level.label(),
      stats.totals(Some(level.stat_key())),
      mode,
      false,
    ));
  }
  rows.push(stat_row(
    t!("level.custom").as_ref(),
    stats.totals(Some(CUSTOM_KEY)),
    mode,
    false,
  ));

  let popup = popup_rect(area, 58, rows.len() as u16 + 6);
  frame.render_widget(Clear, popup);
  let title = if short {
    format!(
      "{}  {} {}",
      t!("stats.title"),
      if mode.unicode { "[↓]" } else { "[v]" },
      t!("achievements.title")
    )
  } else {
    t!("stats.title").to_string()
  };
  let block = Block::default()
    .title(title)
    .borders(Borders::ALL)
    .border_set(mode.border_set());
  let inner = block.inner(popup);
  frame.render_widget(block, popup);

  let chunks = Layout::vertical([
    Constraint::Min(0),
    Constraint::Length(1),
    Constraint::Length(1),
  ])
  .split(inner);
  let table_area = chunks[0];
  let help_area = chunks[2];

  let table = Table::new(
    rows,
    [
      Constraint::Min(14),
      Constraint::Length(8),
      Constraint::Length(8),
      Constraint::Length(8),
      Constraint::Length(8),
      Constraint::Min(8),
    ],
  )
  .header(header)
  .column_spacing(2);
  frame.render_widget(table, table_area);
  frame.render_widget(
    Paragraph::new(t!("cli.stats_help").to_string())
      .alignment(Alignment::Center)
      .style(Style::default().fg(Color::DarkGray)),
    help_area,
  );
}

// One stats table row: mission name plus aligned figures, coloured by status.
fn stat_row(name: &str, totals: MissionTotals, mode: DisplayMode, total: bool) -> Row<'static> {
  let best = totals
    .best_attempts
    .map_or_else(|| "-".to_string(), |n| n.to_string());
  let hits = mode.target_symbol(mission::TargetStatus::Hit(0));
  let best_hits = totals
    .best_hits
    .map_or_else(|| String::from("-"), |(h, t)| format!("{h}/{t}"));
  let rate = format!("{:.1}%", totals.win_rate());
  let name_style = if total {
    Style::default()
      .fg(Color::Cyan)
      .add_modifier(Modifier::BOLD)
  } else {
    Style::default()
  };
  Row::new(vec![
    Cell::from(name.to_string()).style(name_style),
    Cell::from(totals.completed().to_string()),
    Cell::from(totals.won.to_string()).style(Style::default().fg(Color::Green)),
    Cell::from(rate).style(Style::default().fg(rate_color(totals.win_rate()))),
    Cell::from(best),
    Cell::from(format!("{hits} {} ({best_hits})", totals.hits))
      .style(Style::default().fg(Color::Yellow)),
  ])
}

fn rate_color(rate: f64) -> Color {
  if rate >= 75.0 {
    Color::Green
  } else if rate >= 40.0 {
    Color::Yellow
  } else if rate > 0.0 {
    Color::Red
  } else {
    Color::DarkGray
  }
}
