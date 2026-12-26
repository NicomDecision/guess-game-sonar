use gpui_kit::{Image, ImageFormat, Img, RenderImage, Styled, SvgRenderer, img, px};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

pub const TARGET_SIZE: f32 = 32.0;

macro_rules! frames {
  ($prefix:literal, $($index:literal),+ $(,)?) => {
    [$(include_bytes!(concat!("../assets/neboshchyt/", $prefix, $index, ".png"))),+]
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
const ACTIVE: [&[u8]; 3] = frames!("sprites/target_active_", "01", "02", "03");
const DIM: [&[u8]; 3] = frames!("sprites/target_dim_", "01", "02", "03");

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

pub fn target(damage: Option<usize>, model: usize, active: bool) -> Option<Img> {
  static DAMAGED: [Sprite; DAMAGE.len()] = [const { OnceLock::new() }; DAMAGE.len()];
  static ACTIVE_FRAMES: [Sprite; ACTIVE.len()] = [const { OnceLock::new() }; ACTIVE.len()];
  static DIM_FRAMES: [Sprite; DIM.len()] = [const { OnceLock::new() }; DIM.len()];
  let model = model.min(ACTIVE.len() - 1);

  if let Some(index) = damage
    && let Some(bytes) = DAMAGE.get(index)
  {
    sprite(&DAMAGED[index], bytes)
  } else if active {
    sprite(&ACTIVE_FRAMES[model], ACTIVE[model])
  } else {
    sprite(&DIM_FRAMES[model], DIM[model])
  }
}

pub fn hit_frame(progress: f32) -> Option<Img> {
  static HIT_FRAMES: [Sprite; HIT.len()] = [const { OnceLock::new() }; HIT.len()];
  let index = ((progress * HIT.len() as f32) as usize).min(HIT.len() - 1);
  sprite(&HIT_FRAMES[index], HIT[index]).map(|frame| frame.absolute().top_0().left_0())
}

use crate::gui_theme::{GuiPalette, ease_in_out, guess_echo, with_alpha};
use gpui_kit::{
  Animation, AnimationExt, AnyElement, Bounds, Hsla, IntoElement, ParentElement, PathBuilder,
  Window, canvas, div, fill, point, rgb, rgba, size,
};
use rust_i18n::t;
use skyshield_core::app::MORPH_DURATION;
use skyshield_core::game::mission::{MissionState, Movement, Outcome, Phase};

pub fn page_padding(width: f32) -> f32 {
  if width < 360.0 { 12.0 } else { 16.0 }
}

pub fn radar_size(width: f32) -> f32 {
  (width - 2.0 * page_padding(width)).clamp(1.0, 340.0)
}

// Mirrors the gameplay header row: 44 px back button + 5 px padding + 1 px border.
pub const PLAY_MODE_ROW_HEIGHT: f32 = 50.0;

fn mission_title(mission: &MissionState) -> String {
  if mission.is_tutorial() {
    return t!("tutorial.title").to_string();
  }
  mission.config().level.map_or_else(
    || t!("custom.title").to_string(),
    skyshield_core::game::Level::label,
  )
}

pub fn clock(time: Duration, palette: GuiPalette) -> AnyElement {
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

pub fn mission_heading(mission: &MissionState, palette: GuiPalette) -> impl IntoElement {
  div()
    .font_family("Neboshchyt Pixel")
    .text_size(px(23.0))
    .text_center()
    .text_color(rgb(palette.foreground))
    .child(mission_title(mission))
}

const SWEEP_SPEED: f32 = 0.8;
const SWEEP_STEPS: usize = 12;
const SWEEP_STEP: f32 = 0.04;
const SWEEP_WIDTH: f32 = SWEEP_STEPS as f32 * SWEEP_STEP;
// Short phosphor tail, matching the beam width.
const SWEEP_TRAIL: f32 = SWEEP_WIDTH;
// First target angle before movement; the sweep starts centered on it.
const TARGET_ANGLE_OFFSET: f32 = -0.85;
const SWEEP_START: f32 = TARGET_ANGLE_OFFSET - SWEEP_WIDTH * 0.5;

// Targets light under the sweep wedge and fade over the trail behind it.
fn sweep_target_opacity(angle: f32, motion: f32) -> f32 {
  let offset = (angle - motion).rem_euclid(std::f32::consts::TAU);
  if offset <= SWEEP_WIDTH {
    1.0
  } else {
    let behind = std::f32::consts::TAU - offset;
    if behind < SWEEP_TRAIL {
      1.0 - behind / SWEEP_TRAIL
    } else {
      0.0
    }
  }
}

fn targets_masked(phase: Phase, movement_time: Option<f32>) -> bool {
  movement_time.is_some()
    && !matches!(
      phase,
      Phase::Finished(Outcome::Won | Outcome::AttemptsExhausted | Outcome::TimeExpired)
    )
}

// Only the active target appears on the radar during play.
fn radar_target_opacity(
  active: bool,
  hit_feedback: bool,
  masked: bool,
  angle: f32,
  motion: f32,
) -> f32 {
  if !masked {
    1.0
  } else if !active {
    0.0
  } else if hit_feedback {
    1.0
  } else {
    sweep_target_opacity(angle, motion)
  }
}

pub fn radar(
  mission: &MissionState,
  size: f32,
  palette: GuiPalette,
  movement_time: Option<f32>,
  hit_progress: Option<f32>,
  guess_progress: Option<f32>,
) -> AnyElement {
  let center = size / 2.0;
  let count = mission.config().target_count;
  let sprite_size = if count <= 12 {
    40.0_f32.min(size * 0.14)
  } else {
    20.0_f32.min(size * 0.056)
  };
  let motion = movement_time.unwrap_or(0.0) * SWEEP_SPEED;
  let sweep_angle = motion + SWEEP_START;
  let mask_targets = targets_masked(mission.phase(), movement_time);
  let hit_feedback = mission.phase() == Phase::HitFeedback;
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
      // Crosshair spans the radar bounds, snapped to whole pixels.
      let left = f32::from(bounds.origin.x).round();
      let top = f32::from(bounds.origin.y).round();
      let right = left + f32::from(bounds.size.width).round();
      let bottom = top + f32::from(bounds.size.height).round();
      let mut cross = PathBuilder::stroke(px(1.0));
      cross.move_to(point(px(left), px(cy)));
      cross.line_to(point(px(right), px(cy)));
      cross.move_to(point(px(cx), px(top)));
      cross.line_to(point(px(cx), px(bottom)));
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
      for step in 0..=SWEEP_STEPS {
        let angle = sweep_angle + step as f32 * SWEEP_STEP;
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
        .zip(mission.target_models())
        .enumerate()
        .filter_map(|(index, (damage, model))| {
          let active = index == mission.target_index();
          if damage.is_some() && !(active && mission.phase() == Phase::HitFeedback) {
            return None;
          }
          let ring = index / 16;
          let ring_count = (count - ring * 16).min(16);
          let angle = std::f32::consts::TAU * (index % 16) as f32 / ring_count as f32
            + ring as f32 * 0.31
            + TARGET_ANGLE_OFFSET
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
          let opacity =
            radar_target_opacity(active, hit_feedback, mask_targets, angle, sweep_angle);
          let origin = center - sprite_size / 2.0;
          Some(
            div()
              .absolute()
              .left(px(origin + radius * angle.cos()))
              .top(px(origin + radius * angle.sin()))
              .size(px(sprite_size))
              .opacity(opacity)
              .children(target(damage, model, active).map(|img| img.size(px(sprite_size))))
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
    .into_any_element()
}

// Restored base-version Home <-> Gameplay radar morph: three rings converge
// on the gameplay ring while the crosshair retracts and the sweep hands over.
pub fn radar_morph(
  palette: GuiPalette,
  from: (f32, f32, f32),
  to: (f32, f32, f32),
  to_game: bool,
  sweep_angle: f32,
) -> AnyElement {
  let (from_cx, from_cy, from_r) = from;
  let (to_cx, to_cy, to_r) = to;
  const RADAR_ALPHA: u8 = 0x38;
  const RING_ALPHA: u8 = 0xE6;
  const SWEEP_ALPHA: u8 = 0x24;
  // The logo mark's rings sit at 100/72/40 of its outer radius.
  const RING_SCALES: [f32; 3] = [1.0, 0.72, 0.40];

  let sweep_color: Hsla = rgba(with_alpha(palette.accent, SWEEP_ALPHA)).into();
  let mut layer = div().absolute().top_0().left_0().w_full().h_full();

  for (index, scale) in RING_SCALES.into_iter().enumerate() {
    let outer = index == 0;
    let (from_radius, to_radius) = if to_game {
      (from_r * scale, to_r)
    } else {
      (from_r, to_r * scale)
    };
    let (from_alpha, to_alpha) = if outer {
      if to_game {
        (RADAR_ALPHA, RING_ALPHA)
      } else {
        (RING_ALPHA, RADAR_ALPHA)
      }
    } else if to_game {
      (RADAR_ALPHA, 0)
    } else {
      (0, RADAR_ALPHA)
    };
    let (from_bw, to_bw) = if outer {
      if to_game { (2.0, 1.0) } else { (1.0, 2.0) }
    } else {
      (1.0, 1.0)
    };
    let id = ["trans-ring-0", "trans-ring-1", "trans-ring-2"][index];
    layer = layer.child(
      div()
        .absolute()
        .left(px(from_cx - from_radius))
        .top(px(from_cy - from_radius))
        .w(px(from_radius * 2.0))
        .h(px(from_radius * 2.0))
        .rounded_full()
        .border(px(from_bw))
        .border_color(rgba(with_alpha(palette.accent, from_alpha)))
        .with_animation(id, morph_anim(), move |el, d| {
          let radius = from_radius + (to_radius - from_radius) * d;
          let alpha = from_alpha as f32 + (to_alpha as f32 - from_alpha as f32) * d;
          let bw = from_bw + (to_bw - from_bw) * d;
          let cx = from_cx + (to_cx - from_cx) * d;
          let cy = from_cy + (to_cy - from_cy) * d;
          el.left(px(cx - radius))
            .top(px(cy - radius))
            .w(px(radius * 2.0))
            .h(px(radius * 2.0))
            .border(px(bw))
            .border_color(rgba(with_alpha(palette.accent, alpha as u8)))
        }),
    );
  }

  let (len_from, len_to) = if to_game {
    (from_r * 2.0, 0.0)
  } else {
    (0.0, to_r * 2.0)
  };
  let (cross_from, cross_to) = if to_game {
    (RADAR_ALPHA, 0)
  } else {
    (0, RADAR_ALPHA)
  };
  let cross_color = rgba(with_alpha(palette.accent, cross_from));

  let h_line = div()
    .absolute()
    .left(px(from_cx - len_from * 0.5))
    .top(px(from_cy - 0.5))
    .w(px(len_from))
    .h(px(1.0))
    .bg(cross_color)
    .with_animation("trans-cross-h", morph_anim(), move |el, d| {
      let len = len_from + (len_to - len_from) * d;
      let alpha = cross_from as f32 + (cross_to as f32 - cross_from as f32) * d;
      let cx = from_cx + (to_cx - from_cx) * d;
      let cy = from_cy + (to_cy - from_cy) * d;
      el.left(px(cx - len * 0.5))
        .top(px(cy - 0.5))
        .w(px(len))
        .bg(rgba(with_alpha(palette.accent, alpha as u8)))
    });

  let v_line = div()
    .absolute()
    .left(px(from_cx - 0.5))
    .top(px(from_cy - len_from * 0.5))
    .w(px(1.0))
    .h(px(len_from))
    .bg(cross_color)
    .with_animation("trans-cross-v", morph_anim(), move |el, d| {
      let len = len_from + (len_to - len_from) * d;
      let alpha = cross_from as f32 + (cross_to as f32 - cross_from as f32) * d;
      let cx = from_cx + (to_cx - from_cx) * d;
      let cy = from_cy + (to_cy - from_cy) * d;
      el.left(px(cx - 0.5))
        .top(px(cy - len * 0.5))
        .h(px(len))
        .bg(rgba(with_alpha(palette.accent, alpha as u8)))
    });

  let (side_from, side_to) = (from_r * 2.0, to_r * 2.0);
  let sweep = canvas(
    |_, _, _| (),
    move |bounds, _, window, _| {
      let cx = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
      let cy = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
      let r = f32::from(bounds.size.width).min(f32::from(bounds.size.height)) * 0.5;
      if r <= 0.0 {
        return;
      }
      paint_radar_sweep(window, cx, cy, r, sweep_angle, sweep_color);
    },
  )
  .absolute()
  .left(px(from_cx - side_from * 0.5))
  .top(px(from_cy - side_from * 0.5))
  .w(px(side_from))
  .h(px(side_from))
  .with_animation("trans-sweep", morph_anim(), move |el, d| {
    let side = side_from + (side_to - side_from) * d;
    let cx = from_cx + (to_cx - from_cx) * d;
    let cy = from_cy + (to_cy - from_cy) * d;
    let opacity = if to_game {
      (1.0 - (d - 0.6) / 0.4).clamp(0.0, 1.0)
    } else {
      (d / 0.4).clamp(0.0, 1.0)
    };
    el.left(px(cx - side * 0.5))
      .top(px(cy - side * 0.5))
      .w(px(side))
      .h(px(side))
      .opacity(opacity)
  });

  layer
    .child(h_line)
    .child(v_line)
    .child(sweep)
    .into_any_element()
}

fn morph_anim() -> Animation {
  Animation::new(MORPH_DURATION).with_easing(ease_in_out)
}

fn paint_radar_sweep(window: &mut Window, cx: f32, cy: f32, r: f32, angle: f32, color: Hsla) {
  let mut path = PathBuilder::fill();
  path.move_to(point(px(cx), px(cy)));
  let steps = 24;
  for i in 0..=steps {
    let a = angle + (i as f32 / steps as f32) * 0.65;
    path.line_to(point(px(cx + r * a.cos()), px(cy + r * a.sin())));
  }
  path.close();
  if let Ok(path) = path.build() {
    window.paint_path(path, color);
  }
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

pub fn attempt_meter(
  mission: &MissionState,
  palette: GuiPalette,
  on_clock_bounds: impl Fn(Option<gpui::Bounds<gpui::Pixels>>) + 'static,
) -> AnyElement {
  let label = skyshield_core::app::mission_attempts(mission);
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
  let has_clock = clock.is_some();
  if let Some(clock) = clock {
    row = row.child(clock);
  }
  row
    .on_children_prepainted(move |children, _, _| {
      on_clock_bounds(if has_clock {
        children.last().copied()
      } else {
        None
      });
    })
    .into_any_element()
}

pub fn meter_segments(count: usize, filled: usize, palette: GuiPalette) -> gpui_kit::Div {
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

pub fn register_font(cx: &mut gpui_kit::App) {
  if cx
    .text_system()
    .add_fonts(vec![std::borrow::Cow::Borrowed(include_bytes!(
      "../assets/neboshchyt/fonts/NeboshchytPixel-Regular.ttf"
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
pub const MENU_LOGO: f32 = 94.0;
const BRAND_GAP: f32 = 12.0;
const BRAND_TITLE_HEIGHT: f32 = 44.0;
const LOADING_GAP: f32 = 18.0;
const LOADING_HEIGHT: f32 = 7.0;
pub const MENU_TOP: f32 = 12.0;
pub const MENU_BRAND_TOP: f32 = 14.0;
pub const MENU_CARD_MAX_HEIGHT: f32 = 84.0;
// Cards can shrink to this on short viewports before Home scrolls.
pub const MENU_CARD_MIN_HEIGHT: f32 = 76.0;
// Brand block, four minimum cards, spacer, footer buttons and links, and seven gaps.
pub const MENU_MIN_HEIGHT: f32 = 246.0 + 4.0 * MENU_CARD_MIN_HEIGHT + 48.0 + 44.0 + 7.0 * 12.0;

// The radar mark's outer ring is 100 of 256 SVG units inside the logo box.
const LOGO_RING_RATIO: f32 = 100.0 / 256.0;

pub fn menu_logo_slot(width: f32) -> (f32, f32, f32) {
  (
    width * 0.5,
    MENU_TOP + MENU_BRAND_TOP + MENU_LOGO * 0.5,
    MENU_LOGO * LOGO_RING_RATIO,
  )
}

pub fn brand(palette: GuiPalette, splash: bool) -> AnyElement {
  brand_at_size(palette, if splash { SPLASH_LOGO } else { MENU_LOGO })
}

fn brand_at_size(palette: GuiPalette, logo_size: f32) -> AnyElement {
  static DARK: Sprite = OnceLock::new();
  static LIGHT: Sprite = OnceLock::new();
  let mark = if palette.background < 0x808080 {
    sprite(
      &DARK,
      include_bytes!("../assets/neboshchyt/branding/radar_dark.png"),
    )
  } else {
    sprite(
      &LIGHT,
      include_bytes!("../assets/neboshchyt/branding/radar_light.png"),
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
        .child(skyshield_locales::app_name()),
    )
    .into_any_element()
}

// City silhouette traced from docs/design/final/01_home.png, shared by Splash and Home.
// Rectangles are in reference pixels; the last tuple value selects the recessed tone.
type CityRect = (u16, u16, u16, u16, bool);

const CITY_BUILDINGS: [CityRect; 25] = [
  (0, 58, 16, 83, false),
  (17, 63, 26, 83, false),
  (27, 50, 51, 83, false),
  (52, 58, 59, 83, false),
  (60, 38, 93, 83, false),
  (70, 34, 83, 83, false),
  (94, 58, 99, 83, false),
  (100, 50, 122, 83, false),
  (123, 58, 143, 83, false),
  (144, 65, 164, 83, false),
  (165, 58, 177, 83, false),
  (178, 50, 192, 83, false),
  (193, 41, 230, 83, false),
  (231, 50, 245, 83, false),
  (246, 59, 272, 83, false),
  (273, 52, 295, 83, false),
  (296, 39, 324, 83, false),
  (325, 45, 330, 83, false),
  (331, 23, 352, 83, false),
  (346, 17, 352, 83, false),
  (353, 25, 356, 83, false),
  (357, 26, 364, 83, false),
  (365, 45, 394, 83, false),
  (395, 58, 407, 83, false),
  (408, 53, 427, 83, false),
];

#[derive(Clone, Copy)]
enum WindowTint {
  Warm,
  Accent,
}

#[derive(Clone, Copy)]
struct CityWindow {
  x: u16,
  y: u16,
  size: u16,
  tint: WindowTint,
  default_lit: bool,
  period_ms: u64,
  phase_ms: u64,
}

const fn window(
  x: u16,
  y: u16,
  size: u16,
  tint: WindowTint,
  default_lit: bool,
  period_ms: u64,
  phase_ms: u64,
) -> CityWindow {
  CityWindow {
    x,
    y,
    size,
    tint,
    default_lit,
    period_ms,
    phase_ms,
  }
}

const CITY_WINDOWS: [CityWindow; 10] = [
  window(69, 50, 6, WindowTint::Accent, true, 2100, 150),
  window(81, 61, 6, WindowTint::Accent, true, 2500, 630),
  window(339, 34, 6, WindowTint::Warm, true, 2300, 940),
  window(350, 42, 6, WindowTint::Warm, true, 2700, 410),
  window(40, 62, 6, WindowTint::Accent, false, 1900, 320),
  window(110, 61, 6, WindowTint::Warm, false, 2900, 1100),
  window(219, 57, 6, WindowTint::Accent, false, 2400, 780),
  window(311, 56, 6, WindowTint::Warm, false, 3100, 520),
  window(350, 52, 6, WindowTint::Accent, false, 2200, 1450),
  window(378, 56, 6, WindowTint::Warm, false, 2600, 890),
];

#[derive(Clone, Copy)]
struct CityLayout {
  width: f32,
  height: f32,
  buildings: &'static [CityRect],
  windows: &'static [CityWindow],
}

const CITY_LAYOUT: CityLayout = CityLayout {
  width: 428.0,
  height: 84.0,
  buildings: &CITY_BUILDINGS,
  windows: &CITY_WINDOWS,
};

fn blend_toward(color: u32, toward: u32, amount: f32) -> u32 {
  let amount = amount.clamp(0.0, 1.0);
  let channel = |shift: u32| {
    let from = ((toward >> shift) & 0xff) as f32;
    let to = ((color >> shift) & 0xff) as f32;
    ((from + (to - from) * amount).round() as u32) << shift
  };
  channel(16) | channel(8) | channel(0)
}

pub fn splash_city(palette: GuiPalette, elapsed: Option<Duration>) -> AnyElement {
  city(palette, CITY_LAYOUT, elapsed, 1.0)
}

pub fn home_city(palette: GuiPalette, elapsed: Option<Duration>) -> AnyElement {
  city(palette, CITY_LAYOUT, elapsed, 1.0)
}

fn window_bucket_lit(index: usize, window: CityWindow, step: u64) -> bool {
  if step == 0 {
    return window.default_lit;
  }
  let mut x = (index as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)
    ^ step.wrapping_mul(0xBF58_476D_1CE4_E5B9);
  x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
  x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
  x ^= x >> 31;
  let threshold = if window.default_lit { 72 } else { 36 };
  (x % 100) < threshold
}

fn window_lit_factor(index: usize, window: CityWindow, elapsed: Option<Duration>) -> f32 {
  let Some(elapsed) = elapsed else {
    return if window.default_lit { 1.0 } else { 0.0 };
  };
  let ms = elapsed.as_millis() as u64 + window.phase_ms;
  let period = window.period_ms.max(400);
  let step = ms / period;
  let into_step = ms % period;
  let curr = if window_bucket_lit(index, window, step) {
    1.0
  } else {
    0.0
  };
  let prev = if step == 0 {
    curr
  } else if window_bucket_lit(index, window, step - 1) {
    1.0
  } else {
    0.0
  };
  let fade_ms = 220;
  if into_step < fade_ms {
    let t = into_step as f32 / fade_ms as f32;
    prev + (curr - prev) * t
  } else {
    curr
  }
}

fn city(
  palette: GuiPalette,
  layout: CityLayout,
  elapsed: Option<Duration>,
  base_opacity: f32,
) -> AnyElement {
  let base_opacity = base_opacity.clamp(0.0, 1.0);
  let tones = if palette.background < 0x808080 {
    [0x02141F, 0x041A27]
  } else {
    [0x93B4BE, 0xA8C2CC]
  };
  let tones = tones.map(|color| blend_toward(color, palette.background, base_opacity));
  let dim = blend_toward(palette.accent, tones[0], 0.28);
  let width = layout.width;
  let height = layout.height;
  let buildings = layout.buildings;
  let windows = layout.windows;
  canvas(
    |_, _, _| (),
    move |bounds, _, window, _| {
      let origin_x = f32::from(bounds.origin.x);
      let origin_y = f32::from(bounds.origin.y);
      let scale_x = f32::from(bounds.size.width) / width;
      let scale_y = f32::from(bounds.size.height) / height;
      let mut paint = |x: f32, y: f32, rect_width: f32, rect_height: f32, color| {
        window.paint_quad(fill(
          Bounds {
            origin: point(px(origin_x + x * scale_x), px(origin_y + y * scale_y)),
            size: size(px(rect_width * scale_x), px(rect_height * scale_y)),
          },
          color,
        ));
      };
      // Soft atmospheric teal horizon glow behind the dark skyline, matching 01_home.png.
      for step in 0..8 {
        let t = (step + 1) as f32 / 8.0;
        let y = 4.0 + (height - 4.0) * (step as f32 / 8.0);
        paint(
          0.0,
          y,
          width,
          height - y,
          rgb(palette.accent).opacity(0.022 * t * base_opacity),
        );
      }
      for &(x0, y0, x1, y1, recessed) in buildings {
        let bx = f32::from(x0);
        let by = f32::from(y0);
        let bw = f32::from(x1 - x0 + 1) + 0.5;
        let bh = f32::from(y1 - y0 + 1);
        paint(bx, by, bw, bh, rgb(tones[usize::from(recessed)]));
      }
      for (index, &window_slot) in windows.iter().enumerate() {
        let lit_factor = window_lit_factor(index, window_slot, elapsed);
        let lit_color = match window_slot.tint {
          WindowTint::Warm => palette.warm,
          WindowTint::Accent => palette.accent,
        };
        let window_size = f32::from(window_slot.size);
        let wx = f32::from(window_slot.x);
        let wy = f32::from(window_slot.y);
        if lit_factor > 0.01 {
          let color = blend_toward(lit_color, dim, lit_factor);
          paint(
            wx - 2.0,
            wy - 2.0,
            window_size + 4.0,
            window_size + 4.0,
            rgb(lit_color).opacity(0.22 * lit_factor),
          );
          let dw = (window_size * (0.7 + 0.3 * lit_factor)).round();
          paint(
            wx + (window_size - dw) * 0.5,
            wy,
            dw,
            window_size,
            rgb(color),
          );
        } else {
          let dw = (window_size * 0.7).round();
          paint(wx + (window_size - dw) * 0.5, wy, dw, window_size, rgb(dim));
        }
      }
      // Fade left and right edges into the background so wide windows never show a clipped box.
      let fade_w = 56.0;
      let steps = 12;
      for step in 0..steps {
        let frac = 1.0 - step as f32 / steps as f32;
        let strip_w = fade_w * frac;
        let alpha = 0.22 * frac;
        paint(
          0.0,
          0.0,
          strip_w,
          height,
          rgb(palette.background).opacity(alpha),
        );
        paint(
          width - strip_w,
          0.0,
          strip_w,
          height,
          rgb(palette.background).opacity(alpha),
        );
      }
    },
  )
  .w_full()
  .aspect_ratio(width / height)
  .into_any_element()
}

pub fn flying_brand(palette: GuiPalette, progress: f32) -> AnyElement {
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

pub fn splash(
  palette: GuiPalette,
  elapsed: Option<Duration>,
  bottom: f32,
  flying: bool,
  reduced_motion: bool,
) -> AnyElement {
  let segment = elapsed.map(|time| (time.as_millis() / 58 % 12) as usize);
  let city_elapsed = (!reduced_motion).then(|| elapsed.unwrap_or(Duration::ZERO));

  div()
    .relative()
    .flex_1()
    .min_h_0()
    .w_full()
    .overflow_hidden()
    .flex()
    .items_center()
    .justify_center()
    .child(
      div()
        .absolute()
        .bottom(px(bottom))
        .left_0()
        .right_0()
        .mx_auto()
        .w_full()
        .max_w(px(430.0))
        .child(splash_city(palette, city_elapsed)),
    )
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

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn sweep_lights_targets_under_beam_and_fades_behind_it() {
    assert_eq!(sweep_target_opacity(0.0, 0.0), 1.0);
    assert_eq!(sweep_target_opacity(SWEEP_WIDTH * 0.5, 0.0), 1.0);
    assert_eq!(sweep_target_opacity(SWEEP_WIDTH + 0.01, 0.0), 0.0);
    assert_eq!(sweep_target_opacity(3.0, 0.0), 0.0);
    assert!((sweep_target_opacity(0.0, SWEEP_TRAIL * 0.5) - 0.5).abs() < 1e-5);
    assert_eq!(sweep_target_opacity(0.0, SWEEP_TRAIL + 0.01), 0.0);
  }

  #[test]
  fn abandoning_a_mission_keeps_targets_masked_during_the_exit_morph() {
    assert!(targets_masked(
      Phase::Finished(Outcome::Abandoned),
      Some(0.0)
    ));
    assert!(!targets_masked(Phase::Finished(Outcome::Won), Some(0.0)));
    assert!(!targets_masked(
      Phase::Finished(Outcome::TimeExpired),
      Some(0.0)
    ));
    assert!(!targets_masked(Phase::Playing, None));
  }

  #[test]
  fn sweep_starts_with_the_first_target_under_its_light() {
    assert_eq!(sweep_target_opacity(TARGET_ANGLE_OFFSET, SWEEP_START), 1.0);
  }

  #[test]
  fn only_the_active_target_is_drawn_while_the_sweep_masks_targets() {
    assert_eq!(radar_target_opacity(false, false, true, 0.0, 0.0), 0.0);
    assert_eq!(radar_target_opacity(true, false, true, 0.0, 0.0), 1.0);
    assert_eq!(radar_target_opacity(true, false, true, 3.0, 0.0), 0.0);
    assert_eq!(radar_target_opacity(true, true, true, 3.0, 0.0), 1.0);
    assert_eq!(radar_target_opacity(false, false, false, 3.0, 0.0), 1.0);
  }

  #[test]
  fn sweep_lighting_wraps_across_zero() {
    let motion = std::f32::consts::TAU - 0.1;
    assert_eq!(sweep_target_opacity(0.05, motion), 1.0);
    let expected = 1.0 - 0.1 / SWEEP_TRAIL;
    assert!((sweep_target_opacity(0.0, 0.1) - expected).abs() < 1e-5);
  }

  #[test]
  fn city_windows_animate_randomly_and_respect_reduced_motion() {
    let static_lit = CITY_WINDOWS
      .iter()
      .enumerate()
      .filter(|&(index, &window)| window_lit_factor(index, window, None) > 0.5)
      .count();
    assert_eq!(static_lit, 4);

    let mut saw_change = false;
    let initial: Vec<bool> = CITY_WINDOWS
      .iter()
      .enumerate()
      .map(|(index, &window)| window_lit_factor(index, window, Some(Duration::ZERO)) > 0.5)
      .collect();
    for step in 1..20 {
      let elapsed = Some(Duration::from_millis(step * 1500));
      for (index, &window) in CITY_WINDOWS.iter().enumerate() {
        let factor = window_lit_factor(index, window, elapsed);
        assert!((0.0..=1.0).contains(&factor));
        if (factor > 0.5) != initial[index] {
          saw_change = true;
        }
      }
    }
    assert!(saw_change);
  }

  #[test]
  fn city_windows_sit_on_their_buildings() {
    let layout = CITY_LAYOUT;
    let width = layout.width as usize;
    let height = layout.height as usize;
    let mut grid = vec![false; width * height];
    for &(x0, y0, x1, y1, _) in layout.buildings {
      assert!(x0 <= x1 && x1 < layout.width as u16);
      assert!(y0 <= y1 && y1 < layout.height as u16);
      for y in y0..=y1 {
        for x in x0..=x1 {
          grid[y as usize * width + x as usize] = true;
        }
      }
    }
    for window in layout.windows {
      for dy in 0..window.size {
        for dx in 0..window.size {
          let x = (window.x + dx) as usize;
          let y = (window.y + dy) as usize;
          assert!(x < width && y < height);
          assert!(
            grid[y * width + x],
            "window {},{} is outside the city silhouette",
            window.x,
            window.y
          );
        }
      }
    }
  }
}
