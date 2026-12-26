use crate::gui_theme::GuiPalette;
use gpui::{FontWeight, InteractiveElement, ParentElement, Styled, div, px, relative, rgb};
use gpui_kit::{
  Image, ImageFormat, ImageSource, ObjectFit, RenderImage, StyledImage, SvgRenderer, img,
};
use rust_i18n::t;
use skyshield_core::achievements::{AchievementId, Achievements};
use std::sync::{Arc, OnceLock};

fn label(id: AchievementId, field: &str) -> String {
  let key = format!("achievements.{}.{}", id.id(), field);
  t!(&key).to_string()
}

pub fn grid(achievements: &Achievements, palette: GuiPalette) -> gpui::Div {
  let mut grid = div().flex().flex_col().gap(px(8.0));
  for row in AchievementId::ALL.chunks(2) {
    let mut line = div().flex().gap(px(8.0));
    for &id in row {
      let unlocked = achievements.is_unlocked(id);
      let secret = id.is_secret() && !unlocked;
      let title = if secret {
        t!("achievements.secret.name").to_string()
      } else {
        label(id, "name")
      };
      let description = if secret {
        t!("achievements.secret.description").to_string()
      } else {
        label(id, "description")
      };
      line = line.child(
        div()
          .debug_selector(move || format!("achievement-cell-{}", id.id()))
          .flex_1()
          .min_w(px(0.0))
          .flex()
          .items_center()
          .gap(px(8.0))
          .text_color(rgb(palette.foreground))
          .child(
            div()
              .debug_selector(move || format!("achievement-icon-{}", id.id()))
              .w(relative(0.4))
              .max_w(px(72.0))
              .aspect_ratio(1.0)
              .flex_shrink_0()
              .children(
                icon(if secret { None } else { Some(id) }, !unlocked)
                  .map(|image| image.size_full()),
              ),
          )
          .child(
            div()
              .debug_selector(move || format!("achievement-text-{}", id.id()))
              .flex_1()
              .min_w(px(0.0))
              .flex()
              .flex_col()
              .gap(px(4.0))
              .child(
                div()
                  .text_sm()
                  .font_weight(FontWeight::SEMIBOLD)
                  .child(title),
              )
              .child(div().text_xs().child(description)),
          ),
      );
    }
    if row.len() < 2 {
      line = line.child(div().flex_1().min_w(px(0.0)));
    }
    grid = grid.child(line);
  }
  grid
}

pub fn toast(id: AchievementId, palette: GuiPalette) -> gpui::Div {
  let name = label(id, "name");
  div()
    .flex()
    .items_center()
    .gap(px(10.0))
    .p(px(12.0))
    .rounded(px(14.0))
    .border_1()
    .border_color(rgb(palette.accent))
    .bg(rgb(palette.surface_elevated))
    .text_color(rgb(palette.foreground))
    .children(icon(Some(id), false).map(|image| image.size(px(32.0))))
    .child(
      div()
        .min_w(px(0.0))
        .text_sm()
        .child(t!("achievements.toast", name = name).to_string()),
    )
}

fn icon(id: Option<AchievementId>, mono: bool) -> Option<gpui::Img> {
  static ICONS: [[OnceLock<Option<Arc<RenderImage>>>; 12]; 2] =
    [const { [const { OnceLock::new() }; 12] }; 2];
  let index = id
    .and_then(|id| AchievementId::ALL.iter().position(|&item| item == id))
    .unwrap_or(11);
  let image = ICONS[usize::from(mono)][index].get_or_init(|| {
    macro_rules! asset {
      ($name:literal) => {{
        if mono {
          include_bytes!(concat!(
            "../assets/neboshchyt/achievements/",
            $name,
            "_mono.png"
          ))
          .as_slice()
        } else {
          include_bytes!(concat!("../assets/neboshchyt/achievements/", $name, ".png")).as_slice()
        }
      }};
    }
    let bytes = match id {
      Some(AchievementId::FirstContact) => asset!("first_contact"),
      Some(AchievementId::MissionsCompleted5) => asset!("missions_completed_5"),
      Some(AchievementId::FirstVictory) => asset!("first_victory"),
      Some(AchievementId::TargetsDestroyed10) => asset!("targets_destroyed_10"),
      Some(AchievementId::TargetsDestroyed100) => asset!("targets_destroyed_100"),
      Some(AchievementId::FlawlessVictory) => asset!("flawless_victory"),
      Some(AchievementId::VictoryStreak10) => asset!("victory_streak_10"),
      Some(AchievementId::Victories100) => asset!("victories_100"),
      Some(AchievementId::LastAttemptVictory) => asset!("last_attempt_victory"),
      Some(AchievementId::FirstAttemptTarget) => asset!("first_attempt_target"),
      Some(AchievementId::GameLaunched100) => asset!("game_launched_100"),
      None => asset!("secret"),
    };
    Image::from_bytes(ImageFormat::Png, bytes.to_vec())
      .to_image_data(SvgRenderer::new(Arc::new(())))
      .ok()
  });
  image.as_ref().map(|image| {
    img(ImageSource::Render(image.clone()))
      .object_fit(ObjectFit::Contain)
      .flex_shrink_0()
  })
}

#[cfg(test)]
mod tests {
  use super::*;
  use gpui::{Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, size};
  use skyshield_core::game::mission::MissionStats;

  struct Fixture(Achievements);

  impl Render for Fixture {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
      grid(&self.0, GuiPalette::new(false))
    }
  }

  #[gpui::test]
  fn achievement_grid_scales_and_centers_icons_in_two_equal_columns(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for width in [240.0, 320.0, 430.0] {
      let window = cx.open_window(size(px(width), px(1000.0)), |_, _| {
        Fixture(Achievements::new(None, &MissionStats::default()))
      });
      let mut visual = VisualTestContext::from_window(*window, cx);
      visual.update(|window, cx| {
        let _ = window.draw(cx);
      });
      let first = visual
        .debug_bounds("achievement-cell-first_contact")
        .unwrap();
      let second = visual
        .debug_bounds("achievement-cell-missions_completed_5")
        .unwrap();
      let icon = visual
        .debug_bounds("achievement-icon-first_contact")
        .unwrap();
      let text = visual
        .debug_bounds("achievement-text-first_contact")
        .unwrap();
      assert!(first.size.width - second.size.width < px(0.1));
      assert!(second.size.width - first.size.width < px(0.1));
      assert!(second.right() <= px(width + 0.1));
      assert!(
        icon.size.width - icon.size.height <= px(1.0),
        "icon: {icon:?}"
      );
      assert!(icon.size.height - icon.size.width <= px(1.0));
      assert!(icon.size.width > px(32.0) && icon.size.width <= px(72.0));
      assert!(icon.right() <= text.left() && text.right() <= first.right());
      assert!(icon.center().y - text.center().y <= px(1.0));
      assert!(text.center().y - icon.center().y <= px(1.0));
    }
  }

  #[test]
  fn every_achievement_has_a_colored_and_locked_icon() {
    for id in super::AchievementId::ALL {
      assert!(super::icon(Some(id), false).is_some());
      assert!(super::icon(Some(id), true).is_some());
    }
    assert!(super::icon(None, true).is_some());
  }
}
