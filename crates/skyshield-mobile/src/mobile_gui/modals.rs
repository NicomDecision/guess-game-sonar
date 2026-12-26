use super::*;
use skyshield_components::controls::button::{ActionButtonStyle, action_button};
use skyshield_components::gui_theme::on_fill_color;

impl MobileSkyShield {
  pub(super) fn render_win_modal(
    &self,
    palette: GuiPalette,
    mission: &skyshield_core::game::mission::MissionState,
    _progress: Option<f32>,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    self.render_result_modal(palette, mission, true, cx)
  }

  pub(super) fn render_loss_modal(
    &self,
    palette: GuiPalette,
    mission: &skyshield_core::game::mission::MissionState,
    _progress: Option<f32>,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    self.render_result_modal(palette, mission, false, cx)
  }

  fn render_result_modal(
    &self,
    palette: GuiPalette,
    mission: &skyshield_core::game::mission::MissionState,
    won: bool,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    let status = if won { palette.win } else { palette.hot };
    let border = rgba(border_strong(palette.accent));
    let button_fill = status;
    let (overlay, retry_id, menu_id) = if won {
      ("win-modal-overlay", "replay", "win-menu")
    } else {
      ("loss-modal-overlay", "loss-replay", "loss-menu")
    };
    let button = |id, label: String| {
      action_button(
        id,
        label,
        ActionButtonStyle::modal(palette).full_width(won).grow(!won),
      )
    };
    let actions = div()
      .w_full()
      .flex()
      .when(won, |el| el.flex_col())
      .when(!won, |el| el.flex_wrap())
      .gap(px(8.0))
      .child(
        button(retry_id, t!("common.play_again").to_string())
          .bg(if won {
            rgb(button_fill)
          } else {
            rgba(accent_soft(button_fill))
          })
          .border_color(rgb(button_fill))
          .text_color(rgb(if won {
            on_fill_color(button_fill)
          } else {
            button_fill
          }))
          .on_click(cx.listener(|this, _, _, cx| this.replay(cx))),
      )
      .child(
        button(menu_id, t!("common.change_difficulty").to_string())
          .border_color(border)
          .text_color(rgb(palette.foreground))
          .hover(|s| s.border_color(rgb(palette.accent)))
          .on_click(cx.listener(|this, _, _, cx| this.show_menu(cx))),
      )
      .into_any_element();
    skyshield_components::screens::result::result_modal(
      palette,
      mission,
      won,
      overlay,
      12.0 + bottom_inset(),
      None,
      actions,
    )
  }

  pub(super) fn render_tutorial_offer_modal(
    &self,
    palette: GuiPalette,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    let start = action_button(
      "tutorial-start-btn",
      t!("tutorial.start").to_string(),
      ActionButtonStyle::modal(palette)
        .full_width(true)
        .border(false)
        .bg(palette.accent)
        .text_color(on_fill_color(palette.accent)),
    )
    .on_click(cx.listener(|this, _, _, cx| this.accept_tutorial(cx)));
    let skip = action_button(
      "tutorial-skip-btn",
      t!("tutorial.skip").to_string(),
      ActionButtonStyle::modal(palette)
        .full_width(true)
        .hover_border(palette.accent),
    )
    .on_click(cx.listener(|this, _, _, cx| this.skip_tutorial(cx)));
    skyshield_components::tutorial::offer_modal(
      palette,
      start.into_any_element(),
      skip.into_any_element(),
    )
  }

  pub(super) fn render_tutorial_completion_modal(
    &self,
    palette: GuiPalette,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    let action = action_button(
      "tutorial-home-btn",
      t!("tutorial.return_home").to_string(),
      ActionButtonStyle::modal(palette)
        .full_width(true)
        .border(false)
        .bg(palette.accent)
        .text_color(on_fill_color(palette.accent)),
    )
    .on_click(cx.listener(|this, _, _, cx| this.finish_tutorial(cx)));
    skyshield_components::tutorial::completion_modal(palette, action.into_any_element())
  }

