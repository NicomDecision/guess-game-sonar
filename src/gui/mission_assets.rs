use gpui_kit::{Image, ImageFormat, Img, RenderImage, Styled, SvgRenderer, img, px};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

pub(super) const TARGET_SIZE: f32 = 32.0;

macro_rules! frames {
  ($prefix:literal, $($index:literal),+ $(,)?) => {
    [$(include_bytes!(concat!("../../assets/neboshchyt/", $prefix, $index, ".png"))),+]
  };
}

const DAMAGE: [&[u8]; 48] = frames!(
  "sprites/target_hit_",
  "01",
  "02",
  "03",
  "04",
  "05",
  "06",
  "07",
  "08",
  "09",
  "10",
  "11",
  "12",
  "13",
  "14",
  "15",
  "16",
  "17",
  "18",
  "19",
  "20",
  "21",
  "22",
  "23",
  "24",
  "25",
  "26",
  "27",
  "28",
  "29",
  "30",
  "31",
  "32",
  "33",
  "34",
  "35",
  "36",
  "37",
  "38",
  "39",
  "40",
  "41",
  "42",
  "43",
  "44",
  "45",
  "46",
  "47",
  "48",
);
const HIT: [&[u8]; 12] = frames!(
  "fx/hit_", "00", "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11",
);

type Sprite = OnceLock<Option<Arc<RenderImage>>>;

fn sprite(cache: &Sprite, bytes: &[u8]) -> Option<Img> {
  let image = cache.get_or_init(|| {
    Image::from_bytes(ImageFormat::Png, bytes.to_vec())
      .to_image_data(SvgRenderer::new(Arc::new(())))
      .ok()
  });
  image
    .as_ref()
    .map(|image| img(image.clone()).size(px(TARGET_SIZE)))
}

pub(super) fn target(damage: Option<usize>, active: bool) -> Option<Img> {
  static DAMAGED: [Sprite; DAMAGE.len()] = [const { OnceLock::new() }; DAMAGE.len()];
  static ACTIVE: Sprite = OnceLock::new();
  static DIM: Sprite = OnceLock::new();

  if let Some(index) = damage
    && let Some(bytes) = DAMAGE.get(index)
  {
    sprite(&DAMAGED[index], bytes)
  } else if active {
    sprite(
      &ACTIVE,
      include_bytes!("../../assets/neboshchyt/sprites/target_active.png"),
    )
  } else {
    sprite(
      &DIM,
      include_bytes!("../../assets/neboshchyt/sprites/target_dim.png"),
    )
  }
}

pub(super) fn hit_frame(progress: f32) -> Option<Img> {
  static HIT_FRAMES: [Sprite; HIT.len()] = [const { OnceLock::new() }; HIT.len()];
  let index = ((progress * HIT.len() as f32) as usize).min(HIT.len() - 1);
  sprite(&HIT_FRAMES[index], HIT[index]).map(|frame| frame.absolute().top_0().left_0())
}

use super::{GuiPalette, guess_echo};
use crate::game::{
  GuessDirection,
  mission::{MissionState, Movement, Phase},
};
use gpui_kit::{AnyElement, Hsla, IntoElement, ParentElement, PathBuilder, Window, div, point, rgb};
use rust_i18n::t;

pub(super) fn page_padding(width: f32) -> f32 {
  if width < 360.0 { 12.0 } else { 16.0 }
}

pub(super) fn radar_size(width: f32) -> f32 {
  (width - 2.0 * page_padding(width)).clamp(1.0, 340.0)
}

fn mission_title(mission: &MissionState) -> String {
  mission
    .config()
    .level
    .map_or_else(|| t!("custom.title").to_string(), crate::game::Level::label)
}

pub(super) fn clock(time: Duration, palette: GuiPalette) -> AnyElement {
  let seconds = time.as_secs() + u64::from(time.subsec_nanos() > 0);
  div()
    .text_center()
    .text_sm()
    .text_color(rgb(palette.muted))
    .child(
      t!(
        "mission.time_remaining",
        time = format!("{}:{:02}", seconds / 60, seconds % 60)
      )
      .to_string(),
    )
    .into_any_element()
}

