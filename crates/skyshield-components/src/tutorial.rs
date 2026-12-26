use crate::gui_theme::{GuiPalette, with_alpha};
use gpui::{
  Anchor, Animation, AnimationExt, AnyElement, BorderStyle, Bounds, Edges, Element, ElementId,
  GlobalElementId, Hsla, InspectorElementId, InteractiveElement, IntoElement, LayoutId,
  ParentElement, PathBuilder, Pixels, Style, Styled, Window, anchored, div, fill, point, px, quad,
  rgb, rgba, size,
};
use rust_i18n::t;
use skyshield_core::tutorial::TutorialStep;
use std::time::Duration;

const SPOTLIGHT_DURATION: Duration = Duration::from_millis(170);
const TOOLTIP_MARGIN: f32 = 12.0;
const TOOLTIP_GAP: f32 = 14.0;
const TOOLTIP_MAX_WIDTH: f32 = 320.0;
const TOOLTIP_HEIGHT: f32 = 180.0;
const TOOLTIP_HEIGHT_COMPACT: f32 = 108.0;
const ARROW_HALF_WIDTH: f32 = 7.0;
const ARROW_DEPTH: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
  pub x: f32,
  pub y: f32,
  pub width: f32,
  pub height: f32,
}

impl Rect {
  pub fn right(self) -> f32 {
    self.x + self.width
  }

  pub fn bottom(self) -> f32 {
    self.y + self.height
  }

