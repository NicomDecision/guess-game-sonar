use super::*;

impl MobileSkyShield {
  pub(super) fn render_screen(
    &self,
    screen: &Screen,
    available: (f32, f32),
    palette: GuiPalette,
    cx: &mut Context<Self>,
    fade: ScreenFade,
  ) -> gpui::AnyElement {
    let reduced_motion = cx.reduce_motion() || self.app.settings.reduced_motion;
    match screen {
      Screen::Splash => mission_assets::splash(
        palette,
        self
          .splash_frame
          .filter(|_| !reduced_motion)
          .map(|frame| frame.elapsed()),
        bottom_inset(),
        self.app.transition.is_some(),
        reduced_motion,
      ),
      Screen::Menu { .. } => self.render_menu(palette, available.1, cx, fade),
      Screen::Playing => self.render_playing(available, palette, cx, fade),
      Screen::Stats => self.render_stats(palette, cx),
      Screen::CustomSetup(config) => self.render_custom_setup(palette, *config, cx),
      Screen::Settings => self.render_settings(palette, cx),
    }
  }

  pub(super) fn render_transition(
    &self,
    trans: &Transition,
    available: (f32, f32),
    palette: GuiPalette,
    cx: &mut Context<Self>,
  ) -> gpui::AnyElement {
    if trans.is_morph(&self.app.screen) {
      let to_game = matches!(trans.target, Screen::Playing);
      let logo = mission_assets::menu_logo_slot(available.0);
      let (game_cx, game_cy, game_size) = self.playing_radar_slot(available);
      let game = (game_cx, game_cy, game_size * 0.5);
      let (from, to) = if to_game { (logo, game) } else { (game, logo) };
      let sweep_angle = (-std::f32::consts::FRAC_PI_4
        + trans.started.elapsed().as_secs_f32() * 1.5)
        % std::f32::consts::TAU;
      let radar = mission_assets::radar_morph(palette, from, to, to_game, sweep_angle);
      let source = self.render_screen(&self.app.screen, available, palette, cx, ScreenFade::Out);
      let destination = self.render_screen(&trans.target, available, palette, cx, ScreenFade::In);
      return div()
        .relative()
        .flex_1()
        .min_h_0()
        .w_full()
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(radar)
        .child(source)
        .child(
          div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .flex_col()
            .child(destination),
        )
        .into_any_element();
    }
    let splash = matches!(self.app.screen, Screen::Splash);
    let panel = trans.panel_motion(&self.app.screen);
    let layer = |screen: &Screen, incoming: bool, cx: &mut Context<Self>| {
      let own_fade =
        !splash && panel.is_none() && matches!(screen, Screen::Menu { .. } | Screen::Playing);
      let fade = if own_fade {
        if incoming {
          ScreenFade::In
        } else {
          ScreenFade::Out
        }
      } else {
        ScreenFade::None
      };
      let content = div()
        .size_full()
        .flex()
        .flex_col()
        .child(self.render_screen(screen, available, palette, cx, fade));
      if splash {
        let progress = trans.splash_flight();
        content
          .opacity(if incoming { 1.0 } else { 1.0 - progress })
          .into_any_element()
      } else if let Some((direction, progress)) = panel {
        let travel = direction * 14.0;
        let (offset, opacity) = if incoming {
          (travel * (1.0 - progress), progress)
        } else {
          (-travel * progress, 1.0 - progress)
        };
        content
          .relative()
          .top(px(offset))
          .opacity(opacity)
          .into_any_element()
      } else if own_fade {
        content.into_any_element()
      } else if incoming {
        content
          .with_animation("trans-fade-in", content_in_anim(), |el, d| el.opacity(d))
          .into_any_element()
      } else {
        content
          .with_animation("trans-fade-out", content_out_anim(), |el, d| {
            el.opacity(1.0 - d)
          })
          .into_any_element()
      }
    };
    div()
      .relative()
      .flex_1()
      .min_h_0()
      .w_full()
      .overflow_hidden()
      .child(layer(&self.app.screen, false, cx))
      .child(
        div()
          .absolute()
          .top_0()
          .left_0()
          .size_full()
          .child(layer(&trans.target, true, cx)),
      )
      .children(
        (splash && !trans.is_finished(&self.app.screen))
          .then(|| mission_assets::flying_brand(palette, trans.splash_flight())),
      )
      .into_any_element()
  }
}