fn clock_compact(time: Duration, palette: GuiPalette) -> AnyElement {
  let seconds = time.as_secs() + u64::from(time.subsec_nanos() > 0);
  div()
    .flex_none()
    .text_sm()
    .text_color(rgb(palette.foreground))
    .child(
      t!(
        "mission.time_remaining",
        time = format!("{}:{:02}", seconds / 60, seconds % 60)
      )
      .to_string(),
    )
    .into_any_element()
}

pub(super) fn mission_heading(mission: &MissionState, palette: GuiPalette) -> impl IntoElement {
  div()
    .font_family("Neboshchyt Pixel")
    .text_size(px(23.0))
    .text_center()
    .text_color(rgb(palette.foreground))
    .child(mission_title(mission))
}

pub(super) fn radar(
  mission: &MissionState,
  size: f32,
  palette: GuiPalette,
  movement_time: Option<f32>,
  hit_progress: Option<f32>,
  guess_progress: Option<f32>,
  feedback_visible: bool,
) -> AnyElement {
  let center = size / 2.0;
  let count = mission.config().target_count;
  let sprite_size = if count <= 12 {
    40.0_f32.min(size * 0.14)
  } else {
    20.0_f32.min(size * 0.056)
  };
  let motion = movement_time.unwrap_or(0.0) * 0.8;
  let sweep = gpui_kit::canvas(
    |_, _, _| (),
    move |bounds, _, window, _| {
      let cx = f32::from(bounds.center().x).round();
      let cy = f32::from(bounds.center().y).round();
      let radius = size * 0.48;
      // Grid lines: stepped pixel rings instead of smooth anti-aliased circles.
      for fraction in [0.25, 0.50, 0.75] {
        paint_ring(
          window,
          cx,
          cy,
          size * fraction * 0.5,
          rgb(palette.accent).opacity(0.30).into(),
        );
      }
      // Crosshair snapped to whole pixels.
      let mut cross = PathBuilder::stroke(px(1.0));
      cross.move_to(point(px(0.0), px(cy)));
      cross.line_to(point(px(size), px(cy)));
      cross.move_to(point(px(cx), px(0.0)));
      cross.line_to(point(px(cx), px(size)));
      if let Ok(path) = cross.build() {
        window.paint_path(path, rgb(palette.accent).opacity(0.25));
      }
      // Ticks snapped to whole pixels.
      let mut ticks = PathBuilder::stroke(px(1.0));
      for index in 0..32 {
        let angle = index as f32 * std::f32::consts::TAU / 32.0;
        let outer = size * 0.495;
        let inner = outer - if index % 8 == 0 { 9.0 } else { 5.0 };
        ticks.move_to(point(
          px((cx + inner * angle.cos()).round()),
          px((cy + inner * angle.sin()).round()),
        ));
        ticks.line_to(point(
          px((cx + outer * angle.cos()).round()),
          px((cy + outer * angle.sin()).round()),
        ));
      }
      if let Ok(path) = ticks.build() {
        window.paint_path(path, rgb(palette.accent));
      }
      // Sweep beam with stepped pixel edges.
      let mut beam = PathBuilder::fill();
      beam.move_to(point(px(cx), px(cy)));
      for step in 0..=12 {
        let angle = motion + step as f32 * 0.04;
        beam.line_to(point(
          px((cx + radius * angle.cos()).round()),
          px((cy + radius * angle.sin()).round()),
        ));
      }
      beam.close();
      if let Ok(path) = beam.build() {
        window.paint_path(path, rgb(palette.accent).opacity(0.12));
      }
    },
  )
  .absolute()
  .size_full();
  use super::gui_theme::{MissionIcon, mission_icon};
  let feedback = if feedback_visible {
    match mission.round().last_direction() {
      Some(GuessDirection::Low) => Some((MissionIcon::Up, t!("play.higher").to_string())),
      Some(GuessDirection::High) => Some((MissionIcon::Down, t!("play.lower").to_string())),
      _ => None,
    }
  } else {
    None
  };
  div()
    .relative()
    .mx_auto()
    .size(px(size))
    .flex_none()
    .rounded_full()
    .border_1()
    .border_color(rgb(palette.accent))
    .bg(rgb(palette.surface_elevated))
    .flex()
    .items_center()
    .justify_center()
    .child(sweep)
    .children(
      guess_progress.map(|progress| guess_echo(palette, mission.round().proximity(), progress)),
    )
    .children(
      mission
        .damage_ids()
        .enumerate()
        .filter_map(|(index, damage)| {
          let active = index == mission.target_index();
          if damage.is_some() && !(active && mission.phase() == Phase::HitFeedback) {
            return None;
          }
          let ring = index / 16;
          let ring_count = (count - ring * 16).min(16);
          let angle = std::f32::consts::TAU * (index % 16) as f32 / ring_count as f32
            + ring as f32 * 0.31
            - 0.85
            + match mission.config().movement {
              Movement::Slow => motion * 0.15,
              Movement::Continuous => motion * 0.50,
              _ => 0.0,
            };
          let approach =
            if active && movement_time.is_some() && mission.config().movement == Movement::OnMiss {
              mission.round().attempts.min(8) as f32 * size * 0.004
            } else {
              0.0
            };
          let radius =
            size * (if count <= 8 { 0.31 } else { 0.39 } - ring as f32 * 0.108) - approach;
          let origin = center - sprite_size / 2.0;
          Some(
            div()
              .absolute()
              .left(px(origin + radius * angle.cos()))
              .top(px(origin + radius * angle.sin()))
              .size(px(sprite_size))
              .children(target(damage, active).map(|img| img.size(px(sprite_size))))
              .children(
                hit_progress
                  .filter(|_| active)
                  .and_then(hit_frame)
                  .map(|img| img.size(px(sprite_size))),
              ),
          )
        }),
    )
    .child(
      div()
        .absolute()
        .size(px(6.0))
        .rounded_full()
        .bg(rgb(palette.accent)),
    )
    .children(feedback.and_then(|(icon, label)| {
      mission_icon(icon, 28.0, palette).map(|arrow| {
        div()
          .absolute()
          .size_full()
          .flex()
          .flex_col()
          .items_center()
          .justify_center()
          .gap(px(3.0))
          .child(arrow)
          .child(
            div()
              .font_family("Neboshchyt Pixel")
              .text_size(px(15.0))
              .text_color(rgb(palette.foreground))
              .child(label),
          )
      })
    }))
    .into_any_element()
}

