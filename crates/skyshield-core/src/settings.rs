use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use skyshield_locales::Lang;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemePref {
  // Keep the old palette ids readable. The OS now chooses brightness for each pair.
  #[default]
  #[serde(rename = "dark", alias = "light")]
  AbyssArctic,
  #[serde(rename = "magma", alias = "solstice")]
  MagmaSolstice,
  #[serde(rename = "voltaic", alias = "blossom")]
  VoltaicBlossom,
  #[serde(rename = "cypress", alias = "glacier")]
  CypressGlacier,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppearancePref {
  #[default]
  Auto,
  Dark,
  Light,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum AmbientTrack {
  #[default]
  #[serde(rename = "original", alias = "16bit")]
  Original,
  #[serde(rename = "fall_no_more")]
  FallNoMore,
  #[serde(rename = "tears_in_rain", alias = "tiers_is_rain")]
  TearsInRain,
  #[serde(rename = "retro_wave")]
  RetroWave,
  #[serde(rename = "phantom", alias = "gothic_organ")]
  Phantom,
}

impl AmbientTrack {
  pub const ALL: [Self; 5] = [
    Self::Original,
    Self::FallNoMore,
    Self::TearsInRain,
    Self::RetroWave,
    Self::Phantom,
  ];

  pub const fn step(self, forward: bool) -> Self {
    let index = self as usize;
    let next = if forward {
      (index + 1) % Self::ALL.len()
    } else {
      (index + Self::ALL.len() - 1) % Self::ALL.len()
    };
    Self::ALL[next]
  }

  pub(crate) const fn from_u8(value: u8) -> Self {
    match value {
      0 => Self::Original,
      1 => Self::FallNoMore,
      2 => Self::TearsInRain,
      3 => Self::RetroWave,
      4 => Self::Phantom,
      _ => Self::Original,
    }
  }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
  #[serde(default)]
  pub language: Option<Lang>,
  #[serde(default)]
  pub theme: Option<ThemePref>,
  #[serde(default)]
  pub appearance: AppearancePref,
  #[serde(default = "default_audio_enabled")]
  pub audio_enabled: bool,
  #[serde(default = "default_vibration_enabled")]
  pub vibration_enabled: bool,
  #[serde(default = "default_audio_enabled")]
  pub ambient_sound: bool,
  #[serde(default)]
  pub ambient_track: AmbientTrack,
  #[serde(default = "default_music_volume")]
  pub music_volume: u8,
  #[serde(default = "default_effects_volume")]
  pub effects_volume: u8,
  #[serde(default)]
  pub reduced_motion: bool,
  #[serde(default)]
  pub tutorial_completed: bool,
}

const fn default_audio_enabled() -> bool {
  true
}

const fn default_vibration_enabled() -> bool {
  true
}

pub(crate) const fn default_music_volume() -> u8 {
  20
}
pub(crate) const fn default_effects_volume() -> u8 {
  70
}

impl Default for Settings {
  fn default() -> Self {
    Self {
      language: None,
      theme: None,
      appearance: AppearancePref::default(),
      audio_enabled: default_audio_enabled(),
      vibration_enabled: default_vibration_enabled(),
      ambient_sound: default_audio_enabled(),
      ambient_track: AmbientTrack::default(),
      music_volume: default_music_volume(),
      effects_volume: default_effects_volume(),
      reduced_motion: false,
      tutorial_completed: false,
    }
  }
}

impl Settings {
  pub fn adjust_volume(&mut self, music: bool, increase: bool) {
    let volume = if music {
      &mut self.music_volume
    } else {
      &mut self.effects_volume
    };
    let current = (*volume).min(100);
    *volume = if increase {
      (current + 10).min(100)
    } else {
      current.saturating_sub(10)
    };
  }

  pub fn load(path: &Path) -> Self {
    read_json(path)
  }

  pub fn save(&self, path: &Path) {
    write_json(path, self);
  }
}

pub fn ambient_track_label(track: AmbientTrack) -> String {
  let key = match track {
    AmbientTrack::FallNoMore => "settings.ambient_fall_no_more",
    AmbientTrack::TearsInRain => "settings.ambient_tears_in_rain",
    AmbientTrack::RetroWave => "settings.ambient_retro_wave",
    AmbientTrack::Phantom => "settings.ambient_phantom",
    AmbientTrack::Original => "settings.ambient_original",
  };
  rust_i18n::t!(key).to_string()
}

// Failed loads must not turn a later save of defaults into data loss.
fn blocked_paths() -> &'static Mutex<HashSet<PathBuf>> {
  static BLOCKED: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
  BLOCKED.get_or_init(|| Mutex::new(HashSet::new()))
}

pub(crate) fn read_json<T: DeserializeOwned + Default>(path: &Path) -> T {
  let text = match std::fs::read_to_string(path) {
    Ok(text) => text,
    Err(error) => {
      let missing = error.kind() == std::io::ErrorKind::NotFound
        && matches!(std::fs::symlink_metadata(path), Err(ref e) if e.kind() == std::io::ErrorKind::NotFound);
      if !missing {
        blocked_paths().lock().unwrap().insert(path.to_path_buf());
        warn(&format!("cannot read {}: {error}", path.display()));
      }
      return T::default();
    }
  };
  match serde_json::from_str(&text) {
    Ok(value) => {
      blocked_paths().lock().unwrap().remove(path);
      value
    }
    Err(error) => {
      let damaged = path.with_extension("json.corrupt");
      match std::fs::rename(path, &damaged) {
        Ok(()) => warn(&format!(
          "{} is not valid JSON ({error}); kept as {}",
          path.display(),
          damaged.display()
        )),
        Err(backup_error) => {
          blocked_paths().lock().unwrap().insert(path.to_path_buf());
          warn(&format!(
            "{} is not valid JSON ({error}); cannot back up: {backup_error}",
            path.display()
          ));
        }
      }
      T::default()
    }
  }
}

pub(crate) fn write_json<T: Serialize>(path: &Path, value: &T) {
  if blocked_paths().lock().unwrap().contains(path) {
    warn(&format!(
      "cannot save {} after a failed load",
      path.display()
    ));
    return;
  }
  write_json_reset(path, value);
}

pub fn write_json_reset<T: Serialize>(path: &Path, value: &T) {
  let Ok(json) = serde_json::to_string_pretty(value) else {
    return;
  };
  if let Some(parent) = path.parent() {
    let _ = std::fs::create_dir_all(parent);
  }
  // Per-process temp name: the desktop app and the CLI may save at once.
  let temp = path.with_file_name(format!(
    "{}.{}.tmp",
    path.file_name().unwrap_or_default().to_string_lossy(),
    std::process::id()
  ));
  let stored = std::fs::write(&temp, json).and_then(|()| std::fs::rename(&temp, path));
  if let Err(error) = stored {
    let _ = std::fs::remove_file(&temp);
    warn(&format!("cannot save {}: {error}", path.display()));
  } else {
    blocked_paths().lock().unwrap().remove(path);
  }
}

// stderr reaches the terminal and the CLI; iOS discards it, so log there too.
fn warn(message: &str) {
  eprintln!("skyshield-game: {message}");
  #[cfg(any(target_os = "android", target_os = "ios"))]
  log::warn!("{message}");
}

static DATA_HOME: OnceLock<PathBuf> = OnceLock::new();

/// Mobile hosts have no HOME or XDG_DATA_HOME; they set the app files directory once.
pub fn set_data_home(path: PathBuf) {
  let _ = DATA_HOME.set(path);
}

pub(crate) fn data_dir(name: &str) -> Option<PathBuf> {
  if let Some(home) = DATA_HOME.get() {
    return Some(home.join(name));
  }
  if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
    return Some(PathBuf::from(xdg).join(name));
  }
  std::env::var("HOME")
    .ok()
    .map(|h| PathBuf::from(h).join(format!(".{name}")))
}

