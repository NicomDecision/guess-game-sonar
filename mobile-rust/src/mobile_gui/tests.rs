use std::path::PathBuf;

// Unique per test and process, so a run never reads or writes the player's
// real settings/stats.
fn temp_paths(name: &str) -> (PathBuf, PathBuf, PathBuf) {
  let dir = std::env::temp_dir().join(format!("guess-game-sonar-{name}-{}", std::process::id()));
  let _ = std::fs::remove_dir_all(&dir);
  (dir.join("settings.json"), dir.join("stats.json"), dir)
}

fn test_state(settings: PathBuf, stats: PathBuf) -> crate::app::AppState {
  crate::app::AppState::with_paths(
    super::Screen::Menu { selected: 0 },
    Some(settings),
    Some(stats),
  )
}

#[gpui::test]
fn difficulty_screen_lays_out_its_controls(cx: &mut gpui::TestAppContext) {
  use gpui::AppContext as _;

  cx.update(|cx| {
    gpui_kit::init(cx);
    gpui_kit::component::Theme::change(gpui_kit::component::ThemeMode::Light, None, cx);
  });

  let (settings, stats, dir) = temp_paths("difficulty-layout");
  let (_root, cx) = cx.add_window_view(|window, cx| {
    let app = test_state(settings, stats);
    let content = cx.new(|cx| super::MobileGuessGameSonar::with_app(app, window, cx));
    gpui_kit::component::Root::new(content, window, cx)
  });

  cx.update(|window, cx| {
    let _ = window.draw(cx);
    let quads = window.painted_quads();
    let card_color: gpui::Hsla =
      gpui::rgb(crate::gui_theme::GuiPalette::new(false).surface_elevated).into();
    let mode_quads: Vec<_> = quads
      .iter()
      .filter(|quad| quad.background.as_solid() == Some(card_color))
      .collect();
    assert!(
      mode_quads
        .iter()
        .any(|quad| quad.bounds.size.width.0 > 0.0 && quad.bounds.size.height.0 > 0.0),
      "difficulty mode cards were not laid out: {mode_quads:?}"
    );
  });
  let _ = std::fs::remove_dir_all(dir);
}

#[gpui::test]
fn enabling_reduce_motion_finishes_an_active_panel_transition(cx: &mut gpui::TestAppContext) {
  use super::{AppState, MobileGuessGameSonar, Screen};
  use gpui_kit::component::theme::{Theme, ThemeMode};

  cx.update(|cx| {
    gpui_kit::init(cx);
    Theme::change(ThemeMode::Light, None, cx);
  });
  let (game, cx) = cx.add_window_view(|window, cx| {
    let app = AppState::with_paths(Screen::Menu { selected: 0 }, None, None);
    MobileGuessGameSonar::with_app(app, window, cx)
  });
  cx.update(|window, cx| {
    game.update(cx, |game, cx| {
      game.begin_transition(Screen::Stats, cx);
      assert!(game.app.transition.is_some());
    });
    cx.set_reduce_motion(true);
    let _ = window.draw(cx);
    let game = game.read(cx);
    assert!(game.app.transition.is_none());
    assert!(matches!(game.app.screen, Screen::Stats));
  });
}

#[gpui::test]
fn ios_preferences_follow_system_until_manual_override(cx: &mut gpui::TestAppContext) {
  use gpui_kit::component::theme::{Theme, ThemeMode};

  cx.update(|cx| {
    gpui_kit::init(cx);
    Theme::change(ThemeMode::Light, None, cx);
  });
  let (settings, stats, dir) = temp_paths("ios-preferences");
  let (game, cx) = cx.add_window_view(|window, cx| {
    let app = test_state(settings, stats);
    super::MobileGuessGameSonar::with_app(app, window, cx)
  });
  cx.update(|_, cx| {
    crate::IosPreferences {
      dark: true,
      reduce_motion: true,
    }
    .apply(cx);
  });
  cx.update(|_, cx| {
    assert!(Theme::global(cx).is_dark());
    assert!(cx.reduce_motion());
  });
  cx.update(|_, cx| {
    game.update(cx, |game, _| {
      game.app.settings.theme = Some(super::ThemePref::Abyss)
    });
  });
  cx.update(|_, cx| {
    crate::IosPreferences {
      dark: false,
      reduce_motion: false,
    }
    .apply(cx);
  });
  cx.update(|_, cx| {
    assert!(
      Theme::global(cx).is_dark(),
      "system change replaced manual theme"
    );
    assert!(
      !cx.reduce_motion(),
      "theme override must not override accessibility"
    );
  });
  let _ = std::fs::remove_dir_all(dir);
}
