use std::path::PathBuf;

// Unique per test and process, so a run never reads or writes the player's
// real settings/stats.
fn temp_paths(name: &str) -> (PathBuf, PathBuf, PathBuf) {
  let dir = std::env::temp_dir().join(format!("skyshield-game-{name}-{}", std::process::id()));
  let _ = std::fs::remove_dir_all(&dir);
  (dir.join("settings.json"), dir.join("stats.json"), dir)
}

fn test_state(settings: PathBuf, stats: PathBuf) -> skyshield_core::app::AppState {
  skyshield_core::app::AppState::with_paths(
    super::Screen::Menu { selected: 0 },
    Some(settings),
    Some(stats),
  )
}

#[gpui::test]
fn system_back_returns_through_screens_and_dismisses_overlays(cx: &mut gpui::TestAppContext) {
  use super::{Level, MobileSkyShield, Screen};
  use gpui::{px, size};

  cx.update(gpui_kit::init);
  let (settings, stats, dir) = temp_paths("system-back");
  let window = cx.open_window(size(px(320.0), px(600.0)), |window, cx| {
    MobileSkyShield::with_app(test_state(settings, stats), window, cx)
  });
  window
    .update(cx, |game, window, cx| {
      cx.set_reduce_motion(true);
      game.app.screen = Screen::Splash;
      assert!(!game.system_back(window, cx));
      game.app.screen = Screen::Menu { selected: 0 };
      assert!(!game.system_back(window, cx));
      game.app.screen = Screen::Stats;
      game.confirm_stats_reset = true;
      assert!(game.system_back(window, cx));
      assert!(!game.confirm_stats_reset);
      assert!(matches!(game.app.screen, Screen::Stats));
      game.open_settings(cx);
      assert!(game.system_back(window, cx));
      assert!(matches!(game.app.screen, Screen::Stats));
      assert!(game.system_back(window, cx));
      assert!(matches!(game.app.screen, Screen::Menu { .. }));
      game.app.screen = game.app.custom_setup_target().unwrap();
      assert!(game.system_back(window, cx));
      assert!(matches!(game.app.screen, Screen::Menu { .. }));
      game.start_game(Level::Easy, cx);
      assert!(game.app.tutorial_offer_pending());
      assert!(game.system_back(window, cx));
      assert!(!game.app.tutorial_offer_pending());
      assert!(matches!(game.app.screen, Screen::Menu { .. }));
      game.app.start_game(Level::Easy, false);
      assert!(!game.system_back(window, cx));
      assert!(matches!(game.app.screen, Screen::Playing));
      game.open_settings(cx);
      assert!(game.system_back(window, cx));
      assert!(matches!(game.app.screen, Screen::Playing));
      cx.set_reduce_motion(false);
      game.begin_transition(Screen::Stats, cx);
      assert!(game.app.transition.is_some());
      assert!(game.system_back(window, cx));
      game.finish_transition(cx);
      assert!(matches!(game.app.screen, Screen::Menu { .. }));
    })
    .unwrap();
  let _ = std::fs::remove_dir_all(dir);
}

#[gpui::test]
fn system_back_from_settings_returns_to_custom_setup(cx: &mut gpui::TestAppContext) {
  use super::{MobileSkyShield, Screen};
  use gpui::{px, size};

  cx.update(gpui_kit::init);
  let (settings, stats, dir) = temp_paths("system-back-custom-settings");
  let window = cx.open_window(size(px(320.0), px(600.0)), |window, cx| {
    let mut app = test_state(settings, stats);
    app.screen = app.custom_setup_target().unwrap();
    MobileSkyShield::with_app(app, window, cx)
  });
  window
    .update(cx, |game, window, cx| {
      cx.set_reduce_motion(true);
      game.open_settings(cx);
      assert!(matches!(game.app.screen, Screen::Settings));
      assert!(game.system_back(window, cx));
      assert!(matches!(game.app.screen, Screen::CustomSetup(_)));
    })
    .unwrap();
  let _ = std::fs::remove_dir_all(dir);
}

