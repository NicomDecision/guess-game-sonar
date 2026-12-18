use crate::game::Proximity;
use crate::settings::ThemePref;
use gpui_kit::component::theme::ThemeMode;
use gpui_kit::{
  Bounds, Hsla, Image, ImageFormat, ImageSource, Img, IntoElement, ObjectFit, PathBuilder, Pixels,
  RenderImage, Styled, StyledImage, SvgRenderer, Window, canvas, fill, img, point, px, rgba, size,
};
use std::sync::{Arc, OnceLock};

#[derive(Clone, Copy)]
pub enum StatEmoji {
  Wins,
  Played,
  Rate,
  Best,
}

impl StatEmoji {
  /// Bundled Twemoji SVGs, rasterized to a colored image by GPUI.
  pub fn svg(self) -> &'static [u8] {
    match self {
      StatEmoji::Wins => include_bytes!("../assets/emoji/check.svg"),
      StatEmoji::Played => include_bytes!("../assets/emoji/target.svg"),
      StatEmoji::Rate => include_bytes!("../assets/emoji/hundred.svg"),
      StatEmoji::Best => include_bytes!("../assets/emoji/medal.svg"),
    }
  }

  fn render_image(self) -> &'static Arc<RenderImage> {
    static WINS: OnceLock<Arc<RenderImage>> = OnceLock::new();
    static PLAYED: OnceLock<Arc<RenderImage>> = OnceLock::new();
    static RATE: OnceLock<Arc<RenderImage>> = OnceLock::new();
    static BEST: OnceLock<Arc<RenderImage>> = OnceLock::new();

    let slot = match self {
      StatEmoji::Wins => &WINS,
      StatEmoji::Played => &PLAYED,
      StatEmoji::Rate => &RATE,
      StatEmoji::Best => &BEST,
    };
    slot.get_or_init(|| {
      // GPUI's Svg element paints only an alpha mask (monochrome); rasterize
      // the Twemoji SVG to a colored image so the emoji keeps its colors.
      Image::from_bytes(ImageFormat::Svg, self.svg().to_vec())
        .to_image_data(SvgRenderer::new(Arc::new(())))
        .expect("stat emoji SVG must rasterize")
    })
  }
}

pub fn stat_emoji(kind: StatEmoji, size: f32) -> Img {
  img(ImageSource::Render(kind.render_image().clone()))
    .object_fit(ObjectFit::Contain)
    .flex_shrink_0()
    .w(px(size))
    .h(px(size))
}

#[derive(Clone, Copy)]
pub struct GuiPalette {
  pub background: u32,
  pub surface: u32,
  pub surface_elevated: u32,
  pub foreground: u32,
  pub muted: u32,
  pub accent: u32,
  pub cold: u32,
  pub warm: u32,
  pub hot: u32,
  pub win: u32,
}

