use crate::game::Proximity;
use crate::settings::{AppearancePref, ThemePref};
use gpui_kit::component::theme::ThemeMode;
use gpui_kit::{
  Bounds, Hsla, Image, ImageFormat, ImageSource, Img, IntoElement, ObjectFit, ParentElement,
  PathBuilder, Pixels, RenderImage, Styled, StyledImage, SvgRenderer, Window, canvas, div, img,
  point, px, rgb, rgba,
};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

pub(crate) const SWITCH_DURATION: Duration = Duration::from_millis(150);

pub(crate) struct SwitchMotion {
  pub(crate) target: f32,
  pub(crate) from: f32,
  pub(crate) started: Instant,
}

impl SwitchMotion {
  fn position(&self, now: Instant, smooth: bool) -> f32 {
    let progress = (now.duration_since(self.started).as_secs_f32() / SWITCH_DURATION.as_secs_f32())
      .clamp(0.0, 1.0);
    if smooth {
      let eased = progress * progress * (3.0 - 2.0 * progress);
      self.from + (self.target - self.from) * eased
    } else {
      ((self.from + (self.target - self.from) * progress) * 4.0).round() / 4.0
    }
  }

  pub(crate) fn update(
    &mut self,
    target: f32,
    reduced_motion: bool,
    now: Instant,
    smooth: bool,
  ) -> f32 {
    if reduced_motion {
      self.target = target;
      self.from = target;
      self.started = now - SWITCH_DURATION;
    } else if target != self.target {
      self.from = self.position(now, smooth);
      self.target = target;
      self.started = now;
    }
    self.position(now, smooth)
  }
}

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
pub enum MissionIcon {
  Back,
  Training,
  Patrol,
  Night,
  LastLine,
  Check,
  #[allow(dead_code)] // Used by the mobile home screen.
  Settings,
  ChevronRight,
  Sliders,
  Stats,
  Up,
  Down,
  StatWins,
  StatLosses,
  StatWinRate,
}

