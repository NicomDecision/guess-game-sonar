rust_i18n::i18n!("", backend = skyshield_locales::shared_backend());

// Shared GPUI components and visual tokens for the desktop and mobile
// frontends. This crate owns the palette, mission artwork, and reusable
// controls and compatible screen compositions.
pub mod achievements;
pub mod controls;
pub mod corner_links;
pub mod crash_reporting;
pub mod gui_theme;
pub mod mission_assets;
pub mod screens;
pub mod tutorial;
pub mod version_badge;
pub mod volume;

#[cfg(test)]
mod tests;
