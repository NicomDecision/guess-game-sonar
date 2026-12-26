use std::sync::{
  Mutex, OnceLock,
  atomic::{AtomicU64, Ordering},
};

#[derive(Clone, Copy)]
pub(crate) struct BackEvent {
  generation: u64,
  lifecycle: i64,
  pressed_at: i64,
}

static GENERATION: AtomicU64 = AtomicU64::new(0);
static NAVIGATION: Mutex<()> = Mutex::new(());
static EVENTS: OnceLock<(
  async_channel::Sender<BackEvent>,
  async_channel::Receiver<BackEvent>,
)> = OnceLock::new();

fn events() -> &'static (
  async_channel::Sender<BackEvent>,
  async_channel::Receiver<BackEvent>,
) {
  EVENTS.get_or_init(async_channel::unbounded)
}

// Both enqueue and pause enter from the Android UI thread.
fn enqueue(lifecycle: i64, pressed_at: i64) {
  let _ = events().0.try_send(BackEvent {
    generation: GENERATION.load(Ordering::SeqCst),
    lifecycle,
    pressed_at,
  });
}

pub(crate) async fn next() -> Option<BackEvent> {
  events().1.recv().await.ok()
}

// Pause waits for navigation; the guarded operation must not wait for the Android UI thread.
fn with_current<T>(event: BackEvent, f: impl FnOnce() -> T) -> Option<T> {
  let _guard = NAVIGATION.lock().unwrap_or_else(|error| error.into_inner());
  (GENERATION.load(Ordering::SeqCst) == event.generation).then(f)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ua_com_nicom_skyshield_MainActivity_nativeBack(
  _env: *mut std::ffi::c_void,
  _activity: *mut std::ffi::c_void,
  lifecycle: i64,
  pressed_at: i64,
) {
  enqueue(lifecycle, pressed_at);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ua_com_nicom_skyshield_MainActivity_clearPendingBack(
  _env: *mut std::ffi::c_void,
  _activity: *mut std::ffi::c_void,
) {
  let _guard = NAVIGATION.lock().unwrap_or_else(|error| error.into_inner());
  GENERATION.fetch_add(1, Ordering::SeqCst);
  while events().1.try_recv().is_ok() {}
}

#[cfg(target_os = "android")]
pub(crate) fn handle(event: BackEvent, f: impl FnOnce() -> bool) {
  if let Some(exit_candidate) = with_current(event, f) {
    complete(event.lifecycle, event.pressed_at, exit_candidate);
  }
}

#[cfg(target_os = "android")]
pub(crate) fn legacy_key() {
  use gpui_mobile::android::jni::{activity, with_env};

  let _ = with_env(|env| {
    let activity = activity(env)?;
    let result = env.call_method(
      &activity,
      jni::jni_str!("legacyBackKey"),
      jni::jni_sig!("()V"),
      &[],
    );
    if result.is_err() && env.exception_check() {
      env.exception_clear();
    }
    result.map(|_| ()).map_err(|error| error.to_string())
  });
}

#[cfg(target_os = "android")]
fn complete(lifecycle: i64, pressed_at: i64, exit_candidate: bool) {
  use gpui_mobile::android::jni::{activity, with_env};
  use jni::objects::JValue;

  let _ = with_env(|env| {
    let activity = activity(env)?;
    let result = env.call_method(
      &activity,
      jni::jni_str!("completeBackPress"),
      jni::jni_sig!("(JJZ)V"),
      &[
        JValue::Long(lifecycle),
        JValue::Long(pressed_at),
        JValue::Bool(exit_candidate.into()),
      ],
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
  use std::sync::mpsc;

  fn pause() {
    Java_ua_com_nicom_skyshield_MainActivity_clearPendingBack(
      std::ptr::null_mut(),
      std::ptr::null_mut(),
    );
  }

  #[test]
  fn pause_serializes_navigation_and_invalidates_received_and_queued_events() {
    enqueue(42, 1_000);
    let received = events().1.try_recv().unwrap();
    let (entered, wait_for_entry) = mpsc::channel();
    let (release, wait_for_release) = mpsc::channel();
    let worker = std::thread::spawn(move || {
      with_current(received, || {
        entered.send(()).unwrap();
        wait_for_release.recv().unwrap();
        received.lifecycle
      })
    });
    wait_for_entry.recv().unwrap();
    enqueue(42, 1_500);
    let (started, wait_for_start) = mpsc::channel();
    let (paused, wait_for_pause) = mpsc::channel();
    let pauser = std::thread::spawn(move || {
      started.send(()).unwrap();
      pause();
      paused.send(()).unwrap();
    });
    wait_for_start.recv().unwrap();
    assert!(NAVIGATION.try_lock().is_err());
    assert!(wait_for_pause.try_recv().is_err());
    release.send(()).unwrap();
    assert_eq!(worker.join().unwrap(), Some(42));
    wait_for_pause.recv().unwrap();
    pauser.join().unwrap();
    assert!(with_current(received, || panic!("stale navigation")).is_none());
    assert!(events().1.try_recv().is_err());
    enqueue(43, 4_000);
    let next = events().1.try_recv().unwrap();
    assert_eq!(
      with_current(next, || (next.lifecycle, next.pressed_at)),
      Some((43, 4_000))
    );
  }
}
