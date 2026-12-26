// The mobile frontend is only reachable from the Android/iOS entry points
// below. On a desktop host build those are compiled out, so every item looks
// dead. Silence that here without weakening the lint on real mobile targets.
#![cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]

rust_i18n::i18n!("", backend = skyshield_locales::shared_backend());

#[cfg(any(target_os = "android", test))]
mod back;
mod haptics;
mod launch;
mod mobile_gui;
#[cfg(any(target_os = "android", test))]
mod volume;

#[cfg(target_os = "android")]
use gpui::{App, Application, WindowOptions, prelude::*};

#[cfg(target_os = "ios")]
use gpui::{App, WindowOptions, prelude::*};

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
  android_logger::init_once(
    android_logger::Config::default()
      .with_max_level(log::LevelFilter::Info)
      .with_tag("skyshield-game"),
  );
  if let Some(path) = app.internal_data_path() {
    match query_launch_id(&app) {
      Ok(id) => launch::set_android_launch(id),
      Err(error) => log::warn!("failed to query Android launch identity: {error}"),
    }
    skyshield_core::settings::set_data_home(path);
  }
  gpui_mobile::android::jni::install_panic_hook();
  skyshield_components::crash_reporting::install_abort_on_panic_hook();
  let _platform = gpui_mobile::android::jni::init_platform(&app);
  let Some(platform) = gpui_mobile::android::jni::shared_platform() else {
    panic!("failed to initialize GPUI Android platform");
  };
  let system_is_dark = match query_system_is_dark(&app) {
    Ok(is_dark) => is_dark,
    Err(error) => {
      log::warn!("failed to query system night mode: {error}");
      gpui_mobile::android::jni::query_night_mode_via_jni()
    }
  };

  Application::with_platform(platform.into_rc()).run(move |cx: &mut App| {
    gpui_kit::init(cx);
    let mode = if system_is_dark {
      gpui_kit::component::theme::ThemeMode::Dark
    } else {
      gpui_kit::component::theme::ThemeMode::Light
    };
    gpui_kit::component::Theme::change(mode, None, cx);
    let result = cx.open_window(
      WindowOptions {
        window_bounds: None,
        ..Default::default()
      },
      |window, cx| {
        let content = cx.new(|cx| mobile_gui::MobileSkyShield::new(window, cx));
        cx.new(|cx| gpui_kit::component::Root::new(content, window, cx))
      },
    );
    if let Err(error) = result {
      panic!("failed to open Android game window: {error:#}");
    }
    #[cfg(target_os = "android")]
    if let Some(window) =
      gpui_mobile::android::jni::platform().and_then(|platform| platform.primary_window())
    {
      // Replaces gpui-mobile's hardware-key bridge; the mobile UI has no text input.
      window.on_key_event(|event| {
        if event.key_code == 4 && event.action == 1 {
          back::legacy_key();
        } else if event.action == 0 {
          volume::handle_key(event.key_code);
        }
      });
    }
    cx.activate(true);
  });

  // gpui-mobile's platform globals can't be re-initialised for a recreated
  // Activity, so end the process with it; the next launch cold-starts.
  log::info!("android_main: event loop exited — terminating process");
  std::process::exit(0);
}

#[cfg(target_os = "android")]
fn set_status_bar_style(color: u32, dark_background: bool) -> bool {
  use gpui_mobile::android::jni::{activity, with_env};
  use jni::objects::JValue;

  with_env(|env| {
    let activity = activity(env)?;
    let result = env.call_method(
      &activity,
      jni::jni_str!("setStatusBarStyle"),
      jni::jni_sig!("(IZ)V"),
      &[
        JValue::Int(color as i32),
        JValue::Bool(dark_background.into()),
      ],
    );
    if result.is_err() && env.exception_check() {
      env.exception_clear();
    }
    result.map(|_| ()).map_err(|error| error.to_string())
  })
  .is_ok()
}

#[cfg(any(target_os = "ios", feature = "test-support"))]
#[derive(Clone, Copy, Default)]
struct IosPreferences {
  dark: bool,
  reduce_motion: bool,
}

#[cfg(any(target_os = "ios", feature = "test-support"))]
impl gpui::Global for IosPreferences {}

#[cfg(any(target_os = "ios", feature = "test-support"))]
impl IosPreferences {
  fn apply(self, cx: &mut gpui::App) {
    cx.set_reduce_motion(self.reduce_motion);
    cx.set_global(self);
  }
}