fn paint_ring(window: &mut Window, cx: f32, cy: f32, radius: f32, color: Hsla) {
  let mut path = PathBuilder::stroke(px(1.0));
  let steps = 40;
  for i in 0..=steps {
    let angle = i as f32 / steps as f32 * std::f32::consts::TAU;
    let x = (cx + radius * angle.cos()).round();
    let y = (cy + radius * angle.sin()).round();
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

pub(super) fn attempt_meter(mission: &MissionState, palette: GuiPalette) -> AnyElement {
  let label = crate::app::mission_attempts(mission);
  let (count, filled) = match (
    mission.config().attempt_budget,
    mission.attempts_remaining(),
  ) {
    (Some(budget), Some(remaining)) => {
      let count = budget.min(20);
      (count, remaining.saturating_mul(count).div_ceil(budget))
    }
    _ => (20, 20),
  };
  let segments = meter_segments(count, filled, palette);
  let clock = mission
    .clock_seconds(Instant::now())
    .map(|seconds| clock_compact(Duration::from_secs(seconds), palette));
  let mut row = div()
    .w_full()
    .flex()
    .items_center()
    .justify_between()
    .gap(px(8.0))
    .text_sm()
    .text_color(rgb(palette.foreground))
    .child(t!("play.guesses").to_string())
    .child(segments)
    .child(label);
  if let Some(clock) = clock {
    row = row.child(clock);
  }
  row.into_any_element()
}

pub(super) fn meter_segments(count: usize, filled: usize, palette: GuiPalette) -> gpui_kit::Div {
  div()
    .flex()
    .flex_1()
    .gap(px(2.0))
    .children((0..count).map(|index| {
      div()
        .flex_1()
        .h(px(8.0))
        .rounded(px(2.0))
        .bg(if index < filled {
          rgb(palette.accent)
        } else {
          rgb(palette.muted).opacity(0.35)
        })
    }))
}

pub(super) fn register_font(cx: &mut gpui_kit::App) {
  if cx
    .text_system()
    .add_fonts(vec![std::borrow::Cow::Borrowed(include_bytes!(
      "../../assets/neboshchyt/fonts/NeboshchytPixel-Regular.ttf"
    ))])
    .is_ok()
  {
    gpui_kit::component::Theme::update(cx, |theme| {
      theme.font_family = "Neboshchyt Pixel".into();
      theme.mono_font_family = theme.font_family.clone();
    });
  }
}

const SPLASH_LOGO: f32 = 142.0;
const MENU_LOGO: f32 = 94.0;
const BRAND_GAP: f32 = 12.0;
const BRAND_TITLE_HEIGHT: f32 = 44.0;
const LOADING_GAP: f32 = 18.0;
const LOADING_HEIGHT: f32 = 7.0;
pub(super) const MENU_TOP: f32 = 12.0;
pub(super) const MENU_BRAND_TOP: f32 = 14.0;

pub(super) fn brand(palette: GuiPalette, splash: bool) -> AnyElement {
  brand_at_size(palette, if splash { SPLASH_LOGO } else { MENU_LOGO })
}

fn brand_at_size(palette: GuiPalette, logo_size: f32) -> AnyElement {
  static DARK: Sprite = OnceLock::new();
  static LIGHT: Sprite = OnceLock::new();
  let mark = if palette.background < 0x808080 {
    sprite(
      &DARK,
      include_bytes!("../../assets/neboshchyt/branding/radar_dark.png"),
    )
  } else {
    sprite(
      &LIGHT,
      include_bytes!("../../assets/neboshchyt/branding/radar_light.png"),
    )
  };
  div()
    .flex()
    .flex_col()
    .items_center()
    .justify_center()
    .gap(px(BRAND_GAP))
    .children(mark.map(|image| image.size(px(logo_size))))
    .child(
      div()
        .font_family("Neboshchyt Pixel")
        .text_size(px(36.0))
        .line_height(px(BRAND_TITLE_HEIGHT))
        .text_color(rgb(palette.foreground))
        .child(crate::i18n::app_name()),
    )
    .into_any_element()
}

fn skyline(palette: GuiPalette) -> Option<Img> {
  static DARK: Sprite = OnceLock::new();
  static LIGHT: Sprite = OnceLock::new();
  if palette.background < 0x808080 {
    sprite(
      &DARK,
      include_bytes!("../../assets/neboshchyt/branding/skyline_dark.png"),
    )
  } else {
    sprite(
      &LIGHT,
      include_bytes!("../../assets/neboshchyt/branding/skyline_light.png"),
    )
  }
}

pub(super) fn flying_brand(palette: GuiPalette, progress: f32) -> AnyElement {
  let remaining = 1.0 - progress;
  let splash_height = SPLASH_LOGO + BRAND_GAP + BRAND_TITLE_HEIGHT + LOADING_GAP + LOADING_HEIGHT;
  div()
    .absolute()
    .top(gpui_kit::relative(0.5 * remaining))
    .mt(px(
      (MENU_TOP + MENU_BRAND_TOP) * progress - splash_height * 0.5 * remaining,
    ))
    .w_full()
    .flex()
    .justify_center()
    .child(brand_at_size(
      palette,
      MENU_LOGO + (SPLASH_LOGO - MENU_LOGO) * remaining,
    ))
    .into_any_element()
}

pub(super) fn splash(
  palette: GuiPalette,
  elapsed: Option<Duration>,
  bottom: f32,
  flying: bool,
) -> AnyElement {
  let segment = elapsed.map(|time| (time.as_millis() / 58 % 12) as usize);

  div()
    .relative()
    .flex_1()
    .min_h_0()
    .w_full()
    .overflow_hidden()
    .flex()
    .items_center()
    .justify_center()
    .children(skyline(palette).map(|image| {
      image
        .absolute()
        .bottom(px(bottom))
        .left_0()
        .right_0()
        .mx_auto()
        .w_full()
        .max_w(px(430.0))
        .h(px(108.0))
        .opacity(0.48)
    }))
    .child(
      div()
        .relative()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(LOADING_GAP))
        .child(
          div()
            .opacity(if flying { 0.0 } else { 1.0 })
            .child(brand(palette, true)),
        )
        .child(div().flex().gap(px(4.0)).children((0..12).map(|index| {
          let opacity = segment.map_or(0.65, |head| match (head + 12 - index) % 12 {
            0 => 1.0,
            1 => 0.7,
            2 => 0.45,
            _ => 0.22,
          });
          div()
            .w(px(12.0))
            .h(px(LOADING_HEIGHT))
            .rounded(px(2.0))
            .bg(rgb(palette.accent).opacity(opacity))
        }))),
    )
    .into_any_element()
}
