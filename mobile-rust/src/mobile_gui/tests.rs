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
fn language_picker_persists_an_override_and_follow_system(cx: &mut gpui::TestAppContext) {
  use super::{AppState, Lang, MobileGuessGameSonar, Screen};
  use crate::settings::Settings;
  use gpui::{Focusable, VisualTestContext, px, size};

  cx.update(gpui_kit::init);
  let (settings, stats, dir) = temp_paths("language-picker");
  let window = cx.open_window(size(px(320.0), px(600.0)), |window, cx| {
    let app = AppState::with_paths(Screen::Settings, Some(settings.clone()), Some(stats));
    MobileGuessGameSonar::with_app(app, window, cx)
  });
  window
    .update(cx, |game, window, cx| {
      game
        .language_picker
        .read(cx)
        .focus_handle(cx)
        .focus(window, cx);
    })
    .unwrap();
  let mut cx = VisualTestContext::from_window(*window, cx);
  cx.simulate_keystrokes("enter down enter");
  assert_eq!(Settings::load(&settings).language, Some(Lang::En));
  cx.simulate_keystrokes("enter up enter");
  assert_eq!(Settings::load(&settings).language, None);
  let _ = std::fs::remove_dir_all(dir);
}

#[gpui::test]
fn theme_grid_fits_three_columns_on_a_narrow_screen(cx: &mut gpui::TestAppContext) {
  use super::{AppState, MobileGuessGameSonar, Screen};
  use crate::gui_theme::GuiPalette;
  use gpui::{VisualTestContext, px, rgb, size};

  cx.update(gpui_kit::init);
  let window = cx.open_window(size(px(320.0), px(600.0)), |window, cx| {
    let app = AppState::with_paths(Screen::Settings, None, None);
    MobileGuessGameSonar::with_app(app, window, cx)
  });
  VisualTestContext::from_window(*window, cx).update(|window, cx| {
    let _ = window.draw(cx);
    let scale = window.scale_factor();
    let previews: Vec<_> = window
      .painted_quads()
      .into_iter()
      .filter(|quad| quad.bounds.size.height.0 == 52.0 * scale)
      .collect();
    let [
      system,
      abyss,
      arctic,
      magma,
      solstice,
      voltaic,
      cypress,
      blossom,
      glacier,
    ] = previews.as_slice()
    else {
      panic!("expected nine theme previews: {previews:?}");
    };
    assert_eq!(
      system.background.as_solid(),
      Some(rgb(GuiPalette::new(false).background).into())
    );

    for [first, second, third] in [
      [system.bounds, abyss.bounds, arctic.bounds],
      [magma.bounds, solstice.bounds, voltaic.bounds],
      [cypress.bounds, blossom.bounds, glacier.bounds],
    ] {
      assert_eq!(first.top(), second.top());
      assert_eq!(second.top(), third.top());
      assert!(first.left() < second.left() && second.left() < third.left());
      assert!((first.size.width.0 - third.size.width.0).abs() <= scale);
      assert!((second.size.width.0 - third.size.width.0).abs() <= scale);
      assert!(third.right().0 <= 320.0 * scale);
    }
  });
}

#[gpui::test]
fn custom_steppers_have_full_size_touch_targets(cx: &mut gpui::TestAppContext) {
  use super::{AppState, MIN_TOUCH_SIZE, MobileGuessGameSonar, Screen};
  use crate::gui_theme::GuiPalette;
  use gpui::{VisualTestContext, px, rgb, size};

  cx.update(|cx| {
    gpui_kit::init(cx);
    gpui_kit::component::Theme::change(gpui_kit::component::ThemeMode::Light, None, cx);
  });
  let window = cx.open_window(size(px(320.0), px(600.0)), |window, cx| {
    let app = AppState::with_paths(
      Screen::CustomSetup {
        min: 1,
        max: 50,
        max_attempts: None,
      },
      None,
      None,
    );
    MobileGuessGameSonar::with_app(app, window, cx)
  });
  VisualTestContext::from_window(*window, cx).update(|window, cx| {
    let _ = window.draw(cx);
    let edge = window.scale_factor() * MIN_TOUCH_SIZE;
    let background: gpui::Hsla = rgb(GuiPalette::new(false).background).into();
    let targets = window.painted_quads().into_iter().filter(|quad| {
      quad.background.as_solid() == Some(background)
        && quad.bounds.size.width.0 == edge
        && quad.bounds.size.height.0 == edge
    });
    assert_eq!(targets.count(), 6);
  });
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
  cx.update(|window, cx| {
    game.update(cx, |game, cx| {
      game.set_theme(Some(super::ThemePref::Arctic), window, cx);
    });
  });
  cx.update(|_, cx| {
    crate::IosPreferences {
      dark: true,
      reduce_motion: false,
    }
    .apply(cx);
  });
  cx.update(|window, cx| {
    assert!(
      !Theme::global(cx).is_dark(),
      "system change replaced manual theme"
    );
    assert!(
      !cx.reduce_motion(),
      "theme override must not override accessibility"
    );
    game.update(cx, |game, cx| game.set_theme(None, window, cx));
    assert!(
      Theme::global(cx).is_dark(),
      "System should restore UIKit appearance"
    );
  });
  let _ = std::fs::remove_dir_all(dir);
}
