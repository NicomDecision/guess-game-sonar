use crossterm::event::KeyCode;
use ratatui::{
  Frame,
  layout::{Alignment, Rect},
  style::{Color, Modifier, Style},
  text::{Line, Span},
  widgets::{Block, Borders, Paragraph, Wrap},
};
use rust_i18n::t;
use skyshield_core::app::CustomField;
use skyshield_core::game::{
  CUSTOM_DEFAULT_ATTEMPTS, CUSTOM_DEFAULT_MAX, CUSTOM_DEFAULT_MIN, Step,
  mission::{MissionConfig, Movement},
};

use super::sprites::DisplayMode;

pub(super) struct CustomSetup {
  config: MissionConfig,
  field: usize,
}

impl Default for CustomSetup {
  fn default() -> Self {
    Self {
      config: MissionConfig {
        level: None,
        min: CUSTOM_DEFAULT_MIN,
        max: CUSTOM_DEFAULT_MAX,
        target_count: 1,
        attempt_budget: CUSTOM_DEFAULT_ATTEMPTS,
        movement: Movement::Still,
        time_limit: None,
      },
      field: 0,
    }
  }
}

impl CustomSetup {
  pub(super) fn handle_key(&mut self, code: KeyCode) -> Option<MissionConfig> {
    match code {
      KeyCode::Up | KeyCode::Char('k') => self.field = self.field.saturating_sub(1),
      KeyCode::Down | KeyCode::Char('j') => {
        self.field = (self.field + 1).min(CustomField::ALL.len() - 1)
      }
      KeyCode::Left | KeyCode::Char('h') => self.adjust(Step::Down),
      KeyCode::Right | KeyCode::Char('l') => self.adjust(Step::Up),
      KeyCode::Enter => return Some(self.config),
      _ => {}
    }
    None
  }

  fn adjust(&mut self, step: Step) {
    CustomField::ALL[self.field].step(&mut self.config, step);
  }

  pub(super) fn draw(&self, frame: &mut Frame, area: Rect, mode: DisplayMode) {
    let mut lines = CustomField::ALL
      .into_iter()
      .enumerate()
      .map(|(index, field)| {
        let label = field.label();
        let value = field.value(self.config);
        let (mark, style) = if self.field == index {
          (
            ">",
            Style::default()
              .fg(Color::Yellow)
              .add_modifier(Modifier::BOLD),
          )
        } else {
          (" ", Style::default())
        };
        Line::from(Span::styled(format!("{mark} {label}: {value}"), style))
      })
      .collect::<Vec<_>>();
    lines.push(Line::from(""));
    lines.push(Line::from(t!("cli.custom_help").to_string()));
    frame.render_widget(
      Paragraph::new(lines)
        .wrap(Wrap { trim: true })
        .alignment(Alignment::Center)
        .block(
          Block::default()
            .title(t!("cli.custom_title").to_string())
            .borders(Borders::ALL)
            .border_set(mode.border_set()),
        ),
      area,
    );
  }
}
