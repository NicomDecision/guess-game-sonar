use crate::audio::Cue;
use crate::game::mission::{
  Feedback, MissionConfig, MissionLimits, MissionState, MissionStats, Outcome, Phase,
};
use crossterm::event::KeyCode;
use ratatui::{
  Frame,
  layout::{Alignment, Rect},
  style::{Color, Style},
  text::Line,
  widgets::{Block, Borders, Paragraph, Wrap},
};
use rust_i18n::t;
use std::{path::Path, time::Instant};

use super::sprites::DisplayMode;

pub(super) struct Mission {
  pub(super) state: MissionState,
  input: String,
  message: String,
}

#[derive(Clone, Copy)]
pub(super) enum TargetStatus {
  Hit(usize),
  Active,
  Pending,
}

impl Mission {
  pub(super) fn new(config: MissionConfig) -> Self {
    let state = MissionState::new(config, MissionLimits::bundled()).expect("valid mission config");
    Self::from_state(state)
  }

  pub(super) fn from_state(state: MissionState) -> Self {
    Self {
      state,
      input: String::new(),
      message: t!("cli.enter_number").to_string(),
    }
  }

  pub(super) fn handle_key(&mut self, code: KeyCode, now: Instant) -> Option<Cue> {
    match code {
      KeyCode::Char(ch) if ch.is_ascii_digit() => self.input.push(ch),
      KeyCode::Backspace => {
        self.input.pop();
      }
      KeyCode::Enter => {
        let phase = self.state.phase();
        let attempts = self.state.history().len();
        self.message = self.submit(now);
        self.input.clear();
        if let Some(cue) = self.result_cue(phase) {
          return Some(cue);
        }
        return self
          .state
          .history()
          .get(attempts)
          .map(|guess| match guess.feedback {
            Feedback::Higher => Cue::Low,
            Feedback::Lower => Cue::High,
            Feedback::Hit => Cue::Hit,
          });
      }
      _ => {}
    }
    None
  }

  pub(super) fn result_cue(&self, previous: Phase) -> Option<Cue> {
    let phase = self.state.phase();
    if previous == phase {
      return None;
    }
    match phase {
      Phase::Finished(Outcome::Won) => Some(Cue::Win),
      Phase::Finished(Outcome::AttemptsExhausted | Outcome::TimeExpired) => Some(Cue::Fail),
      _ => None,
    }
  }

  fn submit(&mut self, now: Instant) -> String {
    let n = match self.input.parse::<u32>() {
      Ok(n) => match u8::try_from(n) {
        Ok(n) => n,
        Err(_) => return t!("cli.out_of_range").to_string(),
      },
      Err(_) => return t!("cli.enter_number").to_string(),
    };
    if self.state.round().guesses.contains(&n) {
      return t!("cli.already_guessed", number = n).to_string();
    }
    match self.state.guess(n, now) {
      Some(Feedback::Higher) => t!("cli.too_low").to_string(),
      Some(Feedback::Lower) => t!("cli.too_high").to_string(),
      Some(Feedback::Hit) => {
        self.state.complete_hit(now);
        t!("play.won_msg", number = n).to_string()
      }
      None => t!("cli.out_of_range").to_string(),
    }
  }

  pub(super) fn record(&self, stats: &mut MissionStats, path: Option<&Path>) {
    if stats.record(&self.state)
      && let Some(path) = path
    {
      stats.save(path);
    }
  }

