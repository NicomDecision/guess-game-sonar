use gpui_kit::prelude::FluentBuilder;

use super::gui_theme::on_fill_color;
use super::*;
use skyshield_components::controls::button::{ActionButtonStyle, action_button};

impl SkyShieldApp {
  pub(super) fn render_win_modal(
    &self,
    palette: GuiPalette,
    mission: &skyshield_core::game::mission::MissionState,
    _progress: Option<f32>,
    cx: &mut Context<Self>,
  ) -> AnyElement {
    self.render_result_modal(palette, mission, true, cx)
  }

  pub(super) fn render_loss_modal(
    &self,
    palette: GuiPalette,
    mission: &skyshield_core::game::mission::MissionState,
    _progress: Option<f32>,
    cx: &mut Context<Self>,
  ) -> AnyElement {
    self.render_result_modal(palette, mission, false, cx)
  }

  fn render_result_modal(
    &self,
    palette: GuiPalette,
    mission: &skyshield_core::game::mission::MissionState,
    won: bool,
    cx: &mut Context<Self>,
  ) -> AnyElement {
    let status = if won { palette.win } else { palette.hot };
    let border = rgba(border_strong(palette.accent));
    let button_fill = status;
    let (overlay, retry_id, menu_id) = if won {
      ("win-modal-overlay", "play-again-btn", "win-menu-btn")
    } else {
      ("loss-modal-overlay", "loss-again-btn", "loss-menu-btn")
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
          .border_color(rgb(if self.win_selected == 0 {
            palette.foreground
          } else {
            button_fill
          }))
          .text_color(rgb(if won {
            on_fill_color(button_fill)
          } else {
            button_fill
          }))
          .on_click(cx.listener(|this, _, window, cx| this.replay(window, cx))),
      )
      .child(
        button(menu_id, t!("common.change_difficulty").to_string())
          .border_color(if self.win_selected == 1 {
            rgb(palette.accent)
          } else {
            border
          })
          .text_color(rgb(palette.foreground))
          .hover(|s| s.border_color(rgb(palette.accent)))
          .on_click(cx.listener(|this, _, window, cx| this.show_menu(window, cx))),
      )
      .into_any_element();
    skyshield_components::screens::result::result_modal(
      palette,
      mission,
      won,
      overlay,
      12.0,
      Some(mission_assets::clock(
        mission.elapsed(Instant::now()),
        palette,
      )),
      actions,
    )
  }

  pub(super) fn render_tutorial_offer_modal(
    &self,
    palette: GuiPalette,
    cx: &mut Context<Self>,
  ) -> AnyElement {
    let start = action_button(
      "tutorial-start-btn",
      t!("tutorial.start").to_string(),
      ActionButtonStyle::modal(palette)
        .full_width(true)
        .border(false)
        .bg(palette.accent)
        .text_color(on_fill_color(palette.accent)),
    )
    .on_click(cx.listener(|this, _, window, cx| this.accept_tutorial(window, cx)));
    let skip = action_button(
      "tutorial-skip-btn",
      t!("tutorial.skip").to_string(),
      ActionButtonStyle::modal(palette)
        .full_width(true)
        .hover_border(palette.accent),
    )
    .on_click(cx.listener(|this, _, window, cx| this.skip_tutorial(window, cx)));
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
  ) -> AnyElement {
    let action = action_button(
      "tutorial-home-btn",
      t!("tutorial.return_home").to_string(),
      ActionButtonStyle::modal(palette)
        .full_width(true)
        .border(false)
        .bg(palette.accent)
        .text_color(on_fill_color(palette.accent)),
    )
    .on_click(cx.listener(|this, _, window, cx| this.finish_tutorial(window, cx)));
    skyshield_components::tutorial::completion_modal(palette, action.into_any_element())
  }

  pub(super) fn render_tutorial_overlay(
    &self,
    palette: GuiPalette,
    step: TutorialStep,
    window: &Window,
    cx: &mut Context<Self>,
  ) -> AnyElement {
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
      .on_click(cx.listener(|this, _, window, cx| {
        this.app.tutorial_next(Instant::now());
        window.focus(&this.focus_handle, cx);
        cx.notify();
      }))
      .into_any_element()
    });
    let size = window.viewport_size();
    let frame = gpui_kit::component::window_paddings(window);
    skyshield_components::tutorial::desktop_spotlight_overlay(
      palette,
      step,
      skyshield_components::tutorial::Rect {
        x: f32::from(frame.left),
        y: f32::from(frame.top),
        width: f32::from((size.width - frame.left - frame.right).max(px(1.0))),
        height: f32::from((size.height - frame.top - frame.bottom).max(px(1.0))),
      },
      self.tutorial_target_bounds(),
      action,
      !step.is_practical(),
    )
  }

  fn tutorial_target_bounds(&self) -> Option<Bounds<Pixels>> {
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

  pub(super) fn render_quit_modal(
    &self,
    palette: GuiPalette,
    cx: &mut Context<Self>,
  ) -> AnyElement {
    div()
      .id("quit-modal-overlay")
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
      .px(px(20.0))
      .child(
        div()
          .w_full()
          .max_w(px(340.0))
          .rounded(px(20.0))
          .bg(rgb(palette.surface))
          .border_1()
          .border_color(rgba(border_strong(palette.accent)))
          .p(px(22.0))
          .flex()
          .flex_col()
          .gap(px(10.0))
          .child(
            div()
              .text_base()
              .font_weight(FontWeight::EXTRA_BOLD)
              .text_color(rgb(palette.foreground))
              .child(t!("quit.title").to_string()),
          )
          .child(
            div()
              .text_sm()
              .text_color(rgb(palette.muted))
              .mb(px(6.0))
              .child(t!("quit.body").to_string()),
          )
          .child(
            div()
              .w_full()
              .grid()
              .grid_cols(2)
              .gap(px(10.0))
              .child(
                action_button(
                  "quit-cancel-btn",
                  t!("common.cancel").to_string(),
                  ActionButtonStyle::dialog(palette).hover_border(palette.accent),
                )
                .on_click(cx.listener(|this, _, window, cx| {
                  this.confirm_quit = false;
                  window.focus(&this.focus_handle, cx);
                  cx.notify();
                })),
              )
              .child(
                action_button(
                  "quit-confirm-btn",
                  t!("common.quit").to_string(),
                  ActionButtonStyle::dialog(palette)
                    .border(false)
                    .bg(palette.hot)
                    .text_color(on_fill_color(palette.hot)),
                )
                .on_click(cx.listener(|_, _, _, cx| cx.quit())),
              ),
          ),
      )
      .into_any_element()
  }

  pub(super) fn render_stats_reset_modal(
    &self,
    palette: GuiPalette,
    cx: &mut Context<Self>,
  ) -> AnyElement {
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
