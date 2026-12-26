use ratatui::{
  Frame,
  crossterm::{
    event::{self, DisableFocusChange, EnableFocusChange, Event, KeyCode, KeyEventKind},
    execute,
  },
  layout::{Alignment, Constraint, Layout, Rect},
  style::{Color, Modifier, Style},
  text::Line,
  widgets::{Block, Borders, Clear, Paragraph},
};
rust_i18n::i18n!("", backend = skyshield_locales::shared_backend());

use rust_i18n::t;
use skyshield_core::achievements::{Achievements, path_for_stats};
use skyshield_core::audio::{Audio, Cue};
use skyshield_core::game::{
  Level,
  mission::{MissionConfig, MissionStats, Outcome, Phase, mission_stats_path},
};
use skyshield_core::settings::{Settings, default_settings_path};
use skyshield_locales as i18n;
use std::{
  io::IsTerminal,
  time::{Duration, Instant},
};

mod custom;
mod home;
mod mission;
mod settings;
mod sprites;
mod stats;

use self::stats::{
  draw_achievement_notification, draw_achievements, draw_reset_confirm, handle_reset_key,
  handle_stats_key, notification_cue,
};
use self::{custom::CustomSetup, mission::Mission, sprites::DisplayMode};
#[cfg(test)]
use self::{
  home::home_links,
  settings::{AMBIENT_SETTING, AMBIENT_TRACK_SETTING, EFFECTS_SETTING},
  stats::achievement_name,
};
#[cfg(test)]
use skyshield_core::{achievements::AchievementId, app::VERSION_LABEL, game::CUSTOM_KEY};
#[cfg(test)]
use skyshield_locales::Lang;

/// How long the cold-start loading screen lingers before revealing the menu.
const LOAD_MS: u64 = 1200;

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
    Screen::Splash { selected, .. } => home::draw_splash(frame, area, *selected, stats, mode),
    Screen::Mission(mission) => mission.draw(frame, area, mode),
    Screen::Stats => {
      stats::draw_stats(frame, area, stats, mode, false);
    }
    Screen::CustomSetup(setup) => setup.draw(frame, area, mode),
    Screen::Settings { selected } => {
      settings::draw_settings(frame, area, *selected, settings, mode)
    }
  }
  if confirm_quit {
    draw_confirm(frame, area, mode);
  }
  if !matches!(
    screen,
    Screen::Loading(_) | Screen::Mission(_) | Screen::Settings { .. }
  ) {
    home::draw_version_badge(frame, area);
  }
  if matches!(screen, Screen::Splash { .. }) {
    let link = match screen {
      Screen::Splash { link, .. } => *link,
      _ => None,
    };
    home::draw_home_links(frame, area, link);
  }
  if !mode.color {
    for cell in &mut frame.buffer_mut().content {
      cell.fg = Color::Reset;
      cell.bg = Color::Reset;
    }
  }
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
    Screen::Splash { selected, link } => {
      next_screen = home::handle_splash_key(selected, link, settings, code);
    }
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
    Screen::Settings { selected } => {
      if settings::handle_settings_key(selected, settings, settings_path, code) {
        next_screen = Some(Screen::Splash {
          selected: 0,
          link: None,
        });
      }
    }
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

#[cfg(test)]
mod tests;
