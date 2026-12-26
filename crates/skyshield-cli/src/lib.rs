use ratatui::{
  Frame,
  buffer::{Buffer, CellDiffOption},
  crossterm::{
    event::{self, DisableFocusChange, EnableFocusChange, Event, KeyCode, KeyEventKind},
    execute,
  },
  layout::{Alignment, Constraint, Layout, Rect},
  style::{Color, Modifier, Style},
  text::{Line, Span},
  widgets::{Block, Borders, Cell, Clear, List, ListItem, ListState, Paragraph, Row, Table, Wrap},
};
rust_i18n::i18n!("", backend = skyshield_locales::shared_backend());

use rust_i18n::t;
use skyshield_core::achievements::{AchievementId, Achievements, path_for_stats};
use skyshield_core::app::{
  BUG_REPORT_URL, OLDBOI_URL, SITE_LABEL, SITE_URL, SUPPORT_SAVELIFE_URL, SUPPORT_U24_URL,
  VERSION_LABEL,
};
use skyshield_core::audio::{Audio, Cue};
use skyshield_core::game::{
  CUSTOM_KEY, Level,
  mission::{MissionConfig, MissionStats, Outcome, Phase, mission_stats_path},
};
use skyshield_core::settings::{Settings, default_settings_path, write_json_reset};
use skyshield_locales::{self as i18n, Lang};
use std::{
  io::IsTerminal,
  num::NonZeroU16,
  time::{Duration, Instant},
};

mod custom;
mod mission;
mod sprites;

use self::{custom::CustomSetup, mission::Mission, sprites::DisplayMode};

const EFFECTS_SETTING: usize = Lang::ALL.len() + 1;
const AMBIENT_SETTING: usize = EFFECTS_SETTING + 1;
const AMBIENT_TRACK_SETTING: usize = AMBIENT_SETTING + 1;

/// How long the cold-start loading screen lingers before revealing the menu.
const LOAD_MS: u64 = 1200;

// Footer links share the desktop's localized labels (`menu.*_label`).
fn home_links() -> [(String, &'static str); 5] {
  [
    (SITE_LABEL.to_string(), SITE_URL),
    (t!("menu.u24_label").to_string(), SUPPORT_U24_URL),
    (t!("menu.savelife_label").to_string(), SUPPORT_SAVELIFE_URL),
    (t!("menu.oldboi_label").to_string(), OLDBOI_URL),
    (t!("menu.bug_report_label").to_string(), BUG_REPORT_URL),
  ]
}

enum KeyAction {
  Continue,
  Play(Cue),
  Quit,
}

enum Screen {
  Loading(Instant),
  Splash {
    selected: usize,
    link: Option<usize>,
  },
  Mission(Box<Mission>),
  Stats,
  CustomSetup(CustomSetup),
  Settings {
    selected: usize,
  },
}

pub fn run(initial_level: Option<Level>) -> std::io::Result<()> {
  if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
    return Err(std::io::ErrorKind::NotConnected.into());
  }
  let mut terminal = ratatui::try_init().inspect_err(|_| ratatui::restore())?;
  let _ = execute!(terminal.backend_mut(), EnableFocusChange);
  let result = run_interactive(&mut terminal, initial_level);
  let _ = execute!(terminal.backend_mut(), DisableFocusChange);
  ratatui::restore();
  result
}

