//! Whether the opt-in mocha preset is active, plus the small layout decisions
//! that gate on it.
//!
//! The default TUI look is untouched: every helper here returns the historical
//! behavior when no preset is selected. `theme_detect::init_palette` re-installs
//! the palette when `/theme` changes, and the UI layer asks this module instead
//! of reading config on hot render paths directly.

use std::sync::atomic::{AtomicU8, Ordering};

/// The selected preset, cached because render paths ask this every frame.
///
/// A `u8` rather than a lock so a render can never block on a stale writer:
/// theme changes publish a new value and the next frame reads it.
static ACTIVE_PRESET: AtomicU8 = AtomicU8::new(0);

/// No preset selected: jcode's built-in palette and layout.
pub const PRESET_DEFAULT: u8 = 0;
/// The Catppuccin Mocha preset.
pub const PRESET_MOCHA: u8 = 1;

/// Read the configured preset and publish it. Called after the palette is
/// reinstalled so the cached value and the live palette can never disagree.
pub fn refresh_active_preset() {
    let name = crate::config::config()
        .display
        .theme_palette
        .trim()
        .to_ascii_lowercase();
    let code = match name.as_str() {
        jcode_tui_style::MOCHA_THEME_NAME => PRESET_MOCHA,
        _ => PRESET_DEFAULT,
    };
    ACTIVE_PRESET.store(code, Ordering::Relaxed);
}

/// Whether mocha is the active preset.
pub fn is_mocha() -> bool {
    ACTIVE_PRESET.load(Ordering::Relaxed) == PRESET_MOCHA
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refresh_publishes_the_configured_preset() {
        ACTIVE_PRESET.store(PRESET_DEFAULT, Ordering::Relaxed);
        refresh_active_preset();
        // Default state under test has no preset configured.
        assert!(!is_mocha());
    }

    #[test]
    fn mocha_preset_code_round_trips() {
        ACTIVE_PRESET.store(PRESET_MOCHA, Ordering::Relaxed);
        assert!(is_mocha());
        ACTIVE_PRESET.store(PRESET_DEFAULT, Ordering::Relaxed);
        assert!(!is_mocha());
    }
}