  pub(super) fn render_tutorial_overlay(
    &self,
    palette: GuiPalette,
    step: TutorialStep,
    viewport: (f32, f32),
    safe_top: f32,
    safe_bottom: f32,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    let action = (!step.is_practical()).then(|| {
      action_button(
        "tutorial-next-btn",
        t!("tutorial.next").to_string(),
        ActionButtonStyle::modal(palette)
          .full_width(true)
          .border(false)
          .bg(palette.accent)
          .text_color(on_fill_color(palette.accent)),
      )
      .on_click(cx.listener(|this, _, _, cx| {
        this.app.tutorial_next(Instant::now());
        cx.notify();
      }))
      .into_any_element()
    });
    skyshield_components::tutorial::spotlight_overlay(
      palette,
      step,
      skyshield_components::tutorial::SafeViewport {
        width: viewport.0,
        height: viewport.1,
        safe_top,
        safe_bottom,
      },
      self.tutorial_target_bounds(),
      action,
      !step.is_practical(),
    )
  }

  pub(super) fn tutorial_target_bounds(&self) -> Option<Bounds<Pixels>> {
    match self.app.tutorial_step()? {
      TutorialStep::Objective | TutorialStep::Completed => None,
      TutorialStep::Radar => *self.radar_bounds.borrow(),
      TutorialStep::Attempts => *self.attempt_bounds.borrow(),
      TutorialStep::Countdown => *self.countdown_bounds.borrow(),
      TutorialStep::Range => *self.numberline_bounds.borrow(),
      TutorialStep::Options | TutorialStep::Mechanic => *self.candidates_bounds.borrow(),
      TutorialStep::Destroy => {
        let secret = self.app.mission()?.round().secret;
        let index = self
          .candidate_numbers
          .borrow()
          .iter()
          .position(|number| *number == secret)?;
        self.candidate_bounds.borrow().get(index).copied()
      }
    }
  }

  pub(super) fn render_stats_reset_modal(
    &self,
    palette: GuiPalette,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    let button = |id, label: String| action_button(id, label, ActionButtonStyle::compact(palette));

    div()
      .id("stats-reset-overlay")
      .occlude()
      .absolute()
      .top_0()
      .right_0()
      .bottom_0()
      .left_0()
      .bg(rgba(with_alpha(palette.background, 0xCC)))
      .flex()
      .items_center()
      .justify_center()
      .px(px(16.0))
      .child(
        div()
          .w_full()
          .max_w(px(340.0))
          .rounded(px(16.0))
          .bg(rgb(palette.surface))
          .border_1()
          .border_color(rgba(border_strong(palette.accent)))
          .p(px(16.0))
          .flex()
          .flex_col()
          .gap(px(10.0))
          .text_color(rgb(palette.foreground))
          .child(
            div()
              .font_weight(FontWeight::BOLD)
              .child(t!("stats.reset_title").to_string()),
          )
          .child(
            div()
              .flex()
              .flex_wrap()
              .justify_end()
              .gap(px(8.0))
              .child(
                button("stats-reset-cancel", t!("common.cancel").to_string()).on_click(
                  cx.listener(|this, _, _, cx| {
                    this.confirm_stats_reset = false;
                    cx.notify();
                  }),
                ),
              )
              .child(
                button("stats-reset-confirm", t!("stats.reset_confirm").to_string())
                  .border_color(rgb(palette.hot))
                  .text_color(rgb(palette.hot))
                  .on_click(cx.listener(|this, _, _, cx| {
                    this.app.reset_stats();
                    this.confirm_stats_reset = false;
                    cx.notify();
                  })),
              ),
          ),
      )
      .into_any_element()
  }
}

#[cfg(all(test, feature = "test-support"))]
use skyshield_components::screens::result::result_rating;

#[cfg(all(test, feature = "test-support"))]
#[gpui::test]
fn large_ratings_wrap_and_scroll_on_narrow_screens(cx: &mut gpui::TestAppContext) {
  use gpui::{ScrollHandle, VisualTestContext, size};
  use skyshield_core::game::mission::{MissionLimits, MissionState};

  struct RatingView(MissionState, ScrollHandle);

  impl Render for RatingView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
      result_rating(&self.0).track_scroll(&self.1)
    }
  }

  for (target_count, scrolls) in [(5, false), (48, true)] {
    let config = MissionConfig {
      target_count,
      ..MissionConfig::preset(Level::Extreme)
    };
    let mission = MissionState::new(config, MissionLimits::bundled()).unwrap();
    let scroll = ScrollHandle::new();
    let window = cx.open_window(size(px(248.), px(200.)), |_, _| {
      RatingView(mission, scroll.clone())
    });
    VisualTestContext::from_window(*window, cx).update(|window, cx| {
      let _ = window.draw(cx);
    });
    assert_eq!(scroll.max_offset().x, px(0.));
    assert_eq!(scroll.max_offset().y > px(0.), scrolls);
  }
}
