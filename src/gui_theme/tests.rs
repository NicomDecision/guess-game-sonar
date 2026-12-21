use super::*;

#[test]
fn smooth_switch_interpolates_and_reverses_without_jumping() {
  let start = Instant::now();
  let mut motion = SwitchMotion {
    target: 0.0,
    from: 0.0,
    started: start - SWITCH_DURATION,
  };
  assert_eq!(motion.update(1.0, false, start, true), 0.0);
  let quarter = start + SWITCH_DURATION / 4;
  let position = motion.update(1.0, false, quarter, true);
  assert!((position - 0.15625).abs() < 0.0001);
  assert_eq!(motion.update(0.0, false, quarter, true), position);
  let reverse_midpoint = motion.update(0.0, false, quarter + SWITCH_DURATION / 2, true);
  assert!((reverse_midpoint - position / 2.0).abs() < 0.0001);
  assert_eq!(
    motion.update(0.0, false, quarter + SWITCH_DURATION, true),
    0.0
  );
}

#[test]
fn smooth_switch_snaps_and_stays_put_when_motion_is_reduced() {
  let start = Instant::now();
  let mut motion = SwitchMotion {
    target: 0.0,
    from: 0.0,
    started: start - SWITCH_DURATION,
  };
  motion.update(1.0, false, start, true);
  let now = start + SWITCH_DURATION / 4;
  assert_eq!(motion.update(0.5, true, now, true), 0.5);
  assert_eq!(motion.update(0.5, false, now, true), 0.5);
  assert_eq!(motion.update(0.5, false, now + SWITCH_DURATION, true), 0.5);
}

fn contrast(a: u32, b: u32) -> f32 {
  let (la, lb) = (luminance(a), luminance(b));
  let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
  (hi + 0.05) / (lo + 0.05)
}

#[test]
fn palette_interpolation_blends_every_channel_and_clamps_progress() {
  let from = GuiPalette {
    background: 0x001020,
    surface: 0x001020,
    surface_elevated: 0x001020,
    foreground: 0xFFFFFF,
    muted: 0xFFFFFF,
    accent: 0xFFFFFF,
    cold: 0xFFFFFF,
    warm: 0xFFFFFF,
    hot: 0xFFFFFF,
    win: 0xFFFFFF,
  };
  let to = GuiPalette {
    background: 0x204060,
    surface: 0x204060,
    surface_elevated: 0x204060,
    foreground: 0xE0F0FF,
    muted: 0xE0F0FF,
    accent: 0xE0F0FF,
    cold: 0xE0F0FF,
    warm: 0xE0F0FF,
    hot: 0xE0F0FF,
    win: 0xE0F0FF,
  };
  let midpoint = GuiPalette {
    background: 0x102840,
    surface: 0x102840,
    surface_elevated: 0x102840,
    foreground: 0xF0F8FF,
    muted: 0xF0F8FF,
    accent: 0xF0F8FF,
    cold: 0xF0F8FF,
    warm: 0xF0F8FF,
    hot: 0xF0F8FF,
    win: 0xF0F8FF,
  };
  assert_eq!(from.interpolate(to, 0.5), midpoint);
  assert_eq!(from.interpolate(to, -1.0), from);
  assert_eq!(from.interpolate(to, 2.0), to);
  assert_eq!(from.interpolate(to, f32::NAN), from);
  assert_eq!(to.interpolate(from, 0.5), midpoint);
}

#[test]
fn transitions_and_retargeting_keep_palette_text_readable() {
  let palettes: Vec<_> = THEME_OPTIONS
    .into_iter()
    .flat_map(|(theme, _)| [false, true].map(move |dark| GuiPalette::for_theme(theme, dark)))
    .collect();
  let assert_readable = |palette: GuiPalette| {
    for surface in [
      palette.background,
      palette.surface,
      palette.surface_elevated,
    ] {
      for text in [
        palette.foreground,
        palette.muted,
        palette.accent,
        palette.cold,
        palette.warm,
        palette.hot,
        palette.win,
      ] {
        assert!(
          contrast(text, surface) >= 4.5,
          "{text:#08X} on {surface:#08X}: {:.2}",
          contrast(text, surface)
        );
      }
    }
  };
  for &from in &palettes {
    for &to in &palettes {
      for step in 0..=100 {
        let palette = from.interpolate(to, step as f32 / 100.0);
        assert_readable(palette);
        for &next in &palettes {
          for progress in [0.0, 0.25, 0.5, 0.75, 1.0] {
            assert_readable(palette.interpolate(next, progress));
          }
        }
      }
    }
  }
}

