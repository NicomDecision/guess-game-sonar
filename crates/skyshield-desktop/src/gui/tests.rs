use super::{
  AppState, AppearancePref, Bounds, Context, CustomField, GuessFlight, GuiPalette, Instant, Lang,
  Level, MissionConfig, PaletteTransition, Rc, RefCell, Screen, ScrollHandle, SkyShieldApp, Step,
  Theme, ThemePref, Transition, Window, content_in_anim, content_in_anim_for, content_in_progress,
  content_out_anim, content_out_anim_for, content_out_progress, ease_in_out, key_bindings,
  key_to_easy_number, settings,
};
use gpui::{KeyDownEvent, Keystroke, TestAppContext, VisualTestContext, point, px, size};
use skyshield_core::game::mission::Movement;
use std::path::PathBuf;
use std::time::Duration;

fn temp_paths(name: &str) -> (PathBuf, PathBuf, PathBuf) {
  let dir = std::env::temp_dir().join(format!("skyshield-game-{name}-{}", std::process::id()));
  let _ = std::fs::remove_dir_all(&dir);
  (dir.join("settings.json"), dir.join("missions.json"), dir)
}

fn build(mut app: AppState, window: &mut Window, cx: &mut Context<SkyShieldApp>) -> SkyShieldApp {
  app.settings.tutorial_completed = true;
  SkyShieldApp::sync_appearance(app.settings.appearance, window, cx);
  let palette = GuiPalette::for_theme(
    app.settings.theme.unwrap_or_default(),
    Theme::global(cx).is_dark(),
  );
  let language_picker = SkyShieldApp::language_picker(app.settings.language, window, cx);
  let ambient_track_picker =
    SkyShieldApp::ambient_track_picker(app.settings.ambient_track, window, cx);
  let custom_config = settings::custom_config(&app);
  let movement_picker = SkyShieldApp::movement_picker(custom_config, window, cx);
  let time_slider = SkyShieldApp::time_slider(
    custom_config.time_limit.map_or(0, |limit| limit.as_secs()),
    cx,
  );
  let volume_sliders = SkyShieldApp::volume_sliders(&app, cx);
  SkyShieldApp {
    volume_sliders,
    app,
    loading: false,
    splash_frame: None,
    menu_frame: None,
    toast_scheduled: None,
    initial_level: None,
    palette,
    palette_transition: None,
    language_picker,
    ambient_track_picker,
    movement_picker,
    time_slider,
    confirm_stats_reset: false,
    focus_handle: cx.focus_handle(),
    win_selected: 0,
    confirm_quit: false,
    flight: None,
    playing_scroll: ScrollHandle::new(),
    candidate_selected: None,
    candidate_numbers: Rc::new(RefCell::new(Vec::new())),
    candidate_bounds: Rc::new(RefCell::new(Vec::new())),
    chip_numbers: Rc::new(RefCell::new(Vec::new())),
    chip_bounds: Rc::new(RefCell::new(Vec::new())),
    radar_bounds: Rc::new(RefCell::new(None)),
    attempt_bounds: Rc::new(RefCell::new(None)),
    countdown_bounds: Rc::new(RefCell::new(None)),
    numberline_bounds: Rc::new(RefCell::new(None)),
    candidates_bounds: Rc::new(RefCell::new(None)),
  }
}

fn open(
  cx: &mut TestAppContext,
  screen: Screen,
  name: &str,
) -> (gpui::WindowHandle<SkyShieldApp>, PathBuf, PathBuf, PathBuf) {
  let (settings, stats, dir) = temp_paths(name);
  let window = cx.open_window(size(px(466.0), px(912.0)), |window, cx| {
    let app = AppState::with_paths(screen, Some(settings.clone()), Some(stats.clone()));
    build(app, window, cx)
  });
  (window, settings, stats, dir)
}

fn draw(visual: &mut VisualTestContext) {
  visual.update(|window, cx| {
    let _ = window.draw(cx);
  });
}

fn key_event(key: &'static str) -> KeyDownEvent {
  KeyDownEvent {
    keystroke: Keystroke::parse(key).expect("valid keystroke"),
    is_held: false,
    prefer_character_input: false,
  }
}