fn run_interactive(
  terminal: &mut ratatui::DefaultTerminal,
  initial_level: Option<Level>,
) -> std::io::Result<()> {
  let mode = DisplayMode::detect();
  let stats_path = mission_stats_path();
  let mut stats = stats_path
    .as_deref()
    .map(MissionStats::load)
    .unwrap_or_default();
  let mut achievements = Achievements::new(stats_path.as_deref().map(path_for_stats), &stats);
  achievements.record_launch();
  let mut achievement_scroll = 0usize;
  let settings_path = default_settings_path();
  let mut settings = settings_path
    .as_deref()
    .map(Settings::load)
    .unwrap_or_default();
  i18n::apply(settings.language);
  let mut screen = initial_level.map_or(Screen::Loading(Instant::now()), |level| {
    mission_screen(MissionConfig::preset(level))
  });

  let mut confirm_quit = false;
  let mut confirm_reset = false;
  let mut focused = true;
  let mut audio = Audio::default();
  let mut previous_notification = None;

  loop {
    audio.set_volumes(settings.music_volume, settings.effects_volume);
    audio.set_enabled(focused && (settings.audio_enabled || settings.ambient_sound));
    audio.set_ambient_track(settings.ambient_track);
    audio.set_ambient(focused && settings.ambient_sound);
    if let Screen::Mission(mission) = &mut screen {
      let previous = mission.state.phase();
      mission.state.tick(Instant::now());
      achievements.observe_mission(&mission.state);
      mission.record(&mut stats, stats_path.as_deref());
      if settings.audio_enabled
        && let Some(cue) = mission.result_cue(previous)
      {
        audio.play(cue);
      }
    }
    if let Screen::Loading(started) = &screen
      && started.elapsed() >= Duration::from_millis(LOAD_MS)
    {
      screen = Screen::Splash {
        selected: 0,
        link: None,
      };
    }
    let notification = achievements.notification(Instant::now());
    if notification_cue(
      &mut previous_notification,
      notification,
      focused && settings.audio_enabled,
    ) {
      audio.play(Cue::Achievement);
    }
    terminal.draw(|frame| {
      draw(frame, &screen, &stats, &settings, mode, confirm_quit);
      if matches!(screen, Screen::Stats) && !confirm_quit {
        draw_achievements(frame, &stats, &achievements, achievement_scroll, mode);
      }
      if let Some(id) = notification {
        draw_achievement_notification(frame, id, mode);
      }
      if confirm_reset {
        draw_reset_confirm(frame, mode);
      }
    })?;

    if !event::poll(Duration::from_millis(80))? {
      continue;
    }
    let key = match event::read()? {
      Event::FocusLost => {
        focused = false;
        continue;
      }
      Event::FocusGained => {
        focused = true;
        continue;
      }
      Event::Key(key) if key.kind == KeyEventKind::Press => key,
      _ => continue,
    };
    if matches!(screen, Screen::Loading(_)) {
      screen = Screen::Splash {
        selected: 0,
        link: None,
      };
      continue;
    }
    if confirm_reset {
      if handle_reset_key(
        key.code,
        &mut stats,
        &mut achievements,
        stats_path.as_deref(),
      ) {
        previous_notification = None;
      }
      confirm_reset = false;
    } else if confirm_quit {
      match key.code {
        KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
          break;
        }
        _ => {
          confirm_quit = false;
          if let Screen::Mission(mission) = &mut screen {
            mission.state.resume(Instant::now());
          }
        }
      }
    } else if key.code == KeyCode::Esc {
      match &mut screen {
        Screen::Splash { link: Some(_), .. } => {
          if let Screen::Splash { link, .. } = &mut screen {
            *link = None;
          }
        }
        Screen::Stats | Screen::CustomSetup(_) | Screen::Settings { .. } => {
          screen = Screen::Splash {
            selected: 0,
            link: None,
          };
        }
        Screen::Mission(mission) => {
          let previous = mission.state.phase();
          mission.state.pause(Instant::now());
          if settings.audio_enabled
            && let Some(cue) = mission.result_cue(previous)
          {
            audio.play(cue);
          }
          confirm_quit = true;
        }
        Screen::Splash { .. } => confirm_quit = true,
        Screen::Loading(_) => {}
      }
    } else {
      if matches!(screen, Screen::Stats) {
        handle_stats_key(key.code, &mut confirm_reset, &mut achievement_scroll);
      }
      let action = handle_key(
        &mut screen,
        &mut stats,
        &mut settings,
        stats_path.as_deref(),
        settings_path.as_deref(),
        key.code,
      );
      if let Screen::Mission(mission) = &screen {
        achievements.observe_mission(&mission.state);
        if matches!(mission.state.phase(), Phase::Finished(_))
          && let Some(path) = stats_path.as_deref()
        {
          stats.save(path);
        }
      }
      match action {
        KeyAction::Quit => break,
        KeyAction::Play(cue) if settings.audio_enabled => audio.play(cue),
        _ => {}
      }
    }
  }
  Ok(())
}