pub fn mission_icon(kind: MissionIcon, size: f32, palette: GuiPalette) -> Option<Img> {
  const COUNT: usize = MissionIcon::StatWinRate as usize + 1;
  static ICONS: [[OnceLock<Option<Arc<RenderImage>>>; COUNT]; 2] =
    [const { [const { OnceLock::new() }; COUNT] }; 2];
  let light = luminance(palette.background) >= 0.179;
  let image = ICONS[usize::from(light)][kind as usize].get_or_init(|| {
    macro_rules! icon {
      ($name:literal) => {{
        let dark: &[u8] = include_bytes!(concat!("../assets/neboshchyt/icons/", $name, ".png"));
        if light {
          include_bytes!(concat!("../assets/neboshchyt/icons/", $name, "_light.png"))
        } else {
          dark
        }
      }};
    }
    let bytes: &[u8] = match kind {
      MissionIcon::Back => icon!("back"),
      MissionIcon::Night => icon!("night"),
      MissionIcon::LastLine => icon!("radar"),
      MissionIcon::Check => icon!("check"),
      MissionIcon::Settings => icon!("settings"),
      MissionIcon::ChevronRight => icon!("chevron_right"),
      MissionIcon::Sliders => icon!("sliders"),
      MissionIcon::Stats => icon!("stats"),
      MissionIcon::Up => icon!("up"),
      MissionIcon::Down => icon!("down"),
      MissionIcon::StatWins => icon!("stat_wins"),
      MissionIcon::StatLosses => icon!("stat_losses"),
      MissionIcon::StatWinRate => icon!("stat_win_rate"),
      MissionIcon::Training => include_bytes!("../assets/neboshchyt/icons/training.png"),
      MissionIcon::Patrol => include_bytes!("../assets/neboshchyt/icons/patrol.png"),
    };
    Image::from_bytes(ImageFormat::Png, bytes.to_vec())
      .to_image_data(SvgRenderer::new(Arc::new(())))
      .ok()
  });
  image.as_ref().map(|image| {
    img(ImageSource::Render(image.clone()))
      .object_fit(ObjectFit::Contain)
      .flex_shrink_0()
      .size(px(size))
  })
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

pub const THEME_PREVIEW_MAX_WIDTH: f32 = 56.0;
pub const THEME_PREVIEW_RATIO: f32 = 56.0 / 24.0;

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
        background: 0x160F0C,
        surface: 0x2B1B16,
        surface_elevated: 0x2B1B16,
        foreground: 0xF9F1E8,
        muted: 0xC7AFA4,
        accent: 0xFFAA6A,
        cold: 0x7DD3FC,
        warm: 0xF5BC64,
        hot: 0xF36C71,
        win: 0x76E6A7,
      },
      (ThemePref::MagmaSolstice, false) => Self {
        background: 0xFFF4E5,
        surface: 0xFFFFFF,
        surface_elevated: 0xFFF4E5,
        foreground: 0x39251C,
        muted: 0x695347,
        accent: 0x9D4B16,
        cold: 0x14619F,
        warm: 0x925500,
        hot: 0xA82337,
        win: 0x127B50,
      },
      (ThemePref::VoltaicBlossom, true) => Self {
        background: 0x151022,
        surface: 0x261D39,
        surface_elevated: 0x261D39,
        foreground: 0xF6F0FF,
        muted: 0xBEB0D2,
        accent: 0xB98BF0,
        cold: 0x7DD3FC,
        warm: 0xF5BC64,
        hot: 0xF36C71,
        win: 0x76E6A7,
      },
      (ThemePref::VoltaicBlossom, false) => Self {
        background: 0xF8F0F4,
        surface: 0xFFFFFF,
        surface_elevated: 0xF8F0F4,
        foreground: 0x36283E,
        muted: 0x69566D,
        accent: 0x8051A4,
        cold: 0x14619F,
        warm: 0x925500,
        hot: 0xA82337,
        win: 0x127B50,
      },
      (ThemePref::CypressGlacier, true) => Self {
        background: 0x0B1714,
        surface: 0x132A23,
        surface_elevated: 0x132A23,
        foreground: 0xE8F7F0,
        muted: 0xA4C3B5,
        accent: 0x6CDAA7,
        cold: 0x7DD3FC,
        warm: 0xF5BC64,
        hot: 0xF36C71,
        win: 0x76E6A7,
      },
      (ThemePref::CypressGlacier, false) => Self {
        background: 0xEFF8F6,
        surface: 0xFFFFFF,
        surface_elevated: 0xEFF8F6,
        foreground: 0x193B34,
        muted: 0x45645C,
        accent: 0x087257,
        cold: 0x14619F,
        warm: 0x925500,
        hot: 0xA82337,
        win: 0x127B50,
      },
    }
  }

  pub fn new(dark: bool) -> Self {
    match dark {
      true => Self {
        background: 0x09111D,
        surface: 0x142234,
        surface_elevated: 0x142234,
        foreground: 0xF0F5F8,
        muted: 0xA5B6C8,
        accent: 0x49D9D1,
        cold: 0x7DD3FC,
        warm: 0xF5BC64,
        hot: 0xF36C71,
        win: 0x76E6A7,
      },
      false => Self {
        background: 0xF2F7FA,
        surface: 0xFFFFFF,
        surface_elevated: 0xF2F7FA,
        foreground: 0x122D3C,
        muted: 0x405769,
        accent: 0x096D83,
        cold: 0x14619F,
        warm: 0x925500,
        hot: 0xA82337,
        win: 0x127B50,
      },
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
  div()
    .size_full()
    .flex()
    .gap(px(8.0))
    .children([true, false].map(|dark| {
      div()
        .size(px(24.0))
        .rounded(px(5.0))
        .bg(rgb(GuiPalette::for_theme(theme, dark).accent))
    }))
}

pub fn theme_radio(selected: bool, palette: GuiPalette) -> impl IntoElement {
  div().flex_none().size(px(20.0)).children(
    selected
      .then(|| mission_icon(MissionIcon::Check, 20.0, palette))
      .flatten(),
  )
}

pub fn paint_circle_stroke(window: &mut Window, cx: f32, cy: f32, r: f32, width: f32, color: Hsla) {
  let mut path = PathBuilder::stroke(px(width));
  // Snapped to whole pixels and fewer steps so the echo reads as pixel art,
  // not a smooth anti-aliased circle.
  let steps = 32;
  for i in 0..=steps {
    let a = i as f32 / steps as f32 * std::f32::consts::TAU;
    let x = (cx + r * a.cos()).round();
    let y = (cy + r * a.sin()).round();
    if i == 0 {
      path.move_to(point(px(x), px(y)));
    } else {
      path.line_to(point(px(x), px(y)));
    }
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
