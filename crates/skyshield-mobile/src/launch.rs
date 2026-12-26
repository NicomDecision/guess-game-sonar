use std::sync::Mutex;

static RECORDED: Mutex<bool> = Mutex::new(false);

#[cfg(target_os = "android")]
static ANDROID_LAUNCH: std::sync::OnceLock<i64> = std::sync::OnceLock::new();

#[cfg(target_os = "android")]
pub fn set_android_launch(id: i64) {
  let _ = ANDROID_LAUNCH.set(id);
}

pub fn record(achievements: &mut skyshield_core::achievements::Achievements) {
  let mut recorded = RECORDED.lock().unwrap_or_else(|error| error.into_inner());
  if *recorded {
    return;
  }
  #[cfg(target_os = "android")]
  if let Some(id) = ANDROID_LAUNCH.get() {
    achievements.record_android_launch(*id);
    *recorded = true;
    return;
  }
  achievements.record_launch();
  *recorded = true;
}