// Cold-start intro: brand plus an animated progress bar that fills over LOAD_MS.
// The next key press or the timer advances to the menu.
fn draw_loading(frame: &mut Frame, area: Rect, started: Instant) {
  let elapsed = started.elapsed().as_millis() as u64;
  let total = LOAD_MS.max(1);
  let width = 24usize;
  let filled = ((elapsed * width as u64) / total).min(width as u64) as usize;
  let bar = format!("[{}{}]", "#".repeat(filled), "-".repeat(width - filled));

  let lines = vec![
    Line::from(""),
    Line::styled(
      t!("menu.brand").to_string(),
      Style::default()
        .fg(Color::Cyan)
        .add_modifier(Modifier::BOLD),
    )
    .alignment(Alignment::Center),
    Line::from(""),
    Line::styled(bar, Style::default().fg(Color::DarkGray)).alignment(Alignment::Center),
    Line::styled(
      t!("cli.loading").to_string(),
      Style::default().fg(Color::DarkGray),
    )
    .alignment(Alignment::Center),
  ];
  let chunk = Layout::vertical([
    Constraint::Fill(1),
    Constraint::Length(lines.len() as u16),
    Constraint::Fill(1),
  ])
  .split(area);
  frame.render_widget(Paragraph::new(lines), chunk[1]);
}

