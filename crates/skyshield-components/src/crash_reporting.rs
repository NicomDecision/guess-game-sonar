use std::cell::Cell;
use std::sync::Once;

static INSTALL: Once = Once::new();

thread_local! {
  static IN_PANIC_HOOK: Cell<bool> = const { Cell::new(false) };
}

/// Make every panic abort the process after the active panic hook has logged it.
///
/// Native crash reporters only collect abnormal termination, and `android-activity`
/// otherwise swallows a panic from `android_main`. The previous hook stays in place
/// so platform logging and the default panic message, location, and backtrace survive.
pub fn install_abort_on_panic_hook() {
  INSTALL.call_once(|| {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
      // A previous hook that panics re-enters this closure; abort without recursing.
      if !IN_PANIC_HOOK.with(|in_hook| in_hook.replace(true)) {
        previous(info);
      }
      std::process::abort();
    }));
  });
}
