use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::i18n::Lang;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemePref {
  // Persisted ids stay "dark"/"light" for existing settings files.
  #[serde(rename = "dark")]
  Abyss,
  #[serde(rename = "light")]
  Arctic,
  #[serde(rename = "magma")]
  Magma,
  #[serde(rename = "solstice")]
  Solstice,
  #[serde(rename = "voltaic")]
  Voltaic,
  #[serde(rename = "cypress")]
  Cypress,
  #[serde(rename = "blossom")]
  Blossom,
}

impl ThemePref {
  // Brightness is fixed per theme; GPUI still needs a matching ThemeMode.
  pub fn is_dark(self) -> bool {
    matches!(
      self,
      ThemePref::Abyss | ThemePref::Magma | ThemePref::Voltaic | ThemePref::Cypress
    )
  }
}

// None = follow system.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
  #[serde(default)]
  pub language: Option<Lang>,
  #[serde(default)]
  pub theme: Option<ThemePref>,
}

impl Settings {
  pub fn load(path: &Path) -> Self {
    std::fs::read_to_string(path)
      .ok()
      .and_then(|s| serde_json::from_str(&s).ok())
      .unwrap_or_default()
  }

  pub fn save(&self, path: &Path) {
    if let Some(parent) = path.parent() {
      let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(self) {
      let _ = std::fs::write(path, json);
    }
  }
}

pub(crate) fn data_dir(name: &str) -> Option<PathBuf> {
  if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
    return Some(PathBuf::from(xdg).join(name));
  }
  std::env::var("HOME")
    .ok()
    .map(|h| PathBuf::from(h).join(format!(".{name}")))
}

// Move stats/settings from the pre-rename directory once, so existing
// players keep them after upgrading.
pub(crate) fn migrate_legacy_file(file: &str) {
  let (Some(new_dir), Some(old_dir)) = (data_dir("guess-game-sonar"), data_dir("guess-game"))
  else {
    return;
  };
  let new_path = new_dir.join(file);
  let old_path = old_dir.join(file);
  if !new_path.exists() && old_path.exists() {
    let _ = std::fs::create_dir_all(&new_dir);
    let _ = std::fs::rename(&old_path, &new_path);
  }
}

pub fn default_settings_path() -> Option<PathBuf> {
  let dir = data_dir("guess-game-sonar")?;
  migrate_legacy_file("settings.json");
  Some(dir.join("settings.json"))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn settings_round_trip() {
    let dir =
      std::env::temp_dir().join(format!("guess-game-sonar-settings-{}", std::process::id()));
    let path = dir.join("settings.json");
    let settings = Settings {
      language: Some(Lang::Uk),
      theme: Some(ThemePref::Arctic),
    };
    settings.save(&path);
    assert_eq!(Settings::load(&path), settings);

    let follow_system = Settings::default();
    follow_system.save(&path);
    assert_eq!(Settings::load(&path), follow_system);
    let _ = std::fs::remove_dir_all(dir);
  }
}