fn draw(
  frame: &mut Frame,
  screen: &Screen,
  stats: &MissionStats,
  settings: &Settings,
  mode: DisplayMode,
  confirm_quit: bool,
) {
  let area = frame.area();
  match screen {
    Screen::Loading(started) => draw_loading(frame, area, *started),
    Screen::Splash { selected, .. } => {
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
      items.push(
        ListItem::new(t!("level.custom").to_string()).style(Style::default().fg(Color::Cyan)),
      );
      items.push(ListItem::new(""));
      items.push(
        ListItem::new(t!("cli.stats_item", count = stats.totals(None).completed()).to_string())
          .style(Style::default().fg(Color::Green)),
      );
      items.push(
        ListItem::new(t!("cli.settings_title").to_string()).style(Style::default().fg(Color::Blue)),
      );
      let mut state = ListState::default().with_selected(Some(*selected));
      frame.render_stateful_widget(
        List::new(items)
          .highlight_symbol(if mode.unicode { "▶ " } else { "> " })
          .highlight_style(Style::default().add_modifier(Modifier::BOLD)),
        menu_columns[1],
        &mut state,
      );
    }
    Screen::Mission(mission) => mission.draw(frame, area, mode),
    Screen::Stats => {
      draw_stats(frame, area, stats, mode, false);
    }
    Screen::CustomSetup(setup) => setup.draw(frame, area, mode),
    Screen::Settings { selected } => {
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
      let current = settings
        .language
        .and_then(|lang| Lang::ALL.iter().position(|candidate| *candidate == lang))
        .map(|index| index + 1)
        .unwrap_or(0);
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
        let style = if index == *selected {
          Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
        } else {
          Style::default()
        };
        let mark = if index == *selected {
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
  }
  if confirm_quit {
    draw_confirm(frame, area, mode);
  }
  if !matches!(
    screen,
    Screen::Loading(_) | Screen::Mission(_) | Screen::Settings { .. }
  ) {
    draw_version_badge(frame, area);
  }
  if matches!(screen, Screen::Splash { .. }) {
    let link = match screen {
      Screen::Splash { link, .. } => *link,
      _ => None,
    };
    draw_home_links(frame, area, link);
  }
  if !mode.color {
    for cell in &mut frame.buffer_mut().content {
      cell.fg = Color::Reset;
      cell.bg = Color::Reset;
    }
  }
}

// Terminal adapter of the shared version badge: version text plus a bug-report
// hyperlink, one row above the bottom border so it does not overwrite the frame.
fn draw_version_badge(frame: &mut Frame, area: Rect) {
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

fn draw_home_links(frame: &mut Frame, area: Rect, focused: Option<usize>) {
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

fn popup_rect(area: Rect, width: u16, height: u16) -> Rect {
  let width = width.min(area.width);
  let height = height.min(area.height);
  Rect {
    x: area.x + (area.width - width) / 2,
    y: area.y + (area.height - height) / 2,
    width,
    height,
  }
}

fn handle_stats_key(code: KeyCode, confirm_reset: &mut bool, scroll: &mut usize) {
  match code {
    KeyCode::Char('r') | KeyCode::Char('R') => *confirm_reset = true,
    KeyCode::Up => *scroll = scroll.saturating_sub(1),
    KeyCode::Down => *scroll = (*scroll + 1).min(AchievementId::ALL.len() - 1),
    _ => {}
  }
}

fn handle_reset_key(
  code: KeyCode,
  stats: &mut MissionStats,
  achievements: &mut Achievements,
  path: Option<&std::path::Path>,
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

fn draw_reset_confirm(frame: &mut Frame, mode: DisplayMode) {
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

fn draw_confirm(frame: &mut Frame, area: Rect, mode: DisplayMode) {
  let popup = popup_rect(area, 34, 5);
  frame.render_widget(Clear, popup);
  frame.render_widget(
    Paragraph::new(t!("cli.confirm_body").to_string())
      .alignment(Alignment::Center)
      .block(
        Block::default()
          .title(t!("cli.confirm_title").to_string())
          .borders(Borders::ALL)
          .border_set(mode.border_set()),
      ),
    popup,
  );
}

fn handle_key(
  screen: &mut Screen,
  stats: &mut MissionStats,
  settings: &mut Settings,
  _stats_path: Option<&std::path::Path>,
  settings_path: Option<&std::path::Path>,
  code: KeyCode,
) -> KeyAction {
  let mut next_screen = None;
  match screen {
    Screen::Loading(_) => {}
    Screen::Splash { selected, link } => match code {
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
          next_screen = Some(mission_screen(MissionConfig::preset(Level::ALL[*selected])));
        } else if *selected == Level::ALL.len() {
          next_screen = Some(Screen::CustomSetup(CustomSetup::default()));
        } else if *selected == Level::ALL.len() + 2 {
          next_screen = Some(Screen::Stats);
        } else if *selected == Level::ALL.len() + 3 {
          let selected = settings
            .language
            .and_then(|lang| Lang::ALL.iter().position(|candidate| *candidate == lang))
            .map(|index| index + 1)
            .unwrap_or(0);
          next_screen = Some(Screen::Settings { selected });
        }
      }
      _ => {}
    },
    Screen::Stats => {}
    Screen::CustomSetup(setup) => next_screen = setup.handle_key(code).map(mission_screen),
    Screen::Mission(mission) => match (mission.state.phase(), code) {
      (Phase::Finished(_), KeyCode::Char('y') | KeyCode::Enter) => {
        next_screen = Some(mission_screen(mission.state.config()));
      }
      (Phase::Finished(Outcome::Won), KeyCode::Char('n')) => return KeyAction::Quit,
      (Phase::Finished(_), KeyCode::Char('n')) => {
        next_screen = Some(Screen::Splash {
          selected: 0,
          link: None,
        });
      }
      (Phase::Playing, _) => {
        let cue = mission.handle_key(code, Instant::now());
        mission.record(stats, None);
        return cue.map_or(KeyAction::Continue, KeyAction::Play);
      }
      _ => {}
    },
    Screen::Settings { selected } => match code {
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
            next_screen = Some(Screen::Splash {
              selected: 0,
              link: None,
            });
          }
        }
        if let Some(path) = settings_path {
          settings.save(path);
        }
      }
      _ => {}
    },
  }
  if let Some(next) = next_screen {
    *screen = next;
  }
  KeyAction::Continue
}

fn mission_screen(config: MissionConfig) -> Screen {
  let mut mission = Mission::new(config);
  mission.state.start(Instant::now());
  Screen::Mission(Box::new(mission))
}

// Opens a URL in the system browser; non-fatal on unsupported platforms.
fn open_external(url: &str) {
  #[cfg(target_os = "macos")]
  let result = std::process::Command::new("open").arg(url).spawn();
  #[cfg(target_os = "windows")]
  let result = std::process::Command::new("cmd")
    .args(["/c", "start", "", url])
    .spawn();
  #[cfg(all(unix, not(target_os = "macos")))]
  let result = std::process::Command::new("xdg-open").arg(url).spawn();
  let _ = result;
}

fn notification_cue(
  previous: &mut Option<AchievementId>,
  current: Option<AchievementId>,
  effects_enabled: bool,
) -> bool {
  let play = current.is_some() && current != *previous && effects_enabled;
  *previous = current;
  play
}

fn achievement_name(id: AchievementId, achievements: &Achievements) -> String {
  if id.is_secret() && !achievements.is_unlocked(id) {
    return t!("achievements.secret.name").to_string();
  }
  let key = format!("achievements.{}.name", id.id());
  t!(&key).to_string()
}

fn draw_achievements(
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

fn draw_achievement_notification(frame: &mut Frame, id: AchievementId, mode: DisplayMode) {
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
fn draw_stats(frame: &mut Frame, area: Rect, stats: &MissionStats, mode: DisplayMode, short: bool) {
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
fn stat_row(
  name: &str,
  totals: skyshield_core::game::mission::MissionTotals,
  mode: DisplayMode,
  total: bool,
) -> Row<'static> {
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

#[cfg(test)]
mod tests;
