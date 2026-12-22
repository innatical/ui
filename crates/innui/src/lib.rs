pub mod chart;
pub mod color;
pub mod context_menu;
pub mod dialog;
pub mod format;
pub mod input;
pub mod mdstyle;
pub mod measure;
pub mod menu;
pub mod motion;
pub mod parts;
pub mod poll;
pub mod select;
pub mod sticky;
pub mod theme;
pub mod widgets;

use std::{
    borrow::Cow,
    sync::atomic::{AtomicBool, Ordering},
};

use anyhow::Result;
use gpui::App;

pub use color::Color;
pub use theme::{Accent, Theme};

pub const FONT: &str = "Inter";
pub const DISPLAY: &str = "Allo";
pub const MONO: &str = "IBM Plex Mono";

static APPLE: AtomicBool = AtomicBool::new(cfg!(target_os = "macos"));
static SUPER_COPY: AtomicBool = AtomicBool::new(false);
static APPLE_KEYBOARD: AtomicBool = AtomicBool::new(false);

pub fn set_apple(apple: bool) {
    APPLE.store(apple, Ordering::Relaxed);
}

pub fn apple() -> bool {
    APPLE.load(Ordering::Relaxed)
}

/// Whether Super+A, C, V and X select all, copy, paste and cut, and whether an Apple keyboard,
/// whose Super key says ⌘, is plugged in.
pub fn set_keys(super_copy: bool, apple_keyboard: bool) {
    SUPER_COPY.store(super_copy, Ordering::Relaxed);
    APPLE_KEYBOARD.store(apple_keyboard, Ordering::Relaxed);
}

/// What the Super key is called: ⌘ on Apple keyboards, Super elsewhere.
pub fn super_key() -> &'static str {
    if apple() || APPLE_KEYBOARD.load(Ordering::Relaxed) { "⌘" } else { "Super" }
}

/// How a shortcut is written, like ⌘K or Ctrl K.
pub fn shortcut(keys: &str) -> String {
    if apple() { format!("⌘{}", keys.replace(' ', "")) } else { format!("Ctrl {keys}") }
}

/// How a shortcut held with Super is written, like ⌘ Space or Super Space.
pub fn super_shortcut(key: &str) -> String {
    format!("{} {key}", super_key())
}

/// How select all, copy, paste and cut are written, like ⌘C, Super+C or Ctrl+C for `"C"`.
pub fn copy_shortcut(key: &str) -> String {
    match (apple() || SUPER_COPY.load(Ordering::Relaxed), super_key()) {
        (true, "⌘") => format!("⌘{key}"),
        (true, name) => format!("{name}+{key}"),
        (false, _) => format!("Ctrl+{key}"),
    }
}

const ASSETS: &[(&str, &[u8])] = &[("icons/logo.svg", include_bytes!("../assets/icons/logo.svg"))];

/// The kit's own files, for the app's `AssetSource` to fall back on. Font Awesome icons are the
/// app's to provide, at `icons/fa/<name>.svg`.
pub fn asset(path: &str) -> Option<&'static [u8]> {
    ASSETS.iter().find(|(name, _)| *name == path).map(|(_, bytes)| *bytes)
}

pub fn assets() -> impl Iterator<Item = &'static str> {
    ASSETS.iter().map(|(name, _)| *name)
}

/// Loads the fonts and binds the text input's keys.
pub fn init(cx: &mut App) -> Result<()> {
    cx.text_system().add_fonts(vec![
        Cow::Borrowed(include_bytes!("../assets/fonts/Inter-Regular.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/Inter-Medium.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/Inter-SemiBold.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/Allo-ExtraBold.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/Allo-Medium.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf").as_slice()),
    ])?;
    input::bind(cx);
    Ok(())
}