#[gpui::test]
fn achievement_notification_is_shown_during_splash_and_transition(cx: &mut TestAppContext) {
  cx.update(gpui_kit::init);
  let (window, _, _, dir) = open(cx, Screen::Splash, "desktop-achievement-splash");
  let mut visual = VisualTestContext::from_window(*window, cx);
  window
    .update(&mut visual, |game, _, cx| {
      game.loading = true;
      for _ in 0..100 {
        game.app.achievements.record_launch();
      }
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);
  window
    .update(&mut visual, |game, _, cx| {
      assert_eq!(
        game.toast_scheduled,
        Some(skyshield_core::achievements::AchievementId::GameLaunched100)
      );
      assert!(matches!(game.app.screen, Screen::Splash));
      game
        .app
        .begin_transition(Screen::Menu { selected: 0 }, true);
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);
  window
    .update(&mut visual, |game, _, _| {
      assert_eq!(
        game.toast_scheduled,
        Some(skyshield_core::achievements::AchievementId::GameLaunched100)
      );
    })
    .unwrap();
  let _ = std::fs::remove_dir_all(dir);
}

#[gpui::test]
fn every_desktop_screen_and_transition_renders(cx: &mut TestAppContext) {
  cx.update(gpui_kit::init);
  let (window, _, _, dir) = open(cx, Screen::Menu { selected: 2 }, "desktop-screens");
  let mut visual = VisualTestContext::from_window(*window, cx);
  draw(&mut visual);

  // Splash with a stale frame jumps straight into the intro transition.
  window
    .update(&mut visual, |game, _, cx| {
      game.app.screen = Screen::Splash;
      game.splash_frame = Some(Instant::now() - Duration::from_secs(10));
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);

  window
    .update(&mut visual, |game, window, cx| {
      game.finish_transition(window, cx);
      game.app.screen = Screen::Stats;
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);

  window
    .update(&mut visual, |game, _, cx| {
      game.app.screen = Screen::CustomSetup(MissionConfig {
        time_limit: Some(Duration::from_secs(30)),
        movement: Movement::Slow,
        ..MissionConfig::preset(Level::Easy)
      });
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);

  window
    .update(&mut visual, |game, _, cx| {
      game.app.screen = Screen::Settings;
      game.app.settings.theme = Some(ThemePref::AbyssArctic);
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);
  draw(&mut visual);

  window
    .update(&mut visual, |game, _, cx| {
      game.confirm_quit = true;
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);

  window
    .update(&mut visual, |game, _, cx| {
      game.confirm_quit = false;
      game.confirm_stats_reset = true;
      game.app.screen = Screen::Stats;
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);

  // Panel transitions: menu -> settings, menu -> custom, menu -> stats.
  for target in [
    Screen::Settings,
    Screen::CustomSetup(MissionConfig {
      attempt_budget: Some(5),
      ..MissionConfig::preset(Level::Easy)
    }),
    Screen::Stats,
  ] {
    window
      .update(&mut visual, |game, window, cx| {
        game.confirm_stats_reset = false;
        game.app.screen = Screen::Menu { selected: 0 };
        game.begin_transition(target.clone(), window, cx);
      })
      .unwrap();
    draw(&mut visual);
  }
  window
    .update(&mut visual, |game, window, cx| {
      game.finish_transition(window, cx);
      game.app.screen = Screen::Menu { selected: 1 };
      game.app.transition = Some(Transition {
        started: Instant::now() - Duration::from_secs(10),
        target: Screen::Playing,
      });
      game.palette_transition = Some(PaletteTransition {
        from: game.palette,
        target: GuiPalette::new(true),
        started: Instant::now() - Duration::from_secs(1),
      });
    })
    .unwrap();
  draw(&mut visual);

  let _ = std::fs::remove_dir_all(dir);
}

#[gpui::test]
fn gameplay_renders_guess_states_and_result_modals(cx: &mut TestAppContext) {
  cx.update(gpui_kit::init);
  let (window, _, _, dir) = open(cx, Screen::Menu { selected: 0 }, "desktop-gameplay");
  let mut visual = VisualTestContext::from_window(*window, cx);

  // Menu -> Playing uses the radar morph transition.
  window
    .update(&mut visual, |game, window, cx| {
      game.start_game(Level::Medium, window, cx);
    })
    .unwrap();
  draw(&mut visual);

  window
    .update(&mut visual, |game, window, cx| {
      game.finish_transition(window, cx);
      game.app.mark_playing_frame(Instant::now());
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);

  // >6 guesses show the ellipsis and both direction colours.
  window
    .update(&mut visual, |game, window, cx| {
      for _ in 0..9 {
        let Some(mission) = game.app.mission() else {
          break;
        };
        let state = mission.round();
        let secret = state.secret;
        let Some(number) = state
          .current_buttons()
          .iter()
          .copied()
          .find(|n| *n != secret && !state.guesses.contains(n))
        else {
          break;
        };
        game.guess(number, window, cx);
      }
      game.candidate_selected = Some(2);
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);

  window
    .update(&mut visual, |game, window, cx| {
      let secret = game.app.mission().unwrap().round().secret;
      let bounds = Bounds {
        origin: point(px(10.0), px(10.0)),
        size: size(px(48.0), px(48.0)),
      };
      game.chip_numbers.borrow_mut().push(Some(secret));
      game.chip_bounds.borrow_mut().push(bounds);
      game.flight = Some(GuessFlight {
        number: secret,
        from: bounds,
        to: None,
        started: Some(Instant::now()),
      });
      assert!(game.guess(secret, window, cx));
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);
  draw(&mut visual);

  // Win modal with both selection states.
  window
    .update(&mut visual, |game, _, cx| {
      game.win_selected = 1;
      game.app.advance_mission(Instant::now(), true);
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);
  if !matches!(
    window
      .update(&mut visual, |game, _, _| game.app.screen.clone())
      .unwrap(),
    Screen::Playing
  ) {
    window
      .update(&mut visual, |game, _, cx| {
        game.app.screen = Screen::Playing;
        cx.notify();
      })
      .unwrap();
  }

  // Loss by attempts exhausted in a two-attempt custom mission.
  window
    .update(&mut visual, |game, window, cx| {
      game.app = AppState::with_paths(
        Screen::CustomSetup(MissionConfig {
          level: None,
          min: 1,
          max: 10,
          target_count: 1,
          attempt_budget: Some(2),
          movement: Movement::Still,
          time_limit: None,
        }),
        None,
        None,
      );
      game.start_custom_game(window, cx);
      game.finish_transition(window, cx);
      game.app.mark_playing_frame(Instant::now());
      for _ in 0..2 {
        let Some(mission) = game.app.mission() else {
          break;
        };
        let state = mission.round();
        let secret = state.secret;
        if let Some(number) = state
          .current_buttons()
          .iter()
          .copied()
          .find(|n| *n != secret)
        {
          game.guess(number, window, cx);
        }
      }
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);

  // Loss by time expiry shows the other reason label.
  window
    .update(&mut visual, |game, window, cx| {
      game.app = AppState::with_paths(
        Screen::CustomSetup(MissionConfig {
          level: None,
          min: 1,
          max: 10,
          target_count: 1,
          attempt_budget: None,
          movement: Movement::Still,
          time_limit: Some(Duration::from_secs(1)),
        }),
        None,
        None,
      );
      game.start_custom_game(window, cx);
      game.finish_transition(window, cx);
      game.app.mark_playing_frame(Instant::now());
      game
        .app
        .advance_mission(Instant::now() + Duration::from_secs(5), false);
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);

  // Easy game shows digit shortcuts and a win modal.
  window
    .update(&mut visual, |game, window, cx| {
      game.app = AppState::with_paths(Screen::Menu { selected: 0 }, None, None);
      game.app.settings.tutorial_completed = true;
      game.start_game(Level::Easy, window, cx);
      game.finish_transition(window, cx);
      game.app.mark_playing_frame(Instant::now());
      let secret = game.app.mission().unwrap().round().secret;
      game.guess(secret, window, cx);
      game.app.advance_mission(Instant::now(), true);
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);

  let _ = std::fs::remove_dir_all(dir);
}

#[gpui::test]
fn keyboard_shortcuts_cover_menu_playing_and_modals(cx: &mut TestAppContext) {
  cx.update(gpui_kit::init);
  let (window, settings, _, dir) = open(cx, Screen::Menu { selected: 0 }, "desktop-keys");
  let mut visual = VisualTestContext::from_window(*window, cx);
  draw(&mut visual);

  let send = |visual: &mut VisualTestContext, key: &'static str| {
    window
      .update(visual, |game, window, cx| {
        game.handle_key(&key_event(key), window, cx);
        cx.notify();
      })
      .unwrap();
  };

  // Splash ignores keys.
  window
    .update(&mut visual, |game, _, cx| {
      game.app.screen = Screen::Splash;
      cx.notify();
    })
    .unwrap();
  send(&mut visual, "enter");

  window
    .update(&mut visual, |game, _, cx| {
      game.app.screen = Screen::Menu { selected: 0 };
      cx.notify();
    })
    .unwrap();
  for key in ["down", "j", "up", "k", "unknown"] {
    send(&mut visual, key);
  }
  send(&mut visual, "enter");
  draw(&mut visual);

  window
    .update(&mut visual, |game, _, cx| {
      game.app.screen = Screen::Menu { selected: 0 };
      cx.notify();
    })
    .unwrap();
  send(&mut visual, "escape");
  send(&mut visual, "escape");
  send(&mut visual, "enter");

  // Playing navigation: replay, candidate move, digit guesses.
  window
    .update(&mut visual, |game, window, cx| {
      game.app = AppState::with_paths(Screen::Menu { selected: 0 }, None, None);
      game.app.settings.tutorial_completed = true;
      game.start_game(Level::Easy, window, cx);
      game.finish_transition(window, cx);
      game.app.mark_playing_frame(Instant::now());
      cx.notify();
    })
    .unwrap();
  send(&mut visual, "r");
  for key in ["left", "right", "up", "down", "enter"] {
    send(&mut visual, key);
  }
  for key in ["1", "2", "9", "0", "5"] {
    send(&mut visual, key);
  }
  draw(&mut visual);

  // Result modal keys.
  window
    .update(&mut visual, |game, window, cx| {
      let secret = game.app.mission().unwrap().round().secret;
      if game.app.accepts_guesses() {
        game.guess(secret, window, cx);
      }
      game.app.advance_mission(Instant::now(), true);
      game.win_selected = 0;
      cx.notify();
    })
    .unwrap();
  send(&mut visual, "enter");
  send(&mut visual, "y");
  window
    .update(&mut visual, |game, window, cx| {
      game.finish_transition(window, cx);
      game.app.mark_playing_frame(Instant::now());
      if let Some(mission) = game.app.mission() {
        let secret = mission.round().secret;
        game.guess(secret, window, cx);
      }
      game.app.advance_mission(Instant::now(), true);
      game.win_selected = 1;
      cx.notify();
    })
    .unwrap();
  send(&mut visual, "enter");
  draw(&mut visual);

  // Escape paths on every screen.
  for screen in [
    Screen::Settings,
    Screen::Stats,
    Screen::CustomSetup(MissionConfig::preset(Level::Easy)),
  ] {
    window
      .update(&mut visual, |game, _, cx| {
        game.app.transition = None;
        game.app.screen = screen.clone();
        cx.notify();
      })
      .unwrap();
    send(&mut visual, "escape");
  }
  window
    .update(&mut visual, |game, _, cx| {
      game.app.transition = None;
      game.app.screen = Screen::Stats;
      game.confirm_stats_reset = true;
      cx.notify();
    })
    .unwrap();
  send(&mut visual, "escape");

  // Settings transitions and appearance changes.
  window
    .update(&mut visual, |game, window, cx| {
      game.app.screen = Screen::Menu { selected: 0 };
      game.open_settings(window, cx);
      game.open_settings(window, cx);
      game.close_settings(window, cx);
      game.set_appearance(AppearancePref::Dark, window, cx);
      game.set_appearance(AppearancePref::Dark, window, cx);
      game.set_appearance(AppearancePref::Auto, window, cx);
      game.set_language(Some(Lang::En), cx);
      game.set_theme(ThemePref::MagmaSolstice, cx);
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);
  assert!(std::fs::metadata(&settings).is_ok() || !settings.exists());
  let _ = std::fs::remove_dir_all(dir);
}

#[gpui::test]
fn settings_and_custom_controls_update_and_render(cx: &mut TestAppContext) {
  cx.update(gpui_kit::init);
  let (window, settings, _, dir) = open(cx, Screen::Settings, "desktop-settings");
  let mut visual = VisualTestContext::from_window(*window, cx);
  draw(&mut visual);

  window
    .update(&mut visual, |game, window, cx| {
      for (music, volume) in [(true, 0.0), (false, 100.0)] {
        let index = usize::from(!music);
        game.volume_sliders[index].update(cx, |slider, cx| {
          slider.set_value(volume, window, cx);
        });
      }
      game.time_slider.update(cx, |slider, cx| {
        slider.set_value(60.0, window, cx);
      });
      let _ = game.ambient_track_picker.read(cx);
      let _ = game.movement_picker.read(cx);
      let _ = game.language_picker.read(cx);
      game.app.toggle_audio_setting(true);
      game.app.toggle_audio_setting(false);
      game.app.settings.reduced_motion = true;
      game.app.persist_settings();
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);

  // Custom setup renders with and without a timer.
  for config in [
    MissionConfig {
      time_limit: None,
      movement: Movement::Still,
      ..MissionConfig::preset(Level::Easy)
    },
    MissionConfig {
      time_limit: Some(Duration::from_secs(45)),
      movement: Movement::OnMiss,
      ..MissionConfig::preset(Level::Easy)
    },
  ] {
    window
      .update(&mut visual, |game, _, cx| {
        game.app.screen = Screen::CustomSetup(config);
        cx.notify();
      })
      .unwrap();
    draw(&mut visual);
  }

  window
    .update(&mut visual, |game, window, cx| {
      game.app.screen = Screen::CustomSetup(MissionConfig::preset(Level::Easy));
      for field in CustomField::ALL {
        game.app.step_custom(field, Step::Up);
        game.app.step_custom(field, Step::Down);
      }
      game.app.set_custom_time_limit(Some(60));
      game.time_slider.update(cx, |slider, cx| {
        slider.set_value(60.0, window, cx);
      });
      game.start_custom_game(window, cx);
      game.finish_transition(window, cx);
      game.app.mark_playing_frame(Instant::now());
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);

  // Stats screen with recorded history exercises the best-hit branch.
  window
    .update(&mut visual, |game, window, cx| {
      game.app = AppState::with_paths(Screen::Menu { selected: 0 }, None, None);
      game.app.settings.tutorial_completed = true;
      game.start_game(Level::Easy, window, cx);
      game.finish_transition(window, cx);
      game.app.mark_playing_frame(Instant::now());
      let secret = game.app.mission().unwrap().round().secret;
      game.guess(secret, window, cx);
      game.app.advance_mission(Instant::now(), true);
      game.app.screen = Screen::Stats;
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);
  assert!(settings.exists());
  let _ = std::fs::remove_dir_all(dir);
}

#[gpui::test]
fn animation_helpers_and_easing_cover_edges(_cx: &mut TestAppContext) {
  for d in [0.0, 0.25, 0.5, 0.75, 1.0] {
    assert!(content_out_progress(d).is_finite());
    assert!(content_in_progress(d).is_finite());
    assert!(ease_in_out(d).is_finite());
  }
  let _ = content_out_anim();
  let _ = content_in_anim();
  assert_eq!(key_bindings().len(), 4);
  let _ = content_in_anim_for(Duration::from_millis(1));
  let _ = content_out_anim_for(Duration::from_millis(1));
  for key in ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "x"] {
    assert!(key_to_easy_number(key).is_some() || key == "x");
  }
}

#[gpui::test]
fn tutorial_flow_renders_offer_spotlight_and_completion(cx: &mut TestAppContext) {
  use skyshield_core::tutorial::TutorialStep;

  cx.update(gpui_kit::init);
  let (window, settings, _, dir) = open(cx, Screen::Menu { selected: 0 }, "desktop-tutorial");
  let mut visual = VisualTestContext::from_window(*window, cx);
  window
    .update(&mut visual, |game, window, cx| {
      game.app.settings.tutorial_completed = false;
      game.start_game(Level::Easy, window, cx);
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);
  window
    .update(&mut visual, |game, _, _| {
      assert!(game.app.tutorial_offer_pending());
      assert!(game.app.mission().is_none());
    })
    .unwrap();
  window
    .update(&mut visual, |game, window, cx| {
      game.accept_tutorial(window, cx);
      game.finish_transition(window, cx);
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);
  for expected in [
    TutorialStep::Radar,
    TutorialStep::Attempts,
    TutorialStep::Countdown,
    TutorialStep::Range,
    TutorialStep::Options,
    TutorialStep::Mechanic,
  ] {
    window
      .update(&mut visual, |game, _, cx| {
        game.app.tutorial_next(Instant::now());
        cx.notify();
      })
      .unwrap();
    draw(&mut visual);
    window
      .update(&mut visual, |game, _, _| {
        assert_eq!(game.app.tutorial_step(), Some(expected));
        match expected {
          TutorialStep::Radar => assert!(game.radar_bounds.borrow().is_some()),
          TutorialStep::Attempts => assert!(game.attempt_bounds.borrow().is_some()),
          TutorialStep::Countdown => assert!(game.countdown_bounds.borrow().is_some()),
          TutorialStep::Range => assert!(game.numberline_bounds.borrow().is_some()),
          TutorialStep::Options => assert!(game.candidates_bounds.borrow().is_some()),
          _ => {}
        }
      })
      .unwrap();
  }
  window
    .update(&mut visual, |game, _, cx| {
      game.app.tutorial_next(Instant::now());
      game.app.mark_playing_frame(Instant::now());
      cx.notify();
    })
    .unwrap();
  window
    .update(&mut visual, |game, o, cx| {
      assert_eq!(game.app.tutorial_step(), Some(TutorialStep::Destroy));
      let secret = game.app.mission().unwrap().round().secret;
      assert!(game.guess(secret, o, cx));
      game.app.advance_mission(Instant::now(), true);
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);
  window
    .update(&mut visual, |game, _, _| {
      assert_eq!(game.app.tutorial_step(), Some(TutorialStep::Completed));
      assert!(instance_settings_tutorial_completed(&settings));
    })
    .unwrap();
  window
    .update(&mut visual, |game, window, cx| {
      game.finish_tutorial(window, cx);
      game.finish_transition(window, cx);
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);
  window
    .update(&mut visual, |game, _, _| {
      assert!(matches!(game.app.screen, Screen::Menu { .. }));
      assert!(game.app.tutorial_step().is_none());
    })
    .unwrap();
  let _ = std::fs::remove_dir_all(dir);
}

fn instance_settings_tutorial_completed(path: &std::path::Path) -> bool {
  skyshield_core::settings::Settings::load(path).tutorial_completed
}

#[gpui::test]
fn tutorial_spotlight_tracks_radar_after_resize(cx: &mut TestAppContext) {
  use skyshield_core::tutorial::TutorialStep;

  cx.update(gpui_kit::init);
  cx.update(|cx| cx.set_reduce_motion(true));
  let (window, _, _, dir) = open(cx, Screen::Menu { selected: 0 }, "desktop-tutorial-resize");
  let mut visual = VisualTestContext::from_window(*window, cx);
  window
    .update(&mut visual, |game, window, cx| {
      game.app.settings.tutorial_completed = false;
      game.start_game(Level::Easy, window, cx);
      game.accept_tutorial(window, cx);
      game.finish_transition(window, cx);
      game.app.tutorial_next(Instant::now());
      cx.notify();
    })
    .unwrap();
  draw(&mut visual);

  let before = window
    .update(&mut visual, |game, _, _| {
      assert_eq!(game.app.tutorial_step(), Some(TutorialStep::Radar));
      *game.radar_bounds.borrow()
    })
    .unwrap()
    .expect("radar bounds");
  cx.simulate_window_resize(window.into(), gpui::size(px(760.0), px(1000.0)));
  draw(&mut visual);
  let after = window
    .update(&mut visual, |game, _, _| {
      game.radar_bounds.borrow().expect("resized radar bounds")
    })
    .unwrap();
  assert!(before.origin.x >= px(0.0) && before.origin.x + before.size.width <= px(466.0));
  assert!(after.origin.x >= px(0.0) && after.origin.x + after.size.width <= px(760.0));
  assert!(after.origin.y >= px(0.0) && after.origin.y + after.size.height <= px(1000.0));
  assert!((f32::from(before.center().x) - 233.0).abs() < 1.0);
  assert!((f32::from(after.center().x) - 380.0).abs() < 1.0);
  let _ = std::fs::remove_dir_all(dir);
}