#[gpui::test]
fn achievement_notification_is_shown_during_splash_and_transition(cx: &mut gpui::TestAppContext) {
  use gpui::{VisualTestContext, px, size};
  use skyshield_core::achievements::AchievementId;
  cx.update(gpui_kit::init);
  let (settings, stats, dir) = temp_paths("mobile-achievement-splash");
  let window = cx.open_window(size(px(320.0), px(600.0)), |window, cx| {
    let mut app = test_state(settings, stats);
    app.screen = super::Screen::Splash;
    for _ in 0..100 {
      app.achievements.record_launch();
    }
    let mut view = super::MobileSkyShield::with_app(app, window, cx);
    view.loading = true;
    view
  });
  let mut visual = VisualTestContext::from_window(*window, cx);
  visual.update(|window, cx| {
    let _ = window.draw(cx);
  });
  window
    .update(&mut visual, |game, _, cx| {
      assert_eq!(game.toast_scheduled, Some(AchievementId::GameLaunched100));
      assert!(matches!(game.app.screen, super::Screen::Splash));
      game
        .app
        .begin_transition(super::Screen::Menu { selected: 0 }, true);
      cx.notify();
    })
    .unwrap();
  visual.update(|window, cx| {
    let _ = window.draw(cx);
  });
  window
    .update(&mut visual, |game, _, _| {
      assert_eq!(game.toast_scheduled, Some(AchievementId::GameLaunched100));
    })
    .unwrap();
  let _ = std::fs::remove_dir_all(dir);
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
    let content = cx.new(|cx| super::MobileSkyShield::with_app(app, window, cx));
    gpui_kit::component::Root::new(content, window, cx)
  });

  cx.update(|window, cx| {
    let _ = window.draw(cx);
    let quads = window.painted_quads();
    let card_color: gpui::Hsla =
      gpui::rgb(skyshield_components::gui_theme::GuiPalette::new(false).surface_elevated).into();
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
fn all_twenty_candidates_fit_in_a_short_viewport(cx: &mut gpui::TestAppContext) {
  use super::{Level, MobileSkyShield};
  use gpui::{VisualTestContext, px, size};

  cx.update(gpui_kit::init);
  let (settings, stats, dir) = temp_paths("short-gameplay");
  let viewport = size(px(320.0), px(600.0));
  let window = cx.open_window(viewport, |window, cx| {
    let mut app = test_state(settings, stats);
    app.start_game(Level::Medium, false);
    MobileSkyShield::with_app(app, window, cx)
  });
  VisualTestContext::from_window(*window, cx).update(|window, cx| {
    let _ = window.draw(cx);
  });
  window
    .update(cx, |game, _, _| {
      let buttons = game.candidate_bounds.borrow();
      assert_eq!(buttons.len(), 20);
      assert!(
        buttons
          .iter()
          .all(|bounds| { bounds.size.height >= px(44.0) && bounds.bottom() <= viewport.height }),
        "candidate bounds: {buttons:?}"
      );
    })
    .unwrap();
  let _ = std::fs::remove_dir_all(dir);
}

#[gpui::test]
fn unlimited_tries_still_show_a_segmented_meter(cx: &mut gpui::TestAppContext) {
  use super::{AppState, Level, MobileSkyShield, Screen};
  use gpui::{VisualTestContext, px, rgb, size};
  use skyshield_components::gui_theme::GuiPalette;

  cx.update(|cx| {
    gpui_kit::init(cx);
    gpui_kit::component::Theme::change(gpui_kit::component::ThemeMode::Light, None, cx);
  });
  let window = cx.open_window(size(px(320.0), px(600.0)), |window, cx| {
    let mut app = AppState::with_paths(Screen::Menu { selected: 0 }, None, None);
    app.start_game(Level::Easy, false);
    MobileSkyShield::with_app(app, window, cx)
  });
  VisualTestContext::from_window(*window, cx).update(|window, cx| {
    let _ = window.draw(cx);
    let accent = rgb(GuiPalette::new(false).accent).into();
    let segment_height = 8.0 * window.scale_factor();
    let segments = window.painted_quads().into_iter().filter(|quad| {
      quad.background.as_solid() == Some(accent)
        && quad.bounds.size.height.0 == segment_height
        && quad.bounds.size.width.0 > 0.0
    });
    assert_eq!(segments.count(), 20);
  });
}

#[gpui::test]
fn volume_sliders_keep_independent_values_and_persist_them(cx: &mut gpui::TestAppContext) {
  use super::{AppState, MobileSkyShield, Screen};
  use gpui::{VisualTestContext, px, size};
  use skyshield_core::settings::Settings;

  cx.update(gpui_kit::init);
  let (settings, stats, dir) = temp_paths("volume-sliders");
  let window = cx.open_window(size(px(320.0), px(900.0)), |window, cx| {
    let app = AppState::with_paths(Screen::Settings, Some(settings.clone()), Some(stats));
    MobileSkyShield::with_app(app, window, cx)
  });
  VisualTestContext::from_window(*window, cx).update(|window, cx| {
    let _ = window.draw(cx);
  });
  window
    .update(cx, |game, window, cx| {
      let [music, effects] = game
        .volume_sliders
        .each_ref()
        .map(|slider| slider.read(cx).bounds());
      assert_eq!(music.left(), effects.left());
      assert_eq!(music.right(), effects.right());
      assert!(music.size.width <= px(110.0));
      for (slider, value) in game.volume_sliders.iter().zip([0.0, 100.0]) {
        let bounds = slider.read(cx).bounds();
        assert!(bounds.size.width > px(0.0));
        assert!(bounds.size.height >= px(44.0));
        assert!(bounds.right() <= px(320.0));
        slider.update(cx, |slider, cx| slider.set_value(value, window, cx));
      }
    })
    .unwrap();
  let saved = Settings::load(&settings);
  assert_eq!((saved.music_volume, saved.effects_volume), (0, 100));
  let _ = std::fs::remove_dir_all(dir);
}

#[gpui::test]
fn settings_and_stats_scroll_with_touch_swipes(cx: &mut gpui::TestAppContext) {
  use super::{AppState, MobileSkyShield, Screen};
  use gpui::{TouchEvent, TouchId, TouchPhase, VisualTestContext, point, px, size};

  cx.update(gpui_kit::init);
  for screen in [Screen::Stats, Screen::Settings] {
    let is_stats = matches!(screen, Screen::Stats);
    let window = cx.open_window(size(px(320.0), px(600.0)), |window, cx| {
      let app = AppState::with_paths(screen, None, None);
      MobileSkyShield::with_app(app, window, cx)
    });
    let mut visual = VisualTestContext::from_window(*window, cx);
    let before = visual.update(|window, cx| {
      let _ = window.draw(cx);
      let scale = window.scale_factor();
      window
        .painted_quads()
        .into_iter()
        .find(|quad| {
          let bounds = quad.bounds;
          (bounds.left().0 - 12.0 * scale).abs() < 2.0
            && (bounds.size.width.0 - 44.0 * scale).abs() < 2.0
            && (bounds.size.height.0 - 44.0 * scale).abs() < 2.0
        })
        .expect("back button bounds")
    });

    for (phase, y) in [
      (TouchPhase::Started, 450.0),
      (TouchPhase::Moved, 434.0),
      (TouchPhase::Ended, 434.0),
    ] {
      visual.simulate_event(TouchEvent {
        id: TouchId(1),
        phase,
        position: point(px(160.0), px(y)),
        predicted_position: None,
        force: None,
      });
    }
    visual.update(|window, cx| {
      let _ = window.draw(cx);
      let after = window
        .painted_quads()
        .into_iter()
        .find(|quad| {
          quad.bounds.left() == before.bounds.left()
            && quad.bounds.size == before.bounds.size
            && quad.background.as_solid() == before.background.as_solid()
            && quad.border_color == before.border_color
        })
        .expect("back button remains visible after swipe");
      assert!(
        after.bounds.top() < before.bounds.top(),
        "content did not move upward: before={:?}, after={:?}",
        before.bounds,
        after.bounds
      );
    });
    window
      .update(&mut visual, |game, _, _| {
        assert!(matches!(game.app.screen, Screen::Stats) == is_stats);
        assert!(matches!(game.app.screen, Screen::Stats | Screen::Settings));
        assert!(game.app.transition.is_none());
      })
      .unwrap();
  }
}

#[gpui::test]
fn tapping_ambient_track_select_does_not_change_volume(cx: &mut gpui::TestAppContext) {
  use super::{AppState, MobileSkyShield, Screen};
  use gpui::{TouchEvent, TouchId, TouchPhase, VisualTestContext, point, px, size};

  cx.update(gpui_kit::init);
  let window = cx.open_window(size(px(320.0), px(900.0)), |window, cx| {
    let app = AppState::with_paths(Screen::Settings, None, None);
    MobileSkyShield::with_app(app, window, cx)
  });
  let mut visual = VisualTestContext::from_window(*window, cx);
  visual.update(|window, cx| {
    let _ = window.draw(cx);
  });
  let scale = visual.update(|window, _| window.scale_factor());
  let select = visual
    .update(|window, _| {
      window.painted_quads().into_iter().find_map(|quad| {
        ((quad.bounds.size.width.0 - 170.0 * scale).abs() <= 2.0
          && (quad.bounds.size.height.0 - 44.0 * scale).abs() <= 2.0)
          .then_some(quad.bounds)
      })
    })
    .expect("ambient track select bounds");
  let slider = window
    .update(&mut visual, |game, _, cx| {
      game.volume_sliders[0].read(cx).bounds()
    })
    .unwrap();
  let tap = |visual: &mut VisualTestContext, position| {
    for phase in [TouchPhase::Started, TouchPhase::Ended] {
      visual.simulate_event(TouchEvent {
        id: TouchId(1),
        phase,
        position,
        predicted_position: None,
        force: None,
      });
    }
  };
  tap(&mut visual, slider.center());
  let volume = window
    .update(&mut visual, |game, _, _| game.app.settings.music_volume)
    .unwrap();
  assert_eq!(volume, 50);
  tap(
    &mut visual,
    point(
      px(select.left().0 / scale + 2.0),
      px(select.center().y.0 / scale),
    ),
  );
  visual.update(|window, cx| {
    let _ = window.draw(cx);
    assert!(gpui_kit::base::GlobalState::is_in_deferred_context(cx));
  });
  window
    .update(&mut visual, |game, window, cx| {
      assert!(game.system_back(window, cx));
      assert!(matches!(game.app.screen, Screen::Settings));
    })
    .unwrap();
  visual.update(|_, cx| {
    assert!(!gpui_kit::base::GlobalState::is_in_deferred_context(cx));
  });
  let after = window
    .update(&mut visual, |game, _, _| {
      (
        game.app.settings.music_volume,
        game.app.settings.effects_volume,
        game.app.settings.ambient_track,
      )
    })
    .unwrap();
  assert_eq!(
    after,
    (50, 70, skyshield_core::settings::AmbientTrack::Original)
  );
}

#[gpui::test]
fn volume_bar_accepts_clicks(cx: &mut gpui::TestAppContext) {
  use super::{AppState, GuiPalette, Screen, volume};
  use gpui::{
    AppContext as _, Context, Entity, IntoElement, Modifiers, ParentElement, Render, Styled,
    VisualTestContext, Window, div, point, px, size,
  };
  use gpui_kit::base::slider::SliderState;

  struct Fixture {
    app: AppState,
    sliders: [Entity<SliderState>; 2],
  }
  impl Render for Fixture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
      div()
        .w(px(300.0))
        .flex()
        .items_center()
        .children(volume::volume_control(
          &self.sliders[0],
          "Music".into(),
          true,
          true,
          GuiPalette::new(false),
          cx,
        ))
    }
  }

  cx.update(gpui_kit::init);
  let window = cx.open_window(size(px(320.0), px(100.0)), |_, cx| {
    let app = AppState::with_paths(Screen::Settings, None, None);
    let sliders = [true, false].map(|music| {
      let state = cx.new(|_| SliderState::new().step(10.0).default_value(0.0));
      cx.observe(&state, move |this: &mut Fixture, state, cx| {
        let volume = state.read(cx).value().end() as u8;
        this.app.set_audio_volume(music, volume);
        cx.notify();
      })
      .detach();
      state
    });
    Fixture { app, sliders }
  });
  let mut visual = VisualTestContext::from_window(*window, cx);
  visual.update(|window, cx| {
    let _ = window.draw(cx);
  });
  let bounds = window
    .update(&mut visual, |game, _, cx| game.sliders[0].read(cx).bounds())
    .unwrap();
  let left = point(bounds.left() + px(1.0), bounds.center().y);
  let right = point(bounds.right() - px(1.0), bounds.center().y);
  visual.simulate_click(left, Modifiers::default());
  assert_eq!(
    window
      .update(&mut visual, |game, _, _| game.app.settings.music_volume)
      .unwrap(),
    0
  );
  visual.simulate_click(right, Modifiers::default());
  assert_eq!(
    window
      .update(&mut visual, |game, _, _| game.app.settings.music_volume)
      .unwrap(),
    100
  );
}

