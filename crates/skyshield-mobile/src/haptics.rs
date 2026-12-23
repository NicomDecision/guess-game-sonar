use skyshield_core::app::Haptic;

// Cue ids are shared with `MainActivity.playHaptic` and `ios/App.swift`.
fn cue_id(cue: Haptic) -> i32 {
  match cue {
    Haptic::Hit => 0,
    Haptic::Win => 1,
    Haptic::Loss => 2,
    Haptic::Higher => 3,
    Haptic::Lower => 4,
    Haptic::Penalty => 5,
  }
}

#[cfg(target_os = "android")]
pub(crate) fn play(cue: Haptic) {
  use gpui_mobile::android::jni::{activity, with_env};
  use jni::objects::JValue;

  let cue = cue_id(cue);
  let _ = with_env(|env| {
    let activity = activity(env)?;
    let result = env.call_method(
      &activity,
      jni::jni_str!("playHaptic"),
      jni::jni_sig!("(I)V"),
      &[JValue::Int(cue)],
    );
    if result.is_err() && env.exception_check() {
      env.exception_clear();
    }
    result.map(|_| ()).map_err(|error| error.to_string())
  });
}

#[cfg(target_os = "ios")]
static IOS_HAPTIC: std::sync::OnceLock<extern "C" fn(i32)> = std::sync::OnceLock::new();

#[cfg(target_os = "ios")]
#[unsafe(no_mangle)]
pub extern "C" fn guess_game_sonar_ios_set_haptic(callback: extern "C" fn(i32)) {
  let _ = IOS_HAPTIC.set(callback);
}

#[cfg(target_os = "ios")]
pub(crate) fn play(cue: Haptic) {
  let cue = cue_id(cue);
  if let Some(callback) = IOS_HAPTIC.get() {
    callback(cue);
  }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(crate) fn play(_cue: Haptic) {}

#[cfg(all(test, not(any(target_os = "android", target_os = "ios"))))]
mod tests {
  use super::*;

  #[test]
  fn all_haptics_are_no_ops_on_non_mobile_targets() {
    for cue in [Haptic::Hit, Haptic::Win, Haptic::Loss] {
      play(cue);
    }
  }
}