  pub(super) fn draw(&self, frame: &mut Frame, area: Rect, mode: DisplayMode) {
    let state = &self.state;
    let config = state.config();
    let finished = matches!(state.phase(), Phase::Finished(_));
    let title = match state.phase() {
      Phase::Finished(Outcome::Won) => t!("cli.victory").to_string(),
      Phase::Finished(Outcome::AttemptsExhausted) => t!("cli.lost_title").to_string(),
      Phase::Finished(Outcome::TimeExpired) => t!("mission.time_expired").to_string(),
      Phase::Finished(_) => t!("loss.badge").to_string(),
      _ => t!("cli.playing_title").to_string(),
    };
    let title_color = match state.phase() {
      Phase::Finished(Outcome::Won) => Color::Cyan,
      Phase::Finished(_) => Color::Red,
      _ => Color::Reset,
    };
    let block = Block::default()
      .title(Line::styled(title, Style::default().fg(title_color)))
      .borders(Borders::ALL)
      .border_set(mode.border_set());
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.is_empty() {
      return;
    }

    let footer = match state.phase() {
      Phase::Finished(Outcome::Won) => t!("cli.play_again_yn").to_string(),
      Phase::Finished(_) => t!("cli.lost_restart").to_string(),
      _ if inner.width < 24 => format!("> {}_", self.input),
      _ => t!("cli.your_guess", input = self.input).to_string(),
    };
    let footer_height =
      if finished && Line::from(footer.as_str()).width() > usize::from(inner.width) {
        2
      } else {
        1
      };
    let footer_height = footer_height.min(inner.height);
    let body_height = inner.height - footer_height;
    frame.render_widget(
      Paragraph::new(footer).wrap(Wrap { trim: true }),
      Rect::new(inner.x, inner.y + body_height, inner.width, footer_height),
    );

    let level = config
      .level
      .map_or_else(|| t!("level.custom").to_string(), |level| level.label());
    let hits = state.hits();
    let total = config.target_count;
    let hit_symbol = mode.target_symbol(TargetStatus::Hit(0));
    let status = format!(
      "{level}  {}",
      t!("mission.targets_hit", hits = hits, total = total)
    );
    let status = if Line::from(status.as_str()).width() <= usize::from(inner.width) {
      status
    } else {
      format!("{hit_symbol} {hits}/{total}  {level}")
    };
    let mut lines = vec![
      Line::styled(status, Style::default().fg(Color::Cyan)),
      self.budget_line(inner.width),
    ];
    let time = state.time_remaining(Instant::now());
    if let Some(remaining) = time {
      let seconds = remaining.as_secs() + u64::from(remaining.subsec_nanos() != 0);
      let clock = format!("{:02}:{:02}", seconds / 60, seconds % 60);
      let status = t!("mission.time_remaining", time = clock.as_str()).to_string();
      lines.push(Line::from(
        if Line::from(status.as_str()).width() <= usize::from(inner.width) {
          status
        } else {
          clock
        },
      ));
    }

    let mut grid = Vec::new();
    if !finished {
      lines.push(self.range_line(inner.width));
      lines.push(Line::from(self.message.clone()));
      let columns = usize::from((inner.width / 4).clamp(1, 5));
      grid.extend(state.round().current_buttons().chunks(columns).map(|row| {
        Line::from(
          row
            .iter()
            .map(|n| format!("{n:>3}"))
            .collect::<Vec<_>>()
            .join(" "),
        )
      }));
    }

    let spare = usize::from(body_height).saturating_sub(lines.len() + grid.len() + 1);
    let targets = state
      .damage_ids()
      .enumerate()
      .map(|(index, damage)| match damage {
        Some(id) => TargetStatus::Hit(id),
        None if !finished && index == state.target_index() => TargetStatus::Active,
        None => TargetStatus::Pending,
      })
      .collect::<Vec<_>>();
    let target_lines = mode.target_lines(&targets, inner.width, spare);
    if !finished && inner.width >= 32 && spare >= target_lines.len() + 3 {
      let radar = [".-----|-----.", "(-----+-----)", "'-----|-----'"];
      lines.extend(radar.map(|row| {
        Line::styled(row, Style::default().fg(Color::Cyan)).alignment(Alignment::Center)
      }));
    }
    lines.extend(target_lines);
    lines.push(self.history_line(inner.width, mode));
    lines.extend(grid);

    frame.render_widget(
      Paragraph::new(lines),
      Rect::new(inner.x, inner.y, inner.width, body_height),
    );
  }

  fn budget_line(&self, width: u16) -> Line<'static> {
    let config = self.state.config();
    let used = self.state.history().len();
    let limit = config
      .attempt_budget
      .map_or_else(|| t!("cli.custom_unlimited").to_string(), |n| n.to_string());
    let line = t!("cli.attempts", attempts = used, limit = limit).to_string();
    if let (Some(total), Some(left)) = (config.attempt_budget, self.state.attempts_remaining()) {
      let filled = (left * 12).div_ceil(total);
      let suffix = format!(
        "  [{0}{1}] {left}/{total}",
        "#".repeat(filled),
        "-".repeat(12 - filled)
      );
      if Line::from(line.as_str()).width() + suffix.len() <= usize::from(width) {
        return Line::from(format!("{line}{suffix}"));
      }
    }
    Line::from(line)
  }

  fn range_line(&self, width: u16) -> Line<'static> {
    let config = self.state.config();
    let round = self.state.round();
    let (min, max) = (round.min_bound, round.max_bound);
    let line = t!("cli.range", min = min, max = max).to_string();
    let span = usize::from(config.max - config.min) + 1;
    let lo = usize::from(min - config.min) * 12 / span;
    let hi = ((usize::from(max - config.min) + 1) * 12).div_ceil(span);
    let suffix = format!(
      "  [{}{}{}] {}-{}",
      "-".repeat(lo),
      "#".repeat(hi - lo),
      "-".repeat(12 - hi),
      config.min,
      config.max
    );
    if Line::from(line.as_str()).width() + suffix.len() <= usize::from(width) {
      return Line::from(format!("{line}{suffix}"));
    }
    Line::from(line)
  }

  fn history_line(&self, width: u16, mode: DisplayMode) -> Line<'static> {
    let prefix = t!("cli.guessed", guesses = "");
    let mut width = usize::from(width).saturating_sub(Line::from(prefix.as_ref()).width());
    let mut entries = Vec::new();
    for guess in self.state.history().iter().rev() {
      let mark = match (guess.feedback, mode.unicode) {
        (Feedback::Higher, true) => '↑',
        (Feedback::Lower, true) => '↓',
        (Feedback::Higher, false) => '^',
        (Feedback::Lower, false) => 'v',
        (Feedback::Hit, _) => '*',
      };
      let entry = format!("{}:{}{mark}", guess.target_index + 1, guess.number);
      let cells = Line::from(entry.as_str()).width();
      if cells + 1 > width {
        if width > 0 {
          entries.push(if mode.unicode { "…" } else { "+" }.to_string());
        }
        break;
      }
      entries.push(entry);
      width -= cells + 1;
    }
    entries.reverse();
    Line::from(t!("cli.guessed", guesses = entries.join(" ")).to_string())
  }
}