#[gpui::test]
fn language_picker_persists_an_override_and_follow_system(cx: &mut gpui::TestAppContext) {
  use super::{AppState, Lang, MobileSkyShield, Screen};
  use gpui::{Focusable, VisualTestContext, px, size};
  use skyshield_core::settings::Settings;

  cx.update(gpui_kit::init);
  let (settings, stats, dir) = temp_paths("language-picker");
  let window = cx.open_window(size(px(320.0), px(600.0)), |window, cx| {
    let app = AppState::with_paths(Screen::Settings, Some(settings.clone()), Some(stats));
    MobileSkyShield::with_app(app, window, cx)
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
  use super::{AppState, MobileSkyShield, Screen, ThemePref};

  use gpui::{Modifiers, VisualTestContext, point, px, size};
  use skyshield_core::settings::Settings;

  cx.update(gpui_kit::init);
  let (settings, _, dir) = temp_paths("theme-grid");
  let window = cx.open_window(size(px(320.0), px(600.0)), |window, cx| {
    let app = AppState::with_paths(Screen::Settings, Some(settings.clone()), None);
    MobileSkyShield::with_app(app, window, cx)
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
  use gpui::{IntoElement, ParentElement, Styled, div, point, px, size};
  use skyshield_components::gui_theme::{
    THEME_PREVIEW_MAX_WIDTH, THEME_PREVIEW_RATIO, theme_preview,
  };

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
        .child(theme_preview(skyshield_core::settings::ThemePref::default()))
        .into_any_element()
    });
  }
}

#[gpui::test]
fn custom_steppers_have_full_size_touch_targets(cx: &mut gpui::TestAppContext) {
  use super::{AppState, CustomField, MobileSkyShield, Screen};
  const MIN_TOUCH_SIZE: f32 = 44.0;
  use gpui::{VisualTestContext, px, rgb, size};
  use skyshield_components::gui_theme::GuiPalette;

  cx.update(|cx| {
    gpui_kit::init(cx);
    gpui_kit::component::Theme::change(gpui_kit::component::ThemeMode::Light, None, cx);
  });
  let window = cx.open_window(size(px(320.0), px(600.0)), |window, cx| {
    let mut app = AppState::with_paths(Screen::Menu { selected: 0 }, None, None);
    let target = app.custom_setup_target().unwrap();
    app.begin_transition(target, false);
    MobileSkyShield::with_app(app, window, cx)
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
    assert_eq!(targets.count(), 2 * (CustomField::ALL.len() - 2));
  });
}

#[gpui::test]
fn saved_reduce_motion_setting_skips_splash_wait_and_reveal(cx: &mut gpui::TestAppContext) {
  use super::{AppState, MobileSkyShield, Screen};
  use gpui_kit::component::theme::{Theme, ThemeMode};

  cx.update(|cx| {
    gpui_kit::init(cx);
    Theme::change(ThemeMode::Light, None, cx);
  });
  let (game, cx) = cx.add_window_view(|window, cx| {
    let mut app = AppState::with_paths(Screen::Splash, None, None);
    app.settings.reduced_motion = true;
    MobileSkyShield::with_app(app, window, cx)
  });
  cx.update(|window, cx| {
    let _ = window.draw(cx);
    assert!(matches!(game.read(cx).app.screen, Screen::Splash));
    assert!(window.simulate_next_frame(cx) > 0);
    let _ = window.draw(cx);
    let game = game.read(cx);
    assert!(matches!(game.app.screen, Screen::Menu { .. }));
    assert!(game.app.transition.is_none());
  });
}

#[gpui::test]
fn actions_complete_active_transitions_before_running(cx: &mut gpui::TestAppContext) {
  use super::{AppState, Level, MobileSkyShield, Screen};

  cx.update(gpui_kit::init);
  let (game, cx) = cx.add_window_view(|window, cx| {
    let mut app = AppState::with_paths(Screen::Menu { selected: 0 }, None, None);
    app.settings.tutorial_completed = true;
    MobileSkyShield::with_app(app, window, cx)
  });
  cx.update(|_, cx| {
    game.update(cx, |game, cx| {
      game.begin_transition(Screen::Stats, cx);
      game.show_menu(cx);
      assert!(matches!(game.app.screen, Screen::Stats));
      assert!(matches!(
        game.app.transition.as_ref().unwrap().target,
        Screen::Menu { .. }
      ));

      game.start_game(Level::Medium, cx);
      assert!(matches!(
        game.app.mission().unwrap().config().level,
        Some(Level::Medium)
      ));
      assert!(matches!(
        game.app.transition.as_ref().unwrap().target,
        Screen::Playing
      ));
      game.finish_transition(cx);
      game.app.mark_playing_frame(std::time::Instant::now());
      let secret = game.app.mission().unwrap().round().secret;

      game.open_settings(cx);
      game.close_settings(cx);
      assert!(matches!(
        game.app.transition.as_ref().unwrap().target,
        Screen::Playing
      ));
      assert!(game.guess(secret, cx));
      assert_eq!(game.app.mission().unwrap().round().attempts, 1);

      game.begin_transition(Screen::Playing, cx);
      game.replay(cx);
      assert_eq!(game.app.mission().unwrap().round().attempts, 0);
    });
  });
}

#[gpui::test]
fn enabling_reduce_motion_setting_finishes_an_active_panel_transition(
  cx: &mut gpui::TestAppContext,
) {
  use super::{AppState, MobileSkyShield, Screen};
  use gpui_kit::component::theme::{Theme, ThemeMode};

  cx.update(|cx| {
    gpui_kit::init(cx);
    Theme::change(ThemeMode::Light, None, cx);
  });
  let (game, cx) = cx.add_window_view(|window, cx| {
    let app = AppState::with_paths(Screen::Menu { selected: 0 }, None, None);
    MobileSkyShield::with_app(app, window, cx)
  });
  cx.update(|window, cx| {
    game.update(cx, |game, cx| {
      game.begin_transition(Screen::Stats, cx);
      assert!(game.app.transition.is_some());
      game.app.settings.reduced_motion = true;
    });
    let _ = window.draw(cx);
    let game = game.read(cx);
    assert!(game.app.transition.is_none());
    assert!(matches!(game.app.screen, Screen::Stats));
  });
}

#[gpui::test]
fn enabling_reduce_motion_finishes_an_active_panel_transition(cx: &mut gpui::TestAppContext) {
  use super::{AppState, MobileSkyShield, Screen};
  use gpui_kit::component::theme::{Theme, ThemeMode};

  cx.update(|cx| {
    gpui_kit::init(cx);
    Theme::change(ThemeMode::Light, None, cx);
  });
  let (game, cx) = cx.add_window_view(|window, cx| {
    let app = AppState::with_paths(Screen::Menu { selected: 0 }, None, None);
    MobileSkyShield::with_app(app, window, cx)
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
  use super::{AppState, Level, MobileSkyShield, Outcome, Phase, Screen};
  use gpui_kit::component::theme::{Theme, ThemeMode};

  cx.update(|cx| {
    gpui_kit::init(cx);
    Theme::change(ThemeMode::Light, None, cx);
    cx.set_reduce_motion(true);
  });
  let (game, cx) = cx.add_window_view(|window, cx| {
    let mut app = AppState::with_paths(Screen::Menu { selected: 0 }, None, None);
    app.settings.tutorial_completed = true;
    MobileSkyShield::with_app(app, window, cx)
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
  use super::{AppState, MobileSkyShield, PALETTE_DURATION, Screen, ThemePref};
  use gpui_kit::component::theme::{Theme, ThemeMode};
  use std::time::Instant;

  cx.update(|cx| {
    gpui_kit::init(cx);
    Theme::change(ThemeMode::Light, None, cx);
  });
  let (game, cx) = cx.add_window_view(|window, cx| {
    MobileSkyShield::with_app(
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
fn appearance_palette_retargets_and_respects_app_reduced_motion(cx: &mut gpui::TestAppContext) {
  use super::{AppState, AppearancePref, MobileSkyShield, PALETTE_DURATION, Screen};
  use gpui_kit::component::theme::{Theme, ThemeMode};
  use std::time::Instant;

  cx.update(|cx| {
    gpui_kit::init(cx);
    Theme::change(ThemeMode::Light, None, cx);
  });
  let (game, cx) = cx.add_window_view(|window, cx| {
    MobileSkyShield::with_app(
      AppState::with_paths(Screen::Settings, None, None),
      window,
      cx,
    )
  });
  cx.update(|window, cx| {
    game.update(cx, |game, cx| {
      game.set_appearance(AppearancePref::Dark, window, cx);
      let transition = game.palette_transition.as_mut().unwrap();
      transition.started = Instant::now() - PALETTE_DURATION / 2;
      let previous = super::PaletteTransition {
        from: transition.from,
        to: transition.to,
        started: transition.started,
      };
      game.set_appearance(AppearancePref::Light, window, cx);
      let retargeted = game.palette_transition.as_ref().unwrap();
      assert_eq!(
        retargeted.from.background,
        previous.palette_at(retargeted.started).background
      );
      game.app.settings.reduced_motion = true;
      game.set_appearance(AppearancePref::Dark, window, cx);
      assert!(game.palette_transition.is_none());
    });
  });
}

#[gpui::test]
fn appearance_override_keeps_the_theme_pair_and_auto_restores_ios_appearance(
  cx: &mut gpui::TestAppContext,
) {
  use super::{AppearancePref, ThemePref};
  use gpui_kit::component::theme::{Theme, ThemeMode};
  use skyshield_core::settings::Settings;

  cx.update(|cx| {
    gpui_kit::init(cx);
    Theme::change(ThemeMode::Light, None, cx);
  });
  let (settings, stats, dir) = temp_paths("ios-preferences");
  let (game, cx) = cx.add_window_view(|window, cx| {
    let app = test_state(settings.clone(), stats);
    super::MobileSkyShield::with_app(app, window, cx)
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

#[gpui::test]
fn home_footer_links_and_version_fit_above_the_safe_area(cx: &mut gpui::TestAppContext) {
  use super::MobileSkyShield;
  use gpui::{VisualTestContext, px, size};

  cx.update(gpui_kit::init);
  let (settings, stats, dir) = temp_paths("home-footer-fit");
  let viewport = size(px(393.0), px(763.0));
  let window = cx.open_window(viewport, |window, cx| {
    let app = test_state(settings, stats);
    MobileSkyShield::with_app(app, window, cx)
  });
  let mut visual = VisualTestContext::from_window(*window, cx);
  visual.update(|window, cx| {
    let _ = window.draw(cx);
  });
  let footer = visual
    .debug_bounds("home-footer")
    .expect("home footer buttons must be laid out");
  let site = visual
    .debug_bounds("home-site-link")
    .expect("home site link must be laid out");
  let version = visual
    .debug_bounds("home-version")
    .expect("home version must be laid out");
  assert!(
    footer.bottom() <= site.top(),
    "footer: {footer:?}, site: {site:?}"
  );
  assert!(site.bottom() <= viewport.height, "site: {site:?}");
  assert!(version.bottom() <= viewport.height, "version: {version:?}");
  assert!(
    site.right() < version.left(),
    "site: {site:?}, version: {version:?}"
  );
  let _ = std::fs::remove_dir_all(dir);
}

#[gpui::test]
fn tutorial_flow_renders_offer_spotlight_and_completion(cx: &mut gpui::TestAppContext) {
  use super::{AppState, Level, MobileSkyShield, Screen};
  use gpui_kit::component::theme::{Theme, ThemeMode};
  use skyshield_core::tutorial::TutorialStep;

  cx.update(|cx| {
    gpui_kit::init(cx);
    Theme::change(ThemeMode::Light, None, cx);
  });
  let (game, cx) = cx.add_window_view(|window, cx| {
    let app = AppState::with_paths(Screen::Menu { selected: 0 }, None, None);
    MobileSkyShield::with_app(app, window, cx)
  });
  cx.update(|window, cx| {
    let _ = window.draw(cx);
    game.update(cx, |game, cx| game.start_game(Level::Easy, cx));
    let _ = window.draw(cx);
    assert!(game.read(cx).app.tutorial_offer_pending());

    game.update(cx, |game, cx| {
      game.accept_tutorial(cx);
      game.finish_transition(cx);
    });
    let _ = window.draw(cx);
    assert_eq!(
      game.read(cx).app.tutorial_step(),
      Some(TutorialStep::Objective)
    );
    for expected in [
      TutorialStep::Radar,
      TutorialStep::Attempts,
      TutorialStep::Countdown,
      TutorialStep::Range,
      TutorialStep::Options,
      TutorialStep::Mechanic,
    ] {
      game.update(cx, |game, cx| {
        game.app.tutorial_next(std::time::Instant::now());
        cx.notify();
      });
      let _ = window.draw(cx);
      assert_eq!(game.read(cx).app.tutorial_step(), Some(expected));
    }
    game.update(cx, |game, cx| {
      game.app.tutorial_next(std::time::Instant::now());
      game.app.mark_playing_frame(std::time::Instant::now());
      cx.notify();
    });
    let _ = window.draw(cx);
    assert_eq!(
      game.read(cx).app.tutorial_step(),
      Some(TutorialStep::Destroy)
    );
    game.update(cx, |game, cx| {
      let secret = game.app.mission().unwrap().round().secret;
      assert!(game.guess(secret, cx));
      game.app.advance_mission(std::time::Instant::now(), true);
      cx.notify();
    });
    let _ = window.draw(cx);
    assert_eq!(
      game.read(cx).app.tutorial_step(),
      Some(TutorialStep::Completed)
    );
    assert!(game.read(cx).app.settings.tutorial_completed);
    game.update(cx, |game, cx| {
      assert!(!game.system_back(window, cx));
      assert!(matches!(game.app.screen, Screen::Playing));
      assert_eq!(game.app.tutorial_step(), Some(TutorialStep::Completed));
      assert!(game.app.transition.is_none());
      game.finish_tutorial(cx);
      game.finish_transition(cx);
    });
    let _ = window.draw(cx);
    assert!(matches!(game.read(cx).app.screen, Screen::Menu { .. }));
    assert!(game.read(cx).app.tutorial_step().is_none());
  });
}

#[gpui::test]
fn tutorial_spotlight_tracks_radar_after_resize(cx: &mut gpui::TestAppContext) {
  use super::{AppState, Level, MobileSkyShield, Screen};
  use gpui::{VisualTestContext, px, size};
  use skyshield_core::tutorial::TutorialStep;

  cx.update(gpui_kit::init);
  let window = cx.open_window(size(px(320.0), px(900.0)), |window, cx| {
    let app = AppState::with_paths(Screen::Menu { selected: 0 }, None, None);
    MobileSkyShield::with_app(app, window, cx)
  });
  let mut visual = VisualTestContext::from_window(*window, cx);
  visual.update(|window, cx| {
    let _ = window.draw(cx);
  });
  window
    .update(&mut visual, |game, _, cx| {
      game.start_game(Level::Easy, cx);
      game.accept_tutorial(cx);
      game.finish_transition(cx);
      game.app.tutorial_next(std::time::Instant::now());
      cx.notify();
    })
    .unwrap();
  visual.update(|window, cx| {
    let _ = window.draw(cx);
  });
  let before = window
    .update(&mut visual, |game, _, _| {
      assert_eq!(game.app.tutorial_step(), Some(TutorialStep::Radar));
      game.tutorial_target_bounds().expect("radar bounds")
    })
    .unwrap();
  cx.simulate_window_resize(window.into(), size(px(360.0), px(900.0)));
  visual.update(|window, cx| {
    let _ = window.draw(cx);
  });
  let after = window
    .update(&mut visual, |game, _, _| {
      game.tutorial_target_bounds().expect("resized radar bounds")
    })
    .unwrap();
  assert!(before.origin.x >= px(0.0) && before.origin.x + before.size.width <= px(320.0));
  assert!(after.origin.x >= px(0.0) && after.origin.x + after.size.width <= px(360.0));
  assert!(after.origin.y >= px(0.0) && after.origin.y + after.size.height <= px(900.0));
  assert!((f32::from(before.center().x) - 160.0).abs() < 1.0);
  assert!((f32::from(after.center().x) - 180.0).abs() < 1.0);
}