impl GuiPalette {
  /// Palette for a settings theme; `None` follows the system light/dark.
  pub fn for_theme(theme: Option<ThemePref>, system_dark: bool) -> Self {
    match theme {
      None => Self::new(system_dark),
      Some(ThemePref::Abyss) => Self::new(true),
      Some(ThemePref::Arctic) => Self::new(false),
      Some(ThemePref::Magma) => Self {
        // Magma: charred brown-black, orange accent.
        background: 0x150E0A,
        surface: 0x211512,
        surface_elevated: 0x2F1D18,
        foreground: 0xFFF1E8,
        muted: 0xB59A8C,
        accent: 0xFF7A33,
        cold: 0x58A6FF,
        warm: 0xFFC53D,
        hot: 0xFF4D6A,
        win: 0x3DDC84,
      },
      Some(ThemePref::Solstice) => Self {
        // Solstice: warm paper, terracotta accent.
        background: 0xF7F1E7,
        surface: 0xFFFCF6,
        surface_elevated: 0xF1E7D6,
        foreground: 0x241C13,
        muted: 0x6B5E4B,
        accent: 0xA0481F,
        cold: 0x16648F,
        warm: 0x845600,
        hot: 0xB32221,
        win: 0x1A6B43,
      },
      Some(ThemePref::Voltaic) => Self {
        // Voltaic: plum-black, violet accent.
        background: 0x100A1A,
        surface: 0x1A1027,
        surface_elevated: 0x261737,
        foreground: 0xF2E9FF,
        muted: 0x9A87B8,
        accent: 0xC77DFF,
        cold: 0x7DD3FC,
        warm: 0xFFA94D,
        hot: 0xFF3D8B,
        win: 0x7BF1A8,
      },
      Some(ThemePref::Cypress) => Self {
        // Cypress: deep forest green, emerald accent.
        background: 0x06120C,
        surface: 0x0D1E15,
        surface_elevated: 0x142A1E,
        foreground: 0xE8F7EE,
        muted: 0x86A894,
        accent: 0x34D399,
        cold: 0x60A5FA,
        warm: 0xFBBF24,
        hot: 0xFB7185,
        win: 0xC7F464,
      },
      Some(ThemePref::Blossom) => Self {
        // Blossom: rose-tinted paper, deep teal accent.
        background: 0xFBEEF2,
        surface: 0xFFF9FB,
        surface_elevated: 0xF6E1E9,
        foreground: 0x2A1620,
        muted: 0x75525F,
        accent: 0x0B5F59,
        cold: 0x14619F,
        warm: 0x8A5A00,
        hot: 0xBE123C,
        win: 0x0F6B46,
      },
    }
  }

  pub fn new(dark: bool) -> Self {
    if dark {
      // Deep Abyss
      Self {
        background: 0x060B14,
        surface: 0x0C1526,
        surface_elevated: 0x121F38,
        foreground: 0xE6F4FF,
        muted: 0x7A98B8,
        accent: 0x00E5FF,
        cold: 0x38BDF8,
        warm: 0xFFB300,
        hot: 0xFF2A6D,
        win: 0x00F59B,
      }
    } else {
      // Arctic Sonar
      Self {
        background: 0xEEF5FC,
        surface: 0xFFFFFF,
        surface_elevated: 0xF4F9FF,
        foreground: 0x0D1F33,
        muted: 0x526D8A,
        accent: 0x0066CC,
        cold: 0x0369A1,
        warm: 0x9A5A00,
        hot: 0xC11F1F,
        win: 0x067A55,
      }
    }
  }

  pub fn proximity_color(self, proximity: Proximity) -> u32 {
    match proximity {
      Proximity::Ready => self.accent,
      Proximity::Cold => self.cold,
      Proximity::Warm => self.warm,
      Proximity::Hot => self.hot,
      Proximity::Win => self.win,
    }
  }
}

pub const fn with_alpha(hex: u32, alpha: u8) -> u32 {
  (hex << 8) | (alpha as u32)
}

pub const fn border_subtle(accent: u32) -> u32 {
  with_alpha(accent, 0x2E) // ~0.18
}

pub const fn border_strong(accent: u32) -> u32 {
  with_alpha(accent, 0x6B) // ~0.42
}

pub const fn accent_soft(accent: u32) -> u32 {
  with_alpha(accent, 0x22) // ~0.13
}

pub fn theme_mode(theme: ThemePref) -> ThemeMode {
  if theme.is_dark() {
    ThemeMode::Dark
  } else {
    ThemeMode::Light
  }
}

pub fn paint_circle_stroke(window: &mut Window, cx: f32, cy: f32, r: f32, width: f32, color: Hsla) {
  let mut path = PathBuilder::stroke(px(width));
  path.move_to(point(px(cx + r), px(cy)));
  let steps = 48;
  for i in 1..=steps {
    let a = i as f32 / steps as f32 * std::f32::consts::TAU;
    path.line_to(point(px(cx + r * a.cos()), px(cy + r * a.sin())));
  }
  if let Ok(path) = path.build() {
    window.paint_path(path, color);
  }
}

