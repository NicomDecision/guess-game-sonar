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
fn four_theme_cards_fit_in_two_rows_and_save_the_selection(cx: &mut gpui::TestAppContext) {
  use super::{AppState, MobileGuessGameSonar, Screen, ThemePref};

  use crate::settings::Settings;
  use gpui::{Modifiers, VisualTestContext, point, px, size};

  cx.update(gpui_kit::init);
  let (settings, _, dir) = temp_paths("theme-grid");
  let window = cx.open_window(size(px(320.0), px(600.0)), |window, cx| {
    let app = AppState::with_paths(Screen::Settings, Some(settings.clone()), None);
    MobileGuessGameSonar::with_app(app, window, cx)
  });
  let mut cx = VisualTestContext::from_window(*window, cx);
  let click = cx.update(|window, cx| {
    let _ = window.draw(cx);
    let scale = window.scale_factor();
    let mut previews: Vec<_> = window
      .painted_quads()
      .into_iter()
      .filter(|quad| {
        quad.border_widths.top.0 > 0.0
          && quad.bounds.size.width.0 > 100.0 * scale
          && quad.bounds.size.width.0 < 160.0 * scale
          && quad.bounds.size.height.0 >= 82.0 * scale
          && quad.bounds.size.height.0 < 150.0 * scale
      })
      .map(|quad| quad.bounds)
      .collect();
    previews.sort_by_key(|bounds| (bounds.top(), bounds.left()));
    previews.dedup();
    let [first, second, third, fourth] = previews.as_slice() else {
      panic!("expected four theme cards: {previews:?}");
    };
    assert!(first.top() < third.top());
    assert_eq!(first.left(), third.left());
    assert_eq!(second.left(), fourth.left());
    for [left, right] in [[first, second], [third, fourth]] {
      assert_eq!(left.top(), right.top());
      assert!(left.right() < right.left());
      assert!((left.size.width.0 - right.size.width.0).abs() <= scale);
      assert!(right.right().0 <= 320.0 * scale);
    }
    let center = second.center();
    point(px(center.x.0 / scale), px(center.y.0 / scale))
  });
  cx.simulate_click(click, Modifiers::default());
  assert_eq!(
    Settings::load(&settings).theme,
    Some(ThemePref::MagmaSolstice)
  );
  let _ = std::fs::remove_dir_all(dir);
}

#[gpui::test]
fn theme_artwork_fits_inside_the_card_at_mobile_and_desktop_widths(cx: &mut gpui::TestAppContext) {
  use crate::gui_theme::{THEME_PREVIEW_MAX_WIDTH, THEME_PREVIEW_RATIO, theme_preview};
  use gpui::{IntoElement, ParentElement, Styled, div, point, px, size};

  let window = cx.add_empty_window();
  for width in [140.0, 216.0, 360.0] {
    window.draw(point(px(0.), px(0.)), size(px(width), px(120.0)), |_, _| {
      div()
        .w(px(width))
        .max_w(px(THEME_PREVIEW_MAX_WIDTH))
        .aspect_ratio(THEME_PREVIEW_RATIO)
        .border_1()
        .overflow_hidden()
        .on_children_prepainted(move |children, _, _| {
          let capped = width.min(THEME_PREVIEW_MAX_WIDTH);
          let artwork = children[0].size;
          assert!((f32::from(artwork.width) - (capped - 2.0)).abs() <= 1.0);
          assert!((f32::from(artwork.height) - (capped / THEME_PREVIEW_RATIO - 2.0)).abs() <= 1.0);
        })
        .child(theme_preview(crate::settings::ThemePref::default()))
        .into_any_element()
    });
  }
}

