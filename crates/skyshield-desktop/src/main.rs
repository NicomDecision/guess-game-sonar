rust_i18n::i18n!("", backend = skyshield_locales::shared_backend());

use clap::Parser;
use gpui_kit::{App, AppContext, Bounds, WindowBounds, WindowOptions, px, size};
use skyshield_cli as cli;
use skyshield_core::game::Level;
use skyshield_core::settings;
use skyshield_locales as i18n;

mod gui;

const APP_ID: &str = "ua.com.nicom.skyshield";
#[cfg(target_os = "macos")]
const APP_NAME: &str = "НЕБОЩИТ";

#[derive(Parser)]
#[command(name = "skyshield-game", version, about = "A number-guessing game")]
struct Args {
  /// Run in CLI mode
  #[arg(short, long)]
  cli: bool,

  /// Difficulty level; skips difficulty menu
  #[arg(short, long, value_enum)]
  level: Option<LevelArg>,
}

#[derive(clap::ValueEnum, Clone, Copy)]
enum LevelArg {
  Easy,
  Medium,
  Hard,
  Extreme,
}

impl From<LevelArg> for Level {
  fn from(arg: LevelArg) -> Self {
    match arg {
      LevelArg::Easy => Level::Easy,
      LevelArg::Medium => Level::Medium,
      LevelArg::Hard => Level::Hard,
      LevelArg::Extreme => Level::Extreme,
    }
  }
}

fn main() {
  let args = Args::parse();
  let level: Option<Level> = args.level.map(Level::from);

  if args.cli {
    if let Err(error) = cli::run(level) {
      eprintln!("Application error: {error}");
      std::process::exit(1);
    }
    return;
  }

  skyshield_components::crash_reporting::install_abort_on_panic_hook();

  #[cfg(target_os = "macos")]
  set_process_name();

  application()
    .with_assets(gpui_kit::assets::Assets)
    .run(move |cx: &mut App| {
      gpui_kit::init(cx);
      #[cfg(target_os = "macos")]
      set_macos_app_icon();
      let settings = settings::default_settings_path()
        .map(|path| settings::Settings::load(&path))
        .unwrap_or_default();
      i18n::apply(settings.language);
      let app_name = i18n::app_name();
      cx.set_app_identity(APP_ID, &app_name);
      // Quit when the window closes.
      cx.on_window_closed(|cx, _| cx.quit()).detach();
      let bounds = Bounds::centered(None, size(px(466.0), px(912.0)), cx);
      #[cfg(target_os = "linux")]
      let window_icon = window_icon();
      #[cfg(not(target_os = "linux"))]
      let window_icon = None;
      let mut window_options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(320.0), px(480.0))),
        show: true,
        app_id: Some(APP_ID.to_string()),
        icon: window_icon,
        ..gpui_kit::component::TitleBar::window_options()
      };
      if let Some(titlebar) = window_options.titlebar.as_mut() {
        titlebar.title = Some(app_name.into());
      }
      // Keep the custom transparent bar, but let AppKit handle title-bar dragging.
      window_options.app_owns_titlebar_drag = false;
      let window = gpui_kit::open_window(window_options, cx, |window, cx| {
        cx.new(|cx| gui::SkyShieldApp::new(level, window, cx))
      })
      .expect("failed to open game window");

      // A bare executable launched from a terminal starts behind the terminal;
      // request foreground activation for the app and window.
      cx.activate(true);
      let _ = window.0.update(cx, |_, window, _| window.activate_window());
    });
}

#[cfg(target_os = "linux")]
fn window_icon() -> Option<std::sync::Arc<image::RgbaImage>> {
  // WindowOptions.icon is X11-only; Wayland uses the .desktop app_id instead.
  let bytes = include_bytes!("../packaging/icons/icon-512.png");
  image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
    .ok()
    .map(|image| std::sync::Arc::new(image.to_rgba8()))
}

#[cfg(target_os = "macos")]
fn set_process_name() {
  use objc2_foundation::{NSProcessInfo, NSString};

  NSProcessInfo::processInfo().setProcessName(&NSString::from_str(APP_NAME));
}

#[cfg(target_os = "macos")]
fn set_macos_app_icon() {
  // A bare `cargo run` has no .app bundle, so set the Dock icon explicitly.
  use objc2::MainThreadMarker;
  use objc2_app_kit::{NSApplication, NSImage};
  use objc2_foundation::NSData;

  let bytes = include_bytes!("../packaging/icons/icon-macos-1024.png");
  let Some(mtm) = MainThreadMarker::new() else {
    return;
  };
  let data = NSData::with_bytes(bytes);
  let Some(image) = NSImage::initWithData(mtm.alloc::<NSImage>(), &data) else {
    return;
  };
  let app = NSApplication::sharedApplication(mtm);
  unsafe { app.setApplicationIconImage(Some(&*image)) };
}

#[cfg(target_os = "linux")]
fn application() -> gpui_kit::Application {
  use gpui_kit::{GraphicalEnvironment, WindowingModes, WindowingRequest};

  gpui_kit::platform::linux(WindowingModes::WAYLAND | WindowingModes::X11)
    .with_windowing(WindowingRequest::Windowed(GraphicalEnvironment::detect()))
}

#[cfg(not(target_os = "linux"))]
fn application() -> gpui_kit::Application {
  gpui_kit::application()
}
