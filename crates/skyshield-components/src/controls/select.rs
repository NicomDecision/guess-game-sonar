use crate::gui_theme::{GuiPalette, border_subtle};
use gpui::{
  AnyElement, App, Entity, Image, ImageFormat, ImageSource, IntoElement, ObjectFit, ParentElement,
  RenderImage, SharedString, Styled, StyledImage, SvgRenderer, Window, div, img, px, rgb, rgba,
};
use gpui_kit::component::select::{Select, SelectDelegate, SelectItem, SelectState};
use gpui_kit::component::{FocusableExt as _, Icon, Sizable as _, Size};
use skyshield_locales::{Lang, language_option_label};
use std::sync::{Arc, OnceLock};

#[derive(Clone)]
pub struct SelectOption<T> {
  value: T,
  title: SharedString,
}

impl<T> SelectOption<T> {
  pub fn new(value: T, title: impl Into<SharedString>) -> Self {
    Self {
      value,
      title: title.into(),
    }
  }
}

impl<T: Clone + PartialEq> SelectItem for SelectOption<T> {
  type Value = T;

  fn value(&self) -> &Self::Value {
    &self.value
  }

  fn title(&self) -> SharedString {
    self.title.clone()
  }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LanguageIconStyle {
  Native,
  Raster,
}

#[derive(Clone)]
pub struct LanguageOption {
  language: Option<Lang>,
  style: LanguageIconStyle,
}

impl LanguageOption {
  pub fn new(language: Option<Lang>, style: LanguageIconStyle) -> Self {
    Self { language, style }
  }

  pub fn language(&self) -> Option<Lang> {
    self.language
  }

  fn label(&self) -> AnyElement {
    let icon: AnyElement = match self.style {
      LanguageIconStyle::Native => {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
          div()
            .child(skyshield_locales::language_option_icon(self.language))
            .into_any_element()
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
          div()
            .child(language_icon_image(self.language))
            .into_any_element()
        }
      }
      LanguageIconStyle::Raster => div()
        .child(language_icon_image(self.language))
        .into_any_element(),
    };
    div()
      .flex()
      .items_center()
      .gap(px(6.0))
      .text_sm()
      .child(
        div()
          .flex_none()
          .w(px(24.0))
          .flex()
          .justify_center()
          .child(icon),
      )
      .child(div().min_w(px(0.0)).truncate().child(self.title()))
      .into_any_element()
  }
}

impl SelectItem for LanguageOption {
  type Value = Option<Lang>;

  fn value(&self) -> &Self::Value {
    &self.language
  }

  fn title(&self) -> SharedString {
    language_option_label(self.language).into()
  }

  fn display_title(&self) -> Option<AnyElement> {
    Some(self.label())
  }

  fn render(&self, _: &mut Window, _: &mut App) -> impl IntoElement {
    self.label()
  }
}

pub fn language_options(style: LanguageIconStyle) -> Vec<LanguageOption> {
  std::iter::once(None)
    .chain(Lang::ALL.map(Some))
    .map(|language| LanguageOption::new(language, style))
    .collect()
}

fn language_icon_image(language: Option<Lang>) -> impl IntoElement {
  img(ImageSource::Render(raster_language_icon(language)))
    .object_fit(ObjectFit::Contain)
    .size(px(20.0))
}

fn raster_language_icon(language: Option<Lang>) -> Arc<RenderImage> {
  // Mobile font stacks don't consistently render flag emoji or the globe.
  static ICONS: [OnceLock<Arc<RenderImage>>; Lang::ALL.len() + 1] =
    [const { OnceLock::new() }; Lang::ALL.len() + 1];
  let (index, shapes) = match language {
    None => (
      0,
      r##"<g fill="none" stroke="#3182CE" stroke-width="1.5"><circle cx="12" cy="12" r="9"/><ellipse cx="12" cy="12" rx="4" ry="9"/><path d="M3 12h18"/></g>"##,
    ),
    Some(Lang::En) => (
      1,
      r##"<clipPath id="flag"><path d="M0 4h24v16H0z"/></clipPath><g clip-path="url(#flag)"><path fill="#21468B" d="M0 4h24v16H0z"/><path stroke="white" stroke-width="3.4" d="m0 4 24 16m0-16L0 20"/><path stroke="#CE1126" stroke-width="1.2" d="m0 4 24 16m0-16L0 20"/><path stroke="white" stroke-width="6" d="M0 12h24M12 4v16"/><path stroke="#CE1126" stroke-width="3.5" d="M0 12h24M12 4v16"/></g>"##,
    ),
    Some(Lang::Uk) => (
      2,
      r##"<path fill="#0057B7" d="M0 4h24v8H0z"/><path fill="#FFD700" d="M0 12h24v8H0z"/>"##,
    ),
    Some(Lang::Fr) => (
      3,
      r##"<path fill="#002395" d="M0 4h8v16H0z"/><path fill="white" d="M8 4h8v16H8z"/><path fill="#ED2939" d="M16 4h8v16h-8z"/>"##,
    ),
    Some(Lang::Es) => (
      4,
      r##"<path fill="#AA151B" d="M0 4h24v16H0z"/><path fill="#F1BF00" d="M0 8h24v8H0z"/>"##,
    ),
    Some(Lang::Pl) => (
      5,
      r##"<path fill="white" d="M0 4h24v8H0z"/><path fill="#DC143C" d="M0 12h24v8H0z"/>"##,
    ),
  };
  ICONS[index]
    .get_or_init(|| {
      let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 24 24">{shapes}</svg>"#,
      );
      Image::from_bytes(ImageFormat::Svg, svg.into_bytes())
        .to_image_data(SvgRenderer::new(Arc::new(())))
        .expect("language icon must rasterize")
    })
    .clone()
}

pub struct SelectStyle {
  palette: GuiPalette,
  size: Size,
  height: f32,
  icon: Option<Icon>,
  disabled: bool,
}

impl SelectStyle {
  pub fn new(palette: GuiPalette, height: f32) -> Self {
    Self {
      palette,
      size: Size::Medium,
      height,
      icon: None,
      disabled: false,
    }
  }

  pub fn size(mut self, size: Size) -> Self {
    self.size = size;
    self
  }

  pub fn icon(mut self, icon: Icon) -> Self {
    self.icon = Some(icon);
    self
  }

  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }
}

pub fn select<D>(
  state: &Entity<SelectState<D>>,
  id: impl Into<gpui::ElementId>,
  accessibility_label: impl Into<SharedString>,
  style: SelectStyle,
) -> Select<D>
where
  D: SelectDelegate,
  D::Item: SelectItem,
{
  let mut control = Select::new(state)
    .id(id)
    .accessibility_label(accessibility_label)
    .with_size(style.size)
    .focus_ring(false)
    .disabled(style.disabled)
    .h(px(style.height))
    .text_sm()
    .rounded(px(8.0))
    .text_color(rgb(style.palette.foreground))
    .bg(rgb(style.palette.surface))
    .border_color(rgba(border_subtle(style.palette.muted)));
  if let Some(icon) = style.icon {
    control = control.icon(icon);
  }
  control
}

#[cfg(test)]
mod tests {
  use super::raster_language_icon;
  use skyshield_locales::Lang;

  #[test]
  fn every_language_icon_rasterizes_to_visible_pixels() {
    for language in std::iter::once(None).chain(Lang::ALL.map(Some)) {
      let icon = raster_language_icon(language);
      let pixels = icon.as_bytes(0).expect("icon frame");
      assert!(pixels.as_chunks::<4>().0.iter().any(|pixel| pixel[3] != 0));
    }
  }
}