#[cfg(target_os = "ios")]
thread_local! {
  static IOS_PREFERENCES: std::cell::Cell<IosPreferences> = Default::default();
  static IOS_APP: std::cell::RefCell<Option<gpui::AsyncApp>> = const { std::cell::RefCell::new(None) };
}

// UIKit calls this on the main thread, outside GPUI updates, including before launch.
#[cfg(target_os = "ios")]
#[unsafe(no_mangle)]
pub extern "C" fn skyshield_game_ios_set_preferences(dark: bool, reduce_motion: bool) {
  let preferences = IosPreferences {
    dark,
    reduce_motion,
  };
  IOS_PREFERENCES.set(preferences);
  let app = IOS_APP.with(|app| app.borrow().clone());
  if let Some(app) = app {
    app.update(|cx| {
      preferences.apply(cx);
    });
  }
}

#[cfg(target_os = "ios")]
fn launch_ios_app(cx: &mut App) {
  gpui_kit::init(cx);
  let preferences = IOS_PREFERENCES.get();
  preferences.apply(cx);
  let mode = if preferences.dark {
    gpui_kit::component::ThemeMode::Dark
  } else {
    gpui_kit::component::ThemeMode::Light
  };
  gpui_kit::component::Theme::change(mode, None, cx);
  if let Err(error) = cx.open_window(WindowOptions::default(), |window, cx| {
    let content = cx.new(|cx| mobile_gui::MobileSkyShield::new(window, cx));
    cx.new(|cx| gpui_kit::component::Root::new(content, window, cx))
  }) {
    panic!("failed to open iOS game window: {error:#}");
  }
  IOS_APP.with(|app| *app.borrow_mut() = Some(cx.to_async()));
  cx.activate(true);
}

/// Register the GPUI iOS app callback.
///
/// Runs inside `gpui_ios_run_demo` (an `extern "C"` entry point). The panic
/// hook aborts after logging, so a fatal panic becomes a native crash instead
/// of unwinding across the FFI boundary.
#[cfg(target_os = "ios")]
#[unsafe(no_mangle)]
pub extern "C" fn skyshield_game_ios_register_app() {
  // Give `log` an os_log sink so the wgpu/Metal errors gpui-mobile prints
  // actually show up. Only compiled for real Apple builds (`os-logging` feature).
  #[cfg(feature = "os-logging")]
  {
    let _ = oslog::OsLogger::new("ua.com.nicom.skyshield")
      .level_filter(log::LevelFilter::Debug)
      .category_level_filter("startup", log::LevelFilter::Trace)
      .init();
  }

  install_ios_panic_log_hook();
  skyshield_components::crash_reporting::install_abort_on_panic_hook();

  gpui_mobile::ios::ffi::set_app_callback(Box::new(launch_ios_app));
}

/// stderr is /dev/null on iOS, so mirror panic diagnostics into os_log before
/// the shared abort hook terminates the process.
#[cfg(target_os = "ios")]
fn install_ios_panic_log_hook() {
  let previous = std::panic::take_hook();
  std::panic::set_hook(Box::new(move |info| {
    log::error!(target: "startup", "PANIC: {info}");
    previous(info);
  }));
}

#[cfg(target_os = "android")]
fn query_launch_id(app: &android_activity::AndroidApp) -> Result<i64, jni::errors::Error> {
  use jni::{JavaVM, objects::JObject};

  let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
  vm.attach_current_thread(|env| {
    let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr().cast()) };
    env
      .call_method(
        &activity,
        jni::jni_str!("getLaunchId"),
        jni::jni_sig!("()J"),
        &[],
      )?
      .j()
  })
}

#[cfg(target_os = "android")]
fn query_system_is_dark(app: &android_activity::AndroidApp) -> Result<bool, jni::errors::Error> {
  use jni::{
    JavaVM,
    objects::{JObject, JValue},
  };

  let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
  let night_mode = vm.attach_current_thread(|env| {
    let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr().cast()) };
    let service_name = JObject::from(env.new_string("uimode")?);
    let service = env
      .call_method(
        &activity,
        jni::jni_str!("getSystemService"),
        jni::jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
        &[JValue::Object(&service_name)],
      )?
      .l()?;
    env
      .call_method(
        &service,
        jni::jni_str!("getNightMode"),
        jni::jni_sig!("()I"),
        &[],
      )?
      .i()
  })?;

  Ok(match night_mode {
    1 => false,
    2 => true,
    _ => gpui_mobile::android::jni::query_night_mode_via_jni(),
  })
}