pub fn guess_echo(palette: GuiPalette, proximity: Proximity, progress: f32) -> impl IntoElement {
  let (strength, width) = match proximity {
    Proximity::Cold => (96.0, 1.0),
    Proximity::Warm => (155.0, 1.5),
    Proximity::Hot => (220.0, 2.0),
    Proximity::Ready | Proximity::Win => (0.0, 1.0),
  };
  let color = palette.proximity_color(proximity);
  canvas(
    |_, _, _| {},
    move |bounds, _, window, _| {
      let (cx, cy, radius) = circle_geometry(bounds);
      let radius = radius * (0.86 + 0.27 * progress);
      let alpha = (strength * (1.0 - progress).powi(2)) as u8;
      paint_circle_stroke(
        window,
        cx,
        cy,
        radius,
        width,
        rgba(with_alpha(color, alpha)).into(),
      );
    },
  )
  .absolute()
  .top_0()
  .left_0()
  .size_full()
}

pub fn result_target(color: u32, won: bool, progress: Option<f32>) -> impl IntoElement {
  let remaining = 1.0 - progress.unwrap_or(1.0);
  canvas(
    |_, _, _| {},
    move |bounds, _, window, _| {
      let (cx, cy, radius) = circle_geometry(bounds);
      let r = radius - 9.0;
      if r <= 0.0 {
        return;
      }
      if !won {
        paint_circle_stroke(window, cx, cy, r, 1.0, rgba(with_alpha(color, 0x45)).into());
        if remaining > 0.0 {
          let alpha = (remaining * 150.0) as u8;
          paint_circle_stroke(
            window,
            cx,
            cy,
            r + (1.0 - remaining) * 12.0,
            2.0,
            rgba(with_alpha(color, alpha)).into(),
          );
        }
        return;
      }
      let r = r + 6.0 * remaining.powi(3);

      // Subtle halo
      let halo_bounds = Bounds {
        origin: point(px(cx - r), px(cy - r)),
        size: size(px(r * 2.0), px(r * 2.0)),
      };
      window.paint_quad(fill(halo_bounds, rgba(with_alpha(color, 0x16))).corner_radii(px(r)));

      // Thin precision ring
      paint_circle_stroke(window, cx, cy, r, 1.0, rgba(with_alpha(color, 0x45)).into());

      // 4 subtle cardinal reticle ticks
      let mut ticks = PathBuilder::stroke(px(1.2));
      for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        ticks.move_to(point(px(cx + dx * (r - 5.0)), px(cy + dy * (r - 5.0))));
        ticks.line_to(point(px(cx + dx * (r + 3.0)), px(cy + dy * (r + 3.0))));
      }
      if let Ok(path) = ticks.build() {
        window.paint_path(path, rgba(with_alpha(color, 0x70)));
      }
    },
  )
  .absolute()
  .top_0()
  .left_0()
  .size_full()
}

fn circle_geometry(bounds: Bounds<Pixels>) -> (f32, f32, f32) {
  let w = f32::from(bounds.size.width);
  let h = f32::from(bounds.size.height);
  (
    f32::from(bounds.origin.x) + w * 0.5,
    f32::from(bounds.origin.y) + h * 0.5,
    w.min(h) * 0.5,
  )
}

#[cfg(test)]
mod tests {
  use super::*;

  const THEMES: [ThemePref; 7] = [
    ThemePref::Abyss,
    ThemePref::Arctic,
    ThemePref::Magma,
    ThemePref::Solstice,
    ThemePref::Voltaic,
    ThemePref::Cypress,
    ThemePref::Blossom,
  ];

  fn channel_luminance(channel: u32) -> f32 {
    let c = channel as f32 / 255.0;
    if c <= 0.039_28 {
      c / 12.92
    } else {
      ((c + 0.055) / 1.055).powf(2.4)
    }
  }

  fn luminance(hex: u32) -> f32 {
    0.2126 * channel_luminance((hex >> 16) & 0xFF)
      + 0.7152 * channel_luminance((hex >> 8) & 0xFF)
      + 0.0722 * channel_luminance(hex & 0xFF)
  }

  fn contrast(a: u32, b: u32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
  }

  #[test]
  fn every_theme_is_readable() {
    for theme in THEMES {
      let p = GuiPalette::for_theme(Some(theme), false);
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
}