#[gpui::test]
fn custom_steppers_have_full_size_touch_targets(cx: &mut gpui::TestAppContext) {
  use super::{AppState, CustomField, MIN_TOUCH_SIZE, MobileGuessGameSonar, Screen};
  use crate::gui_theme::GuiPalette;
  use gpui::{VisualTestContext, px, rgb, size};

  cx.update(|cx| {
    gpui_kit::init(cx);
    gpui_kit::component::Theme::change(gpui_kit::component::ThemeMode::Light, None, cx);
  });
  let window = cx.open_window(size(px(320.0), px(600.0)), |window, cx| {
    let mut app = AppState::with_paths(Screen::Menu { selected: 0 }, None, None);
    app.open_custom_setup();
    MobileGuessGameSonar::with_app(app, window, cx)
  });
  VisualTestContext::from_window(*window, cx).update(|window, cx| {
    let _ = window.draw(cx);
    let edge = window.scale_factor() * MIN_TOUCH_SIZE;
    let background: gpui::Hsla = rgb(GuiPalette::new(false).surface).into();
    let targets = window.painted_quads().into_iter().filter(|quad| {
      quad.background.as_solid() == Some(background)
        && quad.bounds.size.width.0 == edge
        && quad.bounds.size.height.0 == edge
    });
    assert_eq!(targets.count(), 2 * CustomField::ALL.len());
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
fn reduced_motion_advances_mobile_mission_hits_and_result(cx: &mut gpui::TestAppContext) {
  use super::{AppState, Level, MobileGuessGameSonar, Outcome, Phase, Screen};
  use gpui_kit::component::theme::{Theme, ThemeMode};

  cx.update(|cx| {
    gpui_kit::init(cx);
    Theme::change(ThemeMode::Light, None, cx);
    cx.set_reduce_motion(true);
  });
  let (game, cx) = cx.add_window_view(|window, cx| {
    let app = AppState::with_paths(Screen::Menu { selected: 0 }, None, None);
    MobileGuessGameSonar::with_app(app, window, cx)
  });
  cx.update(|window, cx| {
    game.update(cx, |game, cx| game.start_game(Level::Medium, cx));
    let _ = window.draw(cx);
    assert!(window.simulate_next_frame(cx) > 0);
    let _ = window.draw(cx);
    for hit in 1..=3 {
      game.update(cx, |game, cx| {
        let mission = game.app.mission().unwrap();
        assert_eq!(mission.phase(), Phase::Playing);
        assert_eq!(mission.target_index(), hit - 1);
        assert!(game.guess(mission.round().secret, cx));
        assert_eq!(game.app.mission().unwrap().phase(), Phase::HitFeedback);
      });
      let _ = window.draw(cx);
    }
    let app = &game.read(cx).app;
    assert_eq!(app.outcome(), Some(Outcome::Won));
    assert_eq!(app.stats.totals(None).hits, 3);
  });
}

#[gpui::test]
fn palette_changes_retarget_from_the_visible_color_and_respect_reduced_motion(
  cx: &mut gpui::TestAppContext,
) {
  use super::{AppState, MobileGuessGameSonar, PALETTE_DURATION, Screen, ThemePref};
  use gpui_kit::component::theme::{Theme, ThemeMode};
  use std::time::Instant;

  cx.update(|cx| {
    gpui_kit::init(cx);
    Theme::change(ThemeMode::Light, None, cx);
  });
  let (game, cx) = cx.add_window_view(|window, cx| {
    MobileGuessGameSonar::with_app(
      AppState::with_paths(Screen::Settings, None, None),
      window,
      cx,
    )
  });
  cx.update(|window, cx| {
    game.update(cx, |game, cx| {
      game.set_theme(ThemePref::MagmaSolstice, cx);
      let transition = game.palette_transition.as_mut().unwrap();
      transition.started = Instant::now() - PALETTE_DURATION / 2;
      let previous = super::PaletteTransition {
        from: transition.from,
        to: transition.to,
        started: transition.started,
      };
      game.set_theme(ThemePref::CypressGlacier, cx);
      let retargeted = game.palette_transition.as_ref().unwrap();
      assert_eq!(
        retargeted.from.background,
        previous.palette_at(retargeted.started).background
      );
      cx.set_reduce_motion(true);
    });
    let _ = window.draw(cx);
    assert!(game.read(cx).palette_transition.is_none());
    game.update(cx, |game, cx| {
      game.set_theme(ThemePref::AbyssArctic, cx);
      assert!(game.palette_transition.is_none());
    });
  });
}

#[gpui::test]
fn appearance_override_keeps_the_theme_pair_and_auto_restores_ios_appearance(
  cx: &mut gpui::TestAppContext,
) {
  use super::{AppearancePref, ThemePref};
  use crate::settings::Settings;
  use gpui_kit::component::theme::{Theme, ThemeMode};

  cx.update(|cx| {
    gpui_kit::init(cx);
    Theme::change(ThemeMode::Light, None, cx);
  });
  let (settings, stats, dir) = temp_paths("ios-preferences");
  let (game, cx) = cx.add_window_view(|window, cx| {
    let app = test_state(settings.clone(), stats);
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
    game.update(cx, |game, cx| game.set_theme(ThemePref::MagmaSolstice, cx));
    assert!(
      Theme::global(cx).is_dark(),
      "selecting a theme must not change appearance"
    );
  });
  cx.update(|window, cx| {
    game.update(cx, |game, cx| {
      game.set_appearance(AppearancePref::Light, window, cx)
    });
    assert!(!Theme::global(cx).is_dark());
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
      "the OS must not replace a manual override"
    );
    assert!(!cx.reduce_motion());
    game.update(cx, |game, cx| {
      game.set_appearance(AppearancePref::Auto, window, cx)
    });
    assert!(Theme::global(cx).is_dark());
  });
  cx.update(|window, cx| {
    game.update(cx, |game, cx| {
      game.set_appearance(AppearancePref::Dark, window, cx)
    });
  });
  cx.update(|_, cx| {
    crate::IosPreferences {
      dark: false,
      reduce_motion: false,
    }
    .apply(cx);
  });
  cx.update(|_, cx| assert!(Theme::global(cx).is_dark()));
  let saved = Settings::load(&settings);
  assert_eq!(saved.theme, Some(ThemePref::MagmaSolstice));
  assert_eq!(saved.appearance, AppearancePref::Dark);
  let _ = std::fs::remove_dir_all(dir);
}
