use super::*;

fn contrast(a: u32, b: u32) -> f32 {
  let (la, lb) = (luminance(a), luminance(b));
  let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
  (hi + 0.05) / (lo + 0.05)
}

#[test]
fn every_theme_is_readable() {
  for (theme, _) in THEME_OPTIONS {
    let p = GuiPalette::for_theme(theme, false);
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
          "{theme:?}: {text:#08X} on {surface:#08X} is {ratio:.2}:1"
        );
      }
    }
  }
}

#[test]
fn filled_modal_buttons_are_readable_in_every_theme() {
  for (theme, _) in THEME_OPTIONS {
    for system_dark in [false, true] {
      let p = GuiPalette::for_theme(theme, system_dark);
      for fill in [p.hot, p.win] {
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
