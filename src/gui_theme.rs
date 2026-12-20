use crate::game::Proximity;
use crate::settings::{AppearancePref, ThemePref};
use gpui_kit::component::theme::ThemeMode;
use gpui_kit::{
  Bounds, Hsla, Image, ImageFormat, ImageSource, Img, IntoElement, ObjectFit, ParentElement,
  PathBuilder, Pixels, RenderImage, Styled, StyledImage, SvgRenderer, Window, canvas, div, fill,
  img, point, px, rgb, rgba, size,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

pub const APPEARANCE_OPTIONS: [(AppearancePref, &str); 3] = [
  (AppearancePref::Auto, "settings.appearance_auto"),
  (AppearancePref::Dark, "settings.appearance_dark"),
  (AppearancePref::Light, "settings.appearance_light"),
];

pub fn appearance_override(appearance: AppearancePref) -> Option<ThemeMode> {
  match appearance {
    AppearancePref::Auto => None,
    AppearancePref::Dark => Some(ThemeMode::Dark),
    AppearancePref::Light => Some(ThemeMode::Light),
  }
}

pub const THEME_OPTIONS: [(ThemePref, &str); 4] = [
  (ThemePref::AbyssArctic, "settings.theme_abyss_arctic"),
  (ThemePref::MagmaSolstice, "settings.theme_magma_solstice"),
  (ThemePref::VoltaicBlossom, "settings.theme_voltaic_blossom"),
  (ThemePref::CypressGlacier, "settings.theme_cypress_glacier"),
];

pub const THEME_PREVIEW_MAX_WIDTH: f32 = 240.0;
pub const THEME_PREVIEW_RATIO: f32 = 240.0 / 112.0;

impl GuiPalette {
  /// Blends toward `target`, falling back to an endpoint when contrast would drop below 4.5:1.
  /// Endpoints must themselves be readable; progress is clamped to 0–1.
  pub fn interpolate(self, target: Self, progress: f32) -> Self {
    let progress = if progress.is_nan() {
      0.0
    } else {
      progress.clamp(0.0, 1.0)
    };
    let blend = |a: u32, b: u32| {
      [16, 8, 0].into_iter().fold(0, |color, shift| {
        let from = ((a >> shift) & 0xff) as f32;
        let to = ((b >> shift) & 0xff) as f32;
        color | (((from + (to - from) * progress).round() as u32) << shift)
      })
    };
    if progress == 0.0 {
      return self;
    }
    if progress == 1.0 {
      return target;
    }
    let palette = Self {
      background: blend(self.background, target.background),
      surface: blend(self.surface, target.surface),
      surface_elevated: blend(self.surface_elevated, target.surface_elevated),
      foreground: blend(self.foreground, target.foreground),
      muted: blend(self.muted, target.muted),
      accent: blend(self.accent, target.accent),
      cold: blend(self.cold, target.cold),
      warm: blend(self.warm, target.warm),
      hot: blend(self.hot, target.hot),
      win: blend(self.win, target.win),
    };
    let surfaces = [
      palette.background,
      palette.surface,
      palette.surface_elevated,
    ]
    .map(luminance);
    let readable = [
      palette.foreground,
      palette.muted,
      palette.accent,
      palette.cold,
      palette.warm,
      palette.hot,
      palette.win,
    ]
    .into_iter()
    .map(luminance)
    .all(|text| {
      surfaces
        .iter()
        .all(|surface| (text.max(*surface) + 0.05) / (text.min(*surface) + 0.05) >= 4.5)
    });
    if readable {
      palette
    } else if progress < 0.5 {
      self
    } else {
      target
    }
  }

  /// Resolves the selected theme pair to the current light or dark appearance.
  pub fn for_theme(theme: ThemePref, system_dark: bool) -> Self {
    match (theme, system_dark) {
      (ThemePref::AbyssArctic, dark) => Self::new(dark),
      (ThemePref::MagmaSolstice, true) => Self {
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
      (ThemePref::MagmaSolstice, false) => Self {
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
      (ThemePref::VoltaicBlossom, true) => Self {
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
      (ThemePref::CypressGlacier, true) => Self {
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
      (ThemePref::VoltaicBlossom, false) => Self {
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
      (ThemePref::CypressGlacier, false) => Self {
        background: 0xE7F5F0,
        surface: 0xF5FCF9,
        surface_elevated: 0xD6EDE5,
        foreground: 0x102B35,
        muted: 0x45606A,
        accent: 0x124E78,
        cold: 0x245C82,
        warm: 0x795100,
        hot: 0xAD2929,
        win: 0x155F49,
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

fn luminance(hex: u32) -> f32 {
  let linear = |channel: u32| {
    let c = (channel & 0xFF) as f32 / 255.0;
    if c <= 0.040_45 {
      c / 12.92
    } else {
      ((c + 0.055) / 1.055).powf(2.4)
    }
  };
  0.2126 * linear(hex >> 16) + 0.7152 * linear(hex >> 8) + 0.0722 * linear(hex)
}

pub fn on_fill_color(fill: u32) -> u32 {
  // At this luminance, black and white offer about the same contrast.
  if luminance(fill) >= 0.179 {
    0x000000
  } else {
    0xFFFFFF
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

pub fn theme_preview(theme: ThemePref) -> impl IntoElement {
  let image = theme_preview_image(theme);
  // Paint into the card's actual bounds instead of letting Img set an intrinsic aspect ratio.
  canvas(
    |_, _, _| (),
    move |bounds, _, window, _| {
      let fitted = ObjectFit::Contain.get_bounds(bounds, image.size(0));
      let _ = window.paint_image(bounds, fitted, px(7.0).into(), image.clone(), 0, false);
    },
  )
  .size_full()
}

fn theme_preview_image(theme: ThemePref) -> Arc<RenderImage> {
  static PREVIEWS: [OnceLock<Arc<RenderImage>>; 4] = [const { OnceLock::new() }; 4];
  PREVIEWS[theme as usize]
    .get_or_init(|| {
      let light = preview_scene(GuiPalette::for_theme(theme, false));
      let dark = preview_scene(GuiPalette::for_theme(theme, true));
      let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="480" height="224" viewBox="0 0 240 112">
          <defs><clipPath id="dark"><path d="M144 0H240V112H96Z"/></clipPath></defs>
          {light}<g clip-path="url(#dark)">{dark}</g>
        </svg>"#,
      );
      Image::from_bytes(ImageFormat::Svg, svg.into_bytes())
        .to_image_data(SvgRenderer::new(Arc::new(())))
        .expect("theme preview SVG must rasterize")
    })
    .clone()
}

fn preview_scene(p: GuiPalette) -> String {
  format!(
    r##"<rect width="240" height="112" fill="#{background:06x}"/>
      <path fill="#{header:06x}" d="M0 0h240v18H0z"/>
      <rect x="10" y="7" width="28" height="4" rx="2" fill="#{accent:06x}"/>
      <path fill="#{muted:06x}" opacity=".5" d="M201 7h12v4h-12z M221 7h9v4h-9z"/>
      <path fill="#{surface:06x}" d="M0 18h57v94H0z"/>
      <path fill="#{muted:06x}" opacity=".45" d="M11 33h30v4H11z M11 45h22v4H11z M11 57h26v4H11z"/>
      <g fill="none" stroke="#{accent:06x}" opacity=".6">
        <circle cx="120" cy="55" r="25"/><circle cx="120" cy="55" r="16"/>
        <path d="M90 55h60 M120 25v60"/>
      </g>
      <circle cx="120" cy="55" r="4" fill="#{accent:06x}"/>
      <circle cx="106" cy="94" r="3" fill="#{cold:06x}"/>
      <circle cx="120" cy="94" r="3" fill="#{warm:06x}"/>
      <circle cx="134" cy="94" r="3" fill="#{hot:06x}"/>
      <rect x="197" y="88" width="29" height="10" rx="3" fill="#{accent:06x}"/>"##,
    background = p.background,
    header = p.surface_elevated,
    surface = p.surface,
    muted = p.muted,
    accent = p.accent,
    cold = p.cold,
    warm = p.warm,
    hot = p.hot,
  )
}

pub fn theme_radio(selected: bool, palette: GuiPalette) -> impl IntoElement {
  div()
    .flex_none()
    .size(px(16.0))
    .rounded_full()
    .border_1()
    .border_color(if selected {
      rgb(palette.accent)
    } else {
      rgba(border_strong(palette.muted))
    })
    .flex()
    .items_center()
    .justify_center()
    .children(selected.then(|| div().size(px(8.0)).rounded_full().bg(rgb(palette.accent))))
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
#[path = "gui_theme/tests.rs"]
mod tests;
