use skyshield_core::{
  app::{AppState, Screen},
  game::{
    Level,
    mission::{MissionConfig, Movement},
  },
};

pub fn custom_config(app: &AppState) -> MissionConfig {
  match &app.screen {
    Screen::CustomSetup(config) => *config,
    _ => match app.transition.as_ref().map(|transition| &transition.target) {
      Some(Screen::CustomSetup(config)) => *config,
      _ => MissionConfig {
        movement: Movement::Still,
        ..MissionConfig::preset(Level::Easy)
      },
    },
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use skyshield_core::app::Screen;
  use std::time::Duration;

  fn app() -> AppState {
    AppState::with_paths(Screen::Menu { selected: 0 }, None, None)
  }

  fn custom_target(app: &AppState) -> (Screen, MissionConfig) {
    let mut target = app.custom_setup_target().unwrap();
    let Screen::CustomSetup(config) = &mut target else {
      unreachable!();
    };
    config.movement = Movement::Continuous;
    config.time_limit = Some(Duration::from_secs(37));
    let expected = *config;
    (target, expected)
  }

  fn assert_config_fields(actual: MissionConfig, expected: MissionConfig) {
    assert_eq!(
      actual.level.map(Level::stat_key),
      expected.level.map(Level::stat_key)
    );
    assert_eq!(actual.min, expected.min);
    assert_eq!(actual.max, expected.max);
    assert_eq!(actual.target_count, expected.target_count);
    assert_eq!(actual.attempt_budget, expected.attempt_budget);
    assert_eq!(actual.movement, expected.movement);
    assert_eq!(actual.time_limit, expected.time_limit);
  }

  #[test]
  fn custom_config_uses_the_active_custom_setup() {
    let mut app = app();
    let (target, expected) = custom_target(&app);
    app.begin_transition(target, false);

    assert!(matches!(app.screen, Screen::CustomSetup(_)));
    assert_config_fields(custom_config(&app), expected);
  }

  #[test]
  fn custom_config_uses_a_pending_custom_setup_transition_target() {
    let mut app = app();
    let (target, expected) = custom_target(&app);
    app.begin_transition(target, true);

    assert!(matches!(app.screen, Screen::Menu { .. }));
    let Some(transition) = app.transition.as_ref() else {
      unreachable!();
    };
    assert!(matches!(transition.target, Screen::CustomSetup(_)));
    assert_config_fields(custom_config(&app), expected);
  }

  #[test]
  fn custom_config_falls_back_to_still_easy_setup_without_a_transition() {
    let app = app();
    let expected = MissionConfig {
      movement: Movement::Still,
      ..MissionConfig::preset(Level::Easy)
    };

    assert!(app.transition.is_none());
    assert_config_fields(custom_config(&app), expected);
  }

  #[test]
  fn custom_config_falls_back_to_still_easy_setup_for_other_transition_targets() {
    let mut app = app();
    app.begin_transition(Screen::Settings, true);

    assert!(matches!(app.screen, Screen::Menu { .. }));
    assert!(matches!(
      app.transition.as_ref().map(|transition| &transition.target),
      Some(Screen::Settings)
    ));
    let expected = MissionConfig {
      movement: Movement::Still,
      ..MissionConfig::preset(Level::Easy)
    };
    assert_config_fields(custom_config(&app), expected);
  }
}