// Move stats/settings from the pre-rename directories once, so existing
// players keep them after upgrading.
pub(crate) fn migrate_legacy_file(file: &str) {
  let Some(new_dir) = data_dir("skyshield-game") else {
    return;
  };
  let new_path = new_dir.join(file);
  if new_path.exists() {
    return;
  }
  for old_name in ["guess-game-sonar", "guess-game"] {
    let Some(old_dir) = data_dir(old_name) else {
      continue;
    };
    let old_path = old_dir.join(file);
    if old_path.exists() {
      let _ = std::fs::create_dir_all(&new_dir);
      let _ = std::fs::rename(&old_path, &new_path);
      return;
    }
  }
}

pub fn default_settings_path() -> Option<PathBuf> {
  let dir = data_dir("skyshield-game")?;
  migrate_legacy_file("settings.json");
  Some(dir.join("settings.json"))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn settings_round_trip() {
    let dir = std::env::temp_dir().join(format!("skyshield-game-settings-{}", std::process::id()));
    let path = dir.join("settings.json");
    let settings = Settings {
      language: Some(Lang::Uk),
      theme: Some(ThemePref::AbyssArctic),
      appearance: AppearancePref::Dark,
      audio_enabled: true,
      vibration_enabled: false,
      ambient_sound: true,
      ambient_track: AmbientTrack::RetroWave,
      music_volume: 20,
      effects_volume: 90,
      reduced_motion: true,
      tutorial_completed: true,
    };
    settings.save(&path);
    assert_eq!(Settings::load(&path), settings);

    let follow_system = Settings::default();
    follow_system.save(&path);
    assert_eq!(Settings::load(&path), follow_system);
    let _ = std::fs::remove_dir_all(dir);
  }

  #[test]
  fn vibration_defaults_to_enabled_for_new_and_existing_settings() {
    assert!(Settings::default().vibration_enabled);
    for json in [
      "{}",
      r#"{"audio_enabled":false}"#,
      r#"{"audio_enabled":true}"#,
    ] {
      let settings: Settings = serde_json::from_str(json).unwrap();
      assert!(settings.vibration_enabled);
    }
    let disabled: Settings = serde_json::from_str(r#"{"vibration_enabled":false}"#).unwrap();
    assert!(!disabled.vibration_enabled);
  }

  #[test]
  fn audio_defaults_to_enabled_and_preserves_saved_preferences() {
    let fresh = Settings::default();
    assert!(fresh.audio_enabled && fresh.ambient_sound);
    assert_eq!((fresh.music_volume, fresh.effects_volume), (20, 70));
    let existing: Settings = serde_json::from_str(r#"{"appearance":"dark"}"#).unwrap();
    assert!(existing.audio_enabled && existing.ambient_sound);
    assert_eq!((existing.music_volume, existing.effects_volume), (20, 70));
    let disabled: Settings =
      serde_json::from_str(r#"{"audio_enabled":false,"ambient_sound":false}"#).unwrap();
    assert!(!disabled.audio_enabled && !disabled.ambient_sound);
  }

  #[test]
  fn ambient_track_defaults_to_original_and_preserves_saved_choice() {
    assert_eq!(Settings::default().ambient_track, AmbientTrack::Original);
    for (json, track) in [
      ("{}", AmbientTrack::Original),
      (r#"{"ambient_track":"16bit"}"#, AmbientTrack::Original),
      (
        r#"{"ambient_track":"fall_no_more"}"#,
        AmbientTrack::FallNoMore,
      ),
      (
        r#"{"ambient_track":"tiers_is_rain"}"#,
        AmbientTrack::TearsInRain,
      ),
      (
        r#"{"ambient_track":"tears_in_rain"}"#,
        AmbientTrack::TearsInRain,
      ),
      (r#"{"ambient_track":"retro_wave"}"#, AmbientTrack::RetroWave),
      (r#"{"ambient_track":"phantom"}"#, AmbientTrack::Phantom),
      (r#"{"ambient_track":"gothic_organ"}"#, AmbientTrack::Phantom),
      (r#"{"ambient_track":"original"}"#, AmbientTrack::Original),
    ] {
      let settings: Settings = serde_json::from_str(json).unwrap();
      assert_eq!(settings.ambient_track, track);
    }
    assert_eq!(AmbientTrack::ALL[0], AmbientTrack::Original);
    let mut track = AmbientTrack::Original;
    for _ in 0..AmbientTrack::ALL.len() {
      track = track.step(true);
    }
    assert_eq!(track, AmbientTrack::Original);
    assert_eq!(AmbientTrack::FallNoMore.step(false), AmbientTrack::Original);
    assert_eq!(AmbientTrack::Original.step(false), AmbientTrack::Phantom);
  }

  #[test]
  fn legacy_palette_ids_select_their_theme_pair() {
    for (ids, pair) in [
      (["dark", "light"], ThemePref::AbyssArctic),
      (["magma", "solstice"], ThemePref::MagmaSolstice),
      (["voltaic", "blossom"], ThemePref::VoltaicBlossom),
      (["cypress", "glacier"], ThemePref::CypressGlacier),
    ] {
      for id in ids {
        let settings: Settings =
          serde_json::from_value(serde_json::json!({ "theme": id })).unwrap();
        assert_eq!(settings.theme, Some(pair));
        assert_eq!(settings.appearance, AppearancePref::Auto);
      }
      assert_eq!(serde_json::to_value(pair).unwrap(), ids[0]);
    }
    for json in ["{}", r#"{"theme":null}"#] {
      let settings: Settings = serde_json::from_str(json).unwrap();
      assert_eq!(settings.theme.unwrap_or_default(), ThemePref::AbyssArctic);
    }
  }

  #[test]
  fn unreadable_settings_are_kept_aside() {
    let dir = std::env::temp_dir().join(format!(
      "skyshield-game-corrupt-settings-{}",
      std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");
    std::fs::write(&path, "{\"language\": ").unwrap();

    assert_eq!(Settings::load(&path), Settings::default());
    assert!(!path.exists());
    assert!(dir.join("settings.json.corrupt").exists());
    let _ = std::fs::remove_dir_all(dir);
  }

  #[test]
  fn failed_backup_blocks_saves_until_a_successful_reload() {
    let dir = std::env::temp_dir().join(format!(
      "guess-game-sonar-blocked-settings-{}",
      std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");
    std::fs::write(&path, "broken").unwrap();
    std::fs::create_dir(path.with_extension("json.corrupt")).unwrap();
    assert_eq!(Settings::load(&path), Settings::default());
    Settings::default().save(&path);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "broken");
    std::fs::write(&path, "{}").unwrap();
    Settings::default().save(&path);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{}");
    let mut recovered = Settings::load(&path);
    recovered.language = Some(Lang::Fr);
    recovered.save(&path);
    assert_eq!(Settings::load(&path).language, Some(Lang::Fr));
    let _ = std::fs::remove_dir_all(dir);
  }

  #[test]
  fn failed_read_blocks_saves_even_if_the_path_becomes_writable() {
    let dir = std::env::temp_dir().join(format!(
      "guess-game-sonar-read-error-{}",
      std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");
    std::fs::create_dir(&path).unwrap();
    Settings::load(&path);
    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, "{}").unwrap();
    Settings::default().save(&path);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{}");
    Settings::load(&path);
    Settings::default().save(&path);
    assert_ne!(std::fs::read_to_string(&path).unwrap(), "{}");
    let _ = std::fs::remove_dir_all(dir);
  }

  #[test]
  fn save_leaves_no_temp_file_behind() {
    let dir = std::env::temp_dir().join(format!("skyshield-game-save-temp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");
    Settings {
      language: Some(Lang::Fr),
      ..Settings::default()
    }
    .save(&path);

    let leftovers: Vec<String> = std::fs::read_dir(&dir)
      .unwrap()
      .filter_map(|entry| entry.ok())
      .map(|entry| entry.file_name().to_string_lossy().into_owned())
      .filter(|name| name != "settings.json")
      .collect();
    assert!(leftovers.is_empty(), "left {leftovers:?} behind");
    let _ = std::fs::remove_dir_all(dir);
  }
}