  pub fn center_x(self) -> f32 {
    self.x + self.width * 0.5
  }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrowSide {
  Above,
  Below,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpotlightArrow {
  pub side: ArrowSide,
  pub tip: (f32, f32),
  pub left: (f32, f32),
  pub right: (f32, f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpotlightLayout {
  pub tooltip: Rect,
  pub arrow: Option<SpotlightArrow>,
}

fn clamp(value: f32, min: f32, max: f32) -> f32 {
  if max < min {
    min
  } else {
    value.clamp(min, max)
  }
}

pub fn spotlight_layout(
  target: Option<Rect>,
  viewport: Rect,
  tooltip_height: f32,
) -> SpotlightLayout {
  let width = TOOLTIP_MAX_WIDTH
    .min(viewport.width - TOOLTIP_MARGIN * 2.0)
    .max(1.0);
  let min_x = viewport.x + TOOLTIP_MARGIN;
  let max_x = viewport.right() - TOOLTIP_MARGIN - width;
  let max_y = (viewport.bottom() - tooltip_height).max(viewport.y);
  let Some(target) = target else {
    let tooltip = Rect {
      x: clamp(viewport.center_x() - width * 0.5, min_x, max_x),
      y: clamp(
        viewport.y + (viewport.height - tooltip_height) * 0.5,
        viewport.y,
        max_y,
      ),
      width,
      height: tooltip_height,
    };
    return SpotlightLayout {
      tooltip,
      arrow: None,
    };
  };
  let x = clamp(target.center_x() - width * 0.5, min_x, max_x);
  let below_y = target.bottom() + TOOLTIP_GAP;
  let above_y = target.y - TOOLTIP_GAP - tooltip_height;
  let (y, side) = if below_y + tooltip_height <= viewport.bottom() {
    (below_y, ArrowSide::Below)
  } else if above_y >= viewport.y {
    (above_y, ArrowSide::Above)
  } else if target.y + target.height * 0.5 < viewport.y + viewport.height * 0.5 {
    (clamp(below_y, viewport.y, max_y), ArrowSide::Below)
  } else {
    (clamp(above_y, viewport.y, max_y), ArrowSide::Above)
  };
  let arrow_x = clamp(target.center_x(), x + 18.0, x + width - 18.0);
  let arrow = match side {
    ArrowSide::Below => SpotlightArrow {
      side,
      tip: (arrow_x, target.bottom() + 1.0),
      left: (arrow_x - ARROW_HALF_WIDTH, y + ARROW_DEPTH),
      right: (arrow_x + ARROW_HALF_WIDTH, y + ARROW_DEPTH),
    },
    ArrowSide::Above => SpotlightArrow {
      side,
      tip: (arrow_x, target.y - 1.0),
      left: (arrow_x - ARROW_HALF_WIDTH, y + tooltip_height - ARROW_DEPTH),
      right: (arrow_x + ARROW_HALF_WIDTH, y + tooltip_height - ARROW_DEPTH),
    },
  };
  SpotlightLayout {
    tooltip: Rect {
      x,
      y,
      width,
      height: tooltip_height,
    },
    arrow: Some(arrow),
  }
}

pub fn step_copy(step: TutorialStep) -> (String, String) {
  match step {
    TutorialStep::Objective => (
      t!("tutorial.objective_title").to_string(),
      t!("tutorial.objective_body").to_string(),
    ),
    TutorialStep::Radar => (
      t!("tutorial.radar_title").to_string(),
      t!("tutorial.radar_body").to_string(),
    ),
    TutorialStep::Attempts => (
      t!("tutorial.attempts_title").to_string(),
      t!("tutorial.attempts_body").to_string(),
    ),
    TutorialStep::Countdown => (
      t!("tutorial.countdown_title").to_string(),
      t!("tutorial.countdown_body").to_string(),
    ),
    TutorialStep::Range => (
      t!("tutorial.range_title").to_string(),
      t!("tutorial.range_body").to_string(),
    ),
    TutorialStep::Options => (
      t!("tutorial.options_title").to_string(),
      t!("tutorial.options_body").to_string(),
    ),
    TutorialStep::Mechanic => (
      t!("tutorial.mechanic_title").to_string(),
      t!("tutorial.mechanic_body").to_string(),
    ),
    TutorialStep::Destroy => (
      t!("tutorial.destroy_title").to_string(),
      t!("tutorial.destroy_body").to_string(),
    ),
    TutorialStep::Completed => (
      t!("tutorial.complete_title").to_string(),
      t!("tutorial.complete_body").to_string(),
    ),
  }
}

fn clamp_to_viewport(bounds: Bounds<Pixels>, viewport: Rect) -> Option<Rect> {
  let x0 = f32::from(bounds.origin.x).max(viewport.x);
  let y0 = f32::from(bounds.origin.y).max(viewport.y);
  let x1 = (f32::from(bounds.origin.x) + f32::from(bounds.size.width)).min(viewport.right());
  let y1 = (f32::from(bounds.origin.y) + f32::from(bounds.size.height)).min(viewport.bottom());
  (x1 > x0 && y1 > y0).then_some(Rect {
    x: x0,
    y: y0,
    width: x1 - x0,
    height: y1 - y0,
  })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SafeViewport {
  pub width: f32,
  pub height: f32,
  pub safe_top: f32,
  pub safe_bottom: f32,
}

pub fn spotlight_overlay(
  palette: GuiPalette,
  step: TutorialStep,
  safe: SafeViewport,
  target: Option<Bounds<Pixels>>,
  action: Option<AnyElement>,
  occlude: bool,
) -> AnyElement {
  let viewport = Rect {
    x: 0.0,
    y: safe.safe_top,
    width: safe.width,
    height: (safe.height - safe.safe_top - safe.safe_bottom).max(1.0),
  };
  render_spotlight(palette, step, viewport, target, action, occlude, false)
}

pub fn desktop_spotlight_overlay(
  palette: GuiPalette,
  step: TutorialStep,
  viewport: Rect,
  target: Option<Bounds<Pixels>>,
  action: Option<AnyElement>,
  occlude: bool,
) -> AnyElement {
  render_spotlight(palette, step, viewport, target, action, occlude, true)
}

fn render_spotlight(
  palette: GuiPalette,
  step: TutorialStep,
  viewport: Rect,
  target: Option<Bounds<Pixels>>,
  action: Option<AnyElement>,
  occlude: bool,
  window_coordinates: bool,
) -> AnyElement {
  let target_rect = target.and_then(|bounds| clamp_to_viewport(bounds, viewport));
  let tooltip_height = if action.is_some() {
    TOOLTIP_HEIGHT
  } else {
    TOOLTIP_HEIGHT_COMPACT
  };
  let layout = spotlight_layout(target_rect, viewport, tooltip_height);
  let (title, body) = step_copy(step);
  let dim: Hsla = rgba(with_alpha(palette.background, 0xC4)).into();
  let accent: Hsla = rgb(palette.accent).into();
  let area = viewport;
  let hole = target_rect;
  let arrow = layout.arrow;

  let anchor_bottom = layout
    .arrow
    .is_some_and(|arrow| arrow.side == ArrowSide::Above);
  let tooltip = div()
    .id("tutorial-tooltip")
    .debug_selector(|| "tutorial-tooltip".into())
    .w(px(layout.tooltip.width))
    .min_h(px(tooltip_height))
    .rounded(px(14.0))
    .bg(rgb(palette.surface))
    .border_1()
    .border_color(rgb(palette.accent))
    .px(px(14.0))
    .py(px(12.0))
    .flex()
    .flex_col()
    .gap(px(6.0));
  let tooltip = tooltip
    .child(
      div()
        .flex_none()
        .font_family("Neboshchyt Pixel")
        .text_size(px(16.0))
        .text_color(rgb(palette.accent))
        .child(title),
    )
    .child(
      div()
        .flex_1()
        .min_h(px(0.0))
        .text_size(px(13.0))
        .text_color(rgb(palette.foreground))
        .child(body),
    )
    .children(action.map(|action| div().flex_none().w_full().child(action)));

  let tooltip = if window_coordinates {
    // The desktop window frame can shift the layer but not the measured target.
    let (anchor, y) = if anchor_bottom {
      (Anchor::BottomLeft, layout.tooltip.bottom())
    } else {
      (Anchor::TopLeft, layout.tooltip.y)
    };
    anchored()
      .anchor(anchor)
      .position(point(px(layout.tooltip.x), px(y)))
      .snap_to_window()
      .child(tooltip)
      .into_any_element()
  } else {
    let tooltip = tooltip.absolute().left(px(layout.tooltip.x - area.x));
    if anchor_bottom {
      tooltip.bottom(px(area.bottom() - layout.tooltip.bottom()))
    } else {
      tooltip.top(px(layout.tooltip.y - area.y))
    }
    .into_any_element()
  };

  let layer = div().id(("tutorial-overlay", step as usize)).absolute();
  let mut layer = if window_coordinates {
    layer.inset_0()
  } else {
    layer
      .top(px(viewport.y))
      .left(px(viewport.x))
      .w(px(viewport.width))
      .h(px(viewport.height))
  };
  if occlude {
    layer = layer.occlude();
  }
  layer
    .child(SpotlightCanvas {
      area,
      hole,
      arrow,
      dim,
      accent,
      window_coordinates,
    })
    .child(tooltip)
    .with_animation(
      ("tutorial-spotlight", step as usize),
      Animation::new(SPOTLIGHT_DURATION),
      |el, progress| el.opacity(progress),
    )
    .into_any_element()
}

// The overlay layer is positioned at the safe-area origin, so canvas paints
// need the window-coordinate offset of the canvas bounds relative to it.
fn window_offset(bounds: Bounds<Pixels>, area: Rect) -> (f32, f32) {
  (
    f32::from(bounds.origin.x) - area.x,
    f32::from(bounds.origin.y) - area.y,
  )
}

struct SpotlightCanvas {
  area: Rect,
  hole: Option<Rect>,
  arrow: Option<SpotlightArrow>,
  dim: Hsla,
  accent: Hsla,
  window_coordinates: bool,
}

impl IntoElement for SpotlightCanvas {
  type Element = Self;

  fn into_element(self) -> Self::Element {
    self
  }
}

impl Element for SpotlightCanvas {
  type RequestLayoutState = ();
  type PrepaintState = ();

  fn id(&self) -> Option<ElementId> {
    None
  }

  fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
    None
  }

  fn request_layout(
    &mut self,
    _: Option<&GlobalElementId>,
    _: Option<&InspectorElementId>,
    window: &mut Window,
    cx: &mut gpui::App,
  ) -> (LayoutId, Self::RequestLayoutState) {
    (window.request_layout(Style::default(), [], cx), ())
  }

  fn prepaint(
    &mut self,
    _: Option<&GlobalElementId>,
    _: Option<&InspectorElementId>,
    _: Bounds<Pixels>,
    _: &mut Self::RequestLayoutState,
    _: &mut Window,
    _: &mut gpui::App,
  ) -> Self::PrepaintState {
  }

  fn paint(
    &mut self,
    _: Option<&GlobalElementId>,
    _: Option<&InspectorElementId>,
    bounds: Bounds<Pixels>,
    _: &mut Self::RequestLayoutState,
    _: &mut Self::PrepaintState,
    window: &mut Window,
    _: &mut gpui::App,
  ) {
    let (offset_x, offset_y) = if self.window_coordinates {
      (0.0, 0.0)
    } else {
      window_offset(bounds, self.area)
    };
    let area = self.area;
    let mut paint = |x: f32, y: f32, w: f32, h: f32| {
      if w > 0.0 && h > 0.0 {
        window.paint_quad(fill(
          Bounds {
            origin: point(px(offset_x + x), px(offset_y + y)),
            size: size(px(w), px(h)),
          },
          self.dim,
        ));
      }
    };
    match self.hole {
      Some(hole) => {
        paint(area.x, area.y, area.width, hole.y - area.y);
        paint(
          area.x,
          hole.bottom(),
          area.width,
          area.bottom() - hole.bottom(),
        );
        paint(area.x, hole.y, hole.x - area.x, hole.height);
        paint(
          hole.right(),
          hole.y,
          area.right() - hole.right(),
          hole.height,
        );
        let outline = Bounds {
          origin: point(px(offset_x + hole.x), px(offset_y + hole.y)),
          size: size(px(hole.width), px(hole.height)),
        };
        window.paint_quad(quad(
          outline,
          px(10.0),
          rgba(0x00000000),
          Edges::all(px(2.0)),
          self.accent,
          BorderStyle::Solid,
        ));
      }
      None => paint(area.x, area.y, area.width, area.height),
    }
    if let Some(arrow) = self.arrow {
      let mut path = PathBuilder::fill();
      path.move_to(point(
        px(offset_x + arrow.tip.0),
        px(offset_y + arrow.tip.1),
      ));
      path.line_to(point(
        px(offset_x + arrow.left.0),
        px(offset_y + arrow.left.1),
      ));
      path.line_to(point(
        px(offset_x + arrow.right.0),
        px(offset_y + arrow.right.1),
      ));
      path.close();
      if let Ok(path) = path.build() {
        window.paint_path(path, self.accent);
      }
    }
  }
}

pub fn offer_modal(
  palette: GuiPalette,
  start_button: AnyElement,
  skip_button: AnyElement,
) -> AnyElement {
  div()
    .id("tutorial-offer-overlay")
    .occlude()
    .absolute()
    .inset_0()
    .bg(rgba(with_alpha(palette.background, 0xCC)))
    .flex()
    .items_center()
    .justify_center()
    .px(px(18.0))
    .child(
      div()
        .w_full()
        .max_w(px(360.0))
        .rounded(px(20.0))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgb(palette.accent))
        .p(px(22.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
          div()
            .font_family("Neboshchyt Pixel")
            .text_size(px(22.0))
            .text_color(rgb(palette.accent))
            .child(t!("tutorial.title").to_string()),
        )
        .child(
          div()
            .text_size(px(14.0))
            .text_color(rgb(palette.muted))
            .child(t!("tutorial.offer_body").to_string()),
        )
        .child(
          div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(start_button)
            .child(skip_button),
        ),
    )
    .into_any_element()
}

pub fn completion_modal(palette: GuiPalette, action: AnyElement) -> AnyElement {
  div()
    .id("tutorial-complete-overlay")
    .occlude()
    .absolute()
    .inset_0()
    .bg(rgba(with_alpha(palette.background, 0xCC)))
    .flex()
    .items_center()
    .justify_center()
    .px(px(18.0))
    .child(
      div()
        .w_full()
        .max_w(px(360.0))
        .rounded(px(20.0))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgb(palette.accent))
        .p(px(22.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.0))
        .child(
          div()
            .font_family("Neboshchyt Pixel")
            .text_size(px(24.0))
            .text_center()
            .text_color(rgb(palette.win))
            .child(t!("tutorial.complete_title").to_string()),
        )
        .child(
          div()
            .text_size(px(14.0))
            .text_center()
            .text_color(rgb(palette.muted))
            .child(t!("tutorial.complete_body").to_string()),
        )
        .child(div().w_full().flex().justify_center().child(action)),
    )
    .into_any_element()
}

#[cfg(test)]
mod tests {
  use super::*;

  const VIEWPORT: Rect = Rect {
    x: 0.0,
    y: 24.0,
    width: 320.0,
    height: 656.0,
  };

  #[gpui::test]
  fn desktop_tooltip_uses_window_coordinates_inside_an_inset_layer(cx: &mut gpui::TestAppContext) {
    struct Fixture;

    impl gpui::Render for Fixture {
      fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
          .size_full()
          .p(px(20.0))
          .child(
            div()
              .relative()
              .size_full()
              .child(desktop_spotlight_overlay(
                GuiPalette::new(true),
                TutorialStep::Destroy,
                Rect {
                  x: 20.0,
                  y: 20.0,
                  width: 400.0,
                  height: 460.0,
                },
                Some(Bounds {
                  origin: point(px(32.0), px(420.0)),
                  size: size(px(52.0), px(48.0)),
                }),
                None,
                false,
              )),
          )
      }
    }

    let window = cx.open_window(size(px(440.0), px(500.0)), |_, _| Fixture);
    let mut visual = gpui::VisualTestContext::from_window(*window, cx);
    visual.update(|window, cx| {
      let _ = window.draw(cx);
    });
    let tooltip = visual
      .debug_bounds("tutorial-tooltip")
      .expect("tutorial card");
    assert_eq!(tooltip.left(), px(32.0));
    assert_eq!(tooltip.bottom(), px(420.0 - TOOLTIP_GAP));
  }

  #[test]
  fn tooltip_stays_inside_the_safe_viewport_for_every_edge() {
    for target in [
      Rect {
        x: 0.0,
        y: 24.0,
        width: 320.0,
        height: 120.0,
      },
      Rect {
        x: 4.0,
        y: 600.0,
        width: 80.0,
        height: 52.0,
      },
      Rect {
        x: 236.0,
        y: 600.0,
        width: 80.0,
        height: 52.0,
      },
      Rect {
        x: 120.0,
        y: 300.0,
        width: 80.0,
        height: 52.0,
      },
    ] {
      for height in [TOOLTIP_HEIGHT, TOOLTIP_HEIGHT_COMPACT] {
        let layout = spotlight_layout(Some(target), VIEWPORT, height);
        let tip = layout.tooltip;
        assert!(tip.x >= VIEWPORT.x + TOOLTIP_MARGIN - 0.01);
        assert!(tip.right() <= VIEWPORT.right() - TOOLTIP_MARGIN + 0.01);
        assert!(tip.y >= VIEWPORT.y - 0.01);
        assert!(tip.bottom() <= VIEWPORT.bottom() + 0.01);
        let arrow = layout.arrow.expect("targeted spotlight has an arrow");
        assert!(arrow.tip.0 >= tip.x + 18.0 - 0.01);
        assert!(arrow.tip.0 <= tip.right() - 18.0 + 0.01);
        assert!(matches!(arrow.side, ArrowSide::Above | ArrowSide::Below));
      }
    }
  }

  #[test]
  fn centered_steps_have_no_arrow_and_keep_the_card_visible() {
    let layout = spotlight_layout(None, VIEWPORT, TOOLTIP_HEIGHT);
    assert!(layout.arrow.is_none());
    assert_eq!(layout.tooltip.width, VIEWPORT.width - TOOLTIP_MARGIN * 2.0);
    assert!(layout.tooltip.y >= VIEWPORT.y);
    assert!(layout.tooltip.bottom() <= VIEWPORT.bottom());
  }

  #[test]
  fn spotlight_paints_window_coordinates_under_safe_insets() {
    let area = Rect {
      x: 0.0,
      y: 37.0,
      width: 360.0,
      height: 700.0,
    };
    let bounds = Bounds {
      origin: point(px(area.x), px(area.y)),
      size: size(px(area.width), px(area.height)),
    };
    let (offset_x, offset_y) = window_offset(bounds, area);
    let hole = Rect {
      x: 18.0,
      y: 612.0,
      width: 324.0,
      height: 112.0,
    };
    assert_eq!(offset_x + hole.x, hole.x);
    assert_eq!(offset_y + hole.y, hole.y);
  }
}
