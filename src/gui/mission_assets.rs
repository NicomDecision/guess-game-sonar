use gpui_kit::{Image, ImageFormat, Img, RenderImage, Styled, SvgRenderer, img, px};
use std::sync::{Arc, OnceLock};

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
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{AnyElement, IntoElement, ParentElement, PathBuilder, div, point, rgb};
use rust_i18n::t;

pub(super) fn radar(
  mission: &MissionState,
  size: f32,
  palette: GuiPalette,
  movement_time: Option<f32>,
  hit_progress: Option<f32>,
  guess_progress: Option<f32>,
) -> AnyElement {
  let center = size / 2.0;
  let count = mission.config().target_count;
  let sprite_size = if count <= 12 { TARGET_SIZE } else { 20.0 };
  let motion = movement_time.unwrap_or(0.0) * 0.8;
  let sweep = gpui_kit::canvas(
    |_, _, _| (),
    move |bounds, _, window, _| {
      let center = bounds.center();
      let radius = size * 0.48;
      let mut path = PathBuilder::fill();
      path.move_to(center);
      for step in 0..=12 {
        let angle = motion + step as f32 * 0.04;
        path.line_to(center + point(px(radius * angle.cos()), px(radius * angle.sin())));
      }
      path.close();
      if let Ok(path) = path.build() {
        window.paint_path(path, rgb(palette.accent).opacity(0.12));
      }
      let mut ticks = PathBuilder::stroke(px(1.0));
      for index in 0..32 {
        let angle = index as f32 * std::f32::consts::TAU / 32.0;
        let outer = size * 0.495;
        let inner = outer - if index % 8 == 0 { 9.0 } else { 5.0 };
        ticks.move_to(center + point(px(inner * angle.cos()), px(inner * angle.sin())));
        ticks.line_to(center + point(px(outer * angle.cos()), px(outer * angle.sin())));
      }
      if let Ok(path) = ticks.build() {
        window.paint_path(path, rgb(palette.accent));
      }
    },
  )
  .absolute()
  .size_full();
  let direction = guess_progress.map(|_| match mission.round().last_direction() {
    Some(GuessDirection::Low) => "↑",
    Some(GuessDirection::High) => "↓",
    _ => "",
  });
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
    .children([0.25, 0.50, 0.75].map(|fraction| {
      let diameter = size * fraction;
      div()
        .absolute()
        .top(px(center - diameter / 2.0))
        .left(px(center - diameter / 2.0))
        .size(px(diameter))
        .rounded_full()
        .border_1()
        .border_color(rgb(palette.accent).opacity(0.30))
    }))
    .child(
      div()
        .absolute()
        .top(px(center))
        .w_full()
        .h(px(1.0))
        .bg(rgb(palette.accent).opacity(0.25)),
    )
    .child(
      div()
        .absolute()
        .left(px(center))
        .h_full()
        .w(px(1.0))
        .bg(rgb(palette.accent).opacity(0.25)),
    )
    .child(sweep)
    .children(
      guess_progress.map(|progress| guess_echo(palette, mission.round().proximity(), progress)),
    )
    .children(mission.damage_ids().enumerate().map(|(index, damage)| {
      let active = index == mission.target_index() && mission.phase() != Phase::Intro;
      let ring = index / 16;
      let ring_count = (count - ring * 16).min(16);
      let angle = std::f32::consts::TAU * (index % 16) as f32 / ring_count as f32
        + ring as f32 * 0.31
        + match mission.config().movement {
          Movement::Slow => motion * 0.15,
          Movement::Continuous => motion * 0.50,
          _ => 0.0,
        };
      let approach =
        if active && movement_time.is_some() && mission.config().movement == Movement::OnMiss {
          mission.round().attempts.min(8) as f32 * 1.5
        } else {
          0.0
        };
      let radius = size * (0.39 - ring as f32 * 0.108) - approach;
      let origin = center - sprite_size / 2.0;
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
        )
    }))
    .child(
      div()
        .absolute()
        .size(px(6.0))
        .rounded_full()
        .bg(rgb(palette.accent)),
    )
    .children(direction.map(|arrow| {
      div()
        .absolute()
        .top(px(center - 32.0))
        .text_xl()
        .text_color(rgb(palette.accent))
        .child(arrow)
    }))
    .into_any_element()
}

pub(super) fn attempt_meter(mission: &MissionState, palette: GuiPalette) -> AnyElement {
  let label = crate::app::mission_attempts(mission);
  let segments = mission.config().attempt_budget.map(|budget| {
    let count = budget.min(20);
    let remaining = mission.attempts_remaining().unwrap_or(0);
    let filled = remaining.saturating_mul(count).div_ceil(budget);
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
  });
  div()
    .w_full()
    .flex()
    .items_center()
    .justify_between()
    .gap(px(8.0))
    .font_family(super::MONO_FONT)
    .text_sm()
    .text_color(rgb(palette.foreground))
    .child(t!("play.guesses").to_string())
    .children(segments)
    .child(label)
    .into_any_element()
}

pub(super) fn register_font(cx: &mut gpui_kit::App) {
  let _ = cx
    .text_system()
    .add_fonts(vec![std::borrow::Cow::Borrowed(include_bytes!(
      "../../assets/neboshchyt/fonts/NeboshchytPixel-Regular.ttf"
    ))]);
}

pub(super) fn brand(palette: GuiPalette, splash: bool) -> AnyElement {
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
  let logo_size = if splash { 144.0 } else { 84.0 };
  div()
    .flex()
    .flex_col()
    .items_center()
    .justify_center()
    .gap(px(12.0))
    .when(splash, |el| el.flex_1())
    .children(mark.map(|image| image.size(px(logo_size))))
    .child(
      div()
        .font_family("Neboshchyt Pixel")
        .text_size(px(34.0))
        .text_color(rgb(palette.foreground))
        .child(t!("menu.brand").to_string()),
    )
    .into_any_element()
}

pub(super) fn rating(mission: &MissionState, id: &'static str) -> AnyElement {
  use gpui_kit::{InteractiveElement, StatefulInteractiveElement};

  div()
    .id(id)
    .w_full()
    .max_h(px(108.0))
    .overflow_y_scroll()
    .child(
      div()
        .flex()
        .flex_none()
        .flex_wrap()
        .justify_center()
        .gap(px(4.0))
        .children(
          mission
            .damage_ids()
            .map(|damage| div().size(px(TARGET_SIZE)).children(target(damage, false))),
        ),
    )
    .into_any_element()
}
