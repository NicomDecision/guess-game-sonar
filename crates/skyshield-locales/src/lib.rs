rust_i18n::i18n!("locales", fallback = "en");

use serde::{Deserialize, Serialize};
use std::borrow::Cow;

/// Owned `Backend` view so downstream crates can do `i18n!(backend = ...)`.
pub struct SharedBackend(&'static dyn rust_i18n::Backend);

impl rust_i18n::Backend for SharedBackend {
  fn available_locales(&self) -> Vec<Cow<'_, str>> {
    self.0.available_locales()
  }

  fn translate(&self, locale: &str, key: &str) -> Option<Cow<'_, str>> {
    self.0.translate(locale, key)
  }

  fn messages_for_locale(&self, locale: &str) -> Option<Vec<(Cow<'_, str>, Cow<'_, str>)>> {
    self.0.messages_for_locale(locale)
  }
}

pub fn shared_backend() -> SharedBackend {
  SharedBackend(_rust_i18n_backend())
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
  #[default]
  En,
  Uk,
  Fr,
  Es,
  Pl,
}

impl Lang {
  pub const ALL: [Lang; 5] = [Lang::En, Lang::Uk, Lang::Fr, Lang::Es, Lang::Pl];

  pub fn code(self) -> &'static str {
    match self {
      Lang::En => "en",
      Lang::Uk => "uk",
      Lang::Fr => "fr",
      Lang::Es => "es",
      Lang::Pl => "pl",
    }
  }

  // Match the primary subtag; everything unknown falls back to English.
  pub fn from_code(code: &str) -> Self {
    let primary = code
      .split(['-', '_'])
      .next()
      .unwrap_or("")
      .to_ascii_lowercase();
    match primary.as_str() {
      "uk" => Lang::Uk,
      "fr" => Lang::Fr,
      "es" => Lang::Es,
      "pl" => Lang::Pl,
      _ => Lang::En,
    }
  }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub fn language_option_icon(language: Option<Lang>) -> &'static str {
  match language {
    None => "🌐",
    Some(Lang::En) => "🇬🇧",
    Some(Lang::Uk) => "🇺🇦",
    Some(Lang::Fr) => "🇫🇷",
    Some(Lang::Es) => "🇪🇸",
    Some(Lang::Pl) => "🇵🇱",
  }
}

pub fn language_option_label(language: Option<Lang>) -> String {
  let key = match language {
    None => "settings.follow_system",
    Some(Lang::En) => "settings.english",
    Some(Lang::Uk) => "settings.ukrainian",
    Some(Lang::Fr) => "settings.french",
    Some(Lang::Es) => "settings.spanish",
    Some(Lang::Pl) => "settings.polish",
  };
  rust_i18n::t!(key).to_string()
}

pub fn app_name() -> String {
  rust_i18n::t!("menu.brand").to_string()
}

pub fn system_lang() -> Lang {
  sys_locale::get_locale()
    .map(|code| Lang::from_code(&code))
    .unwrap_or(Lang::En)
}

pub fn resolve(override_lang: Option<Lang>) -> Lang {
  override_lang.unwrap_or_else(system_lang)
}

pub fn apply(override_lang: Option<Lang>) -> Lang {
  let lang = resolve(override_lang);
  rust_i18n::set_locale(lang.code());
  lang
}

#[cfg(test)]
mod tests {
  use super::*;

  fn keys_from(source: &str) -> std::collections::BTreeSet<String> {
    source
      .lines()
      .filter_map(|line| {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("_version") {
          return None;
        }
        line.split_once(':').map(|(key, _)| key.trim().to_string())
      })
      .collect()
  }

  #[test]
  fn locale_codes_resolve_with_english_fallback() {
    assert_eq!(Lang::from_code("uk"), Lang::Uk);
    assert_eq!(Lang::from_code("uk-UA"), Lang::Uk);
    assert_eq!(Lang::from_code("uk_UA"), Lang::Uk);
    assert_eq!(Lang::from_code("fr"), Lang::Fr);
    assert_eq!(Lang::from_code("fr-CA"), Lang::Fr);
    assert_eq!(Lang::from_code("es"), Lang::Es);
    assert_eq!(Lang::from_code("es-419"), Lang::Es);
    assert_eq!(Lang::from_code("pl-PL"), Lang::Pl);
    assert_eq!(Lang::from_code("pl_PL"), Lang::Pl);
    assert_eq!(Lang::from_code("en-US"), Lang::En);
    assert_eq!(Lang::from_code("de"), Lang::En);
    assert_eq!(Lang::from_code(""), Lang::En);
  }

  #[test]
  fn explicit_override_wins() {
    assert_eq!(resolve(Some(Lang::En)), Lang::En);
    assert_eq!(resolve(Some(Lang::Uk)), Lang::Uk);
    assert_eq!(resolve(Some(Lang::Fr)), Lang::Fr);
    assert_eq!(resolve(Some(Lang::Es)), Lang::Es);
  }

  #[test]
  fn polish_can_be_saved_and_has_its_own_wordmark() {
    assert_eq!(serde_json::to_string(&Lang::Pl).unwrap(), "\"pl\"");
    assert_eq!(serde_json::from_str::<Lang>("\"pl\"").unwrap(), Lang::Pl);
    assert_eq!(rust_i18n::t!("menu.brand", locale = "pl"), "TARCZA NIEBA");
  }

  #[test]
  fn tutorial_settings_button_resolves_to_localized_text() {
    assert_eq!(
      rust_i18n::t!("settings.start_tutorial", locale = "en"),
      "START TUTORIAL"
    );
    assert_eq!(
      rust_i18n::t!("settings.start_tutorial", locale = "uk"),
      "ПОЧАТИ НАВЧАННЯ"
    );
  }

  #[test]
  fn every_locale_has_the_same_keys() {
    let en_keys = keys_from(include_str!(concat!(
      env!("CARGO_MANIFEST_DIR"),
      "/locales/en.yml"
    )));
    assert!(!en_keys.is_empty(), "en.yml has no keys");
    for (name, source) in [
      (
        "uk",
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/uk.yml")),
      ),
      (
        "fr",
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/fr.yml")),
      ),
      (
        "es",
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/es.yml")),
      ),
      (
        "pl",
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/locales/pl.yml")),
      ),
    ] {
      assert_eq!(
        en_keys,
        keys_from(source),
        "en.yml and {name}.yml have diverged"
      );
    }
  }
}