#[test]
fn every_theme_is_readable() {
  for (theme, _) in THEME_OPTIONS {
    for dark in [false, true] {
      let p = GuiPalette::for_theme(theme, dark);
      for surface in [p.background, p.surface, p.surface_elevated] {
        for text in [
          p.foreground,
          p.muted,
          p.accent,
          p.cold,
          p.warm,
          p.hot,
          p.win,
        ] {
          let ratio = contrast(text, surface);
          assert!(
            ratio >= 4.5,
            "{theme:?} (dark={dark}): {text:#08X} on {surface:#08X} is {ratio:.2}:1"
          );
        }
      }
    }
  }
}

#[test]
fn filled_modal_buttons_are_readable_in_every_theme() {
  for (theme, _) in THEME_OPTIONS {
    for system_dark in [false, true] {
      let p = GuiPalette::for_theme(theme, system_dark);
      for fill in [p.accent, p.hot, p.win] {
        let ratio = contrast(on_fill_color(fill), fill);
        assert!(
          ratio >= 4.5,
          "{theme:?}: label on {fill:#08X} is {ratio:.2}:1"
        );
      }
    }
  }
}

#[test]
fn stat_emoji_assets_are_svg() {
  for kind in [
    StatEmoji::Wins,
    StatEmoji::Played,
    StatEmoji::Rate,
    StatEmoji::Best,
  ] {
    assert!(kind.svg().starts_with(b"<svg"));
  }
}

#[test]
fn stat_emoji_rasterizes_in_color() {
  for kind in [
    StatEmoji::Wins,
    StatEmoji::Played,
    StatEmoji::Rate,
    StatEmoji::Best,
  ] {
    let image = kind.render_image();
    let size = image.size(0);
    assert!(
      size.width.0 > 0 && size.height.0 > 0,
      "rasterized size is zero"
    );
    let bytes = image.as_bytes(0).expect("emoji frame data");
    assert!(!bytes.is_empty());

    // Twemoji fills are colored; a correct render produces more than one
    // distinct BGRA pixel (a blank or alpha-mask frame would not).
    let mut distinct = std::collections::HashSet::new();
    for px in bytes.as_chunks::<4>().0 {
      distinct.insert((px[0], px[1], px[2], px[3]));
      if distinct.len() > 1 {
        break;
      }
    }
    assert!(distinct.len() > 1, "emoji rasterized as a flat/blank frame");
  }
}

#[test]
fn every_theme_matches_bundled_design_tokens() {
  let tokens: serde_json::Value =
    serde_json::from_str(include_str!("../../assets/neboshchyt/theme/tokens.json")).unwrap();
  for ((theme, _), (dark, light)) in THEME_OPTIONS.into_iter().zip([
    ("abyss", "arctic"),
    ("magma", "solstice"),
    ("voltaic", "bloom"),
    ("cypress", "glacier"),
  ]) {
    for (dark, name) in [(true, dark), (false, light)] {
      let palette = GuiPalette::for_theme(theme, dark);
      for (name_of_role, actual) in [
        ("background", palette.background),
        ("panel", palette.surface),
        ("text", palette.foreground),
        ("muted", palette.muted),
        ("accent", palette.accent),
        ("warning", palette.warm),
        ("failure", palette.hot),
        ("success", palette.win),
      ] {
        let expected = tokens[name][name_of_role].as_str().unwrap();
        assert_eq!(format!("#{actual:06X}"), expected, "{name} {name_of_role}");
      }
    }
  }
}

#[test]
fn mission_panel_icons_are_available() {
  for icon in [
    MissionIcon::Back,
    MissionIcon::Training,
    MissionIcon::Patrol,
    MissionIcon::Night,
    MissionIcon::LastLine,
    MissionIcon::Check,
    MissionIcon::Settings,
    MissionIcon::ChevronRight,
    MissionIcon::Sliders,
    MissionIcon::Stats,
    MissionIcon::Up,
    MissionIcon::Down,
    MissionIcon::StatWins,
    MissionIcon::StatLosses,
    MissionIcon::StatWinRate,
  ] {
    for dark in [true, false] {
      assert!(mission_icon(icon, 24.0, GuiPalette::new(dark)).is_some());
    }
  }
}
