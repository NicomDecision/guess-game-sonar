// Android volume keys are consumed by the native input queue before Java sees
// them, so MainActivity.dispatchKeyEvent never runs. Adjust media volume here.

const VOLUME_UP: i32 = 24;
const VOLUME_DOWN: i32 = 25;
const VOLUME_MUTE: i32 = 164;

#[cfg(any(target_os = "android", test))]
pub(crate) fn handle_key(key_code: i32) -> bool {
  let handled = matches!(key_code, VOLUME_UP | VOLUME_DOWN | VOLUME_MUTE);
  #[cfg(target_os = "android")]
  if handled {
    adjust_via_java(key_code);
  }
  handled
}

#[cfg(target_os = "android")]
fn adjust_via_java(key_code: i32) {
  use gpui_mobile::android::jni::{activity, with_env};
  use jni::objects::JValue;

  let _ = with_env(|env| {
    let activity = activity(env)?;
    let result = env.call_method(
      &activity,
      jni::jni_str!("adjustVolume"),
      jni::jni_sig!("(I)V"),
      &[JValue::Int(key_code)],
    );
    if result.is_err() && env.exception_check() {
      env.exception_clear();
    }
    result.map(|_| ()).map_err(|error| error.to_string())
  });
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn only_volume_keys_are_handled() {
    assert!(handle_key(VOLUME_UP));
    assert!(handle_key(VOLUME_DOWN));
    assert!(handle_key(VOLUME_MUTE));
    assert!(!handle_key(66));
  }
}
