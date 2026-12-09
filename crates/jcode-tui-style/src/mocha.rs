//! The `mocha` theme preset.
//!
//! Catppuccin Mocha mapped onto jcode's semantic [`Role`] palette. Selecting it
//! with `/theme mocha` installs every role as an *override*, so the existing
//! substitution path (`adapt_buffer_for_display`) recolors the whole TUI without
//! touching a single widget call site.
//!
//! The default palette is untouched and stays the default: an unconfigured
//! session renders byte-identically to the historical hard-coded look.
//!
//! The table below is the source of truth; `docs/mocha-tui-redesign.md` explains
//! the reasoning behind each choice.

#[cfg(test)]
use super::palette::ALL_ROLES;
use super::palette::{self, Palette, Role};

/// Name accepted by `/theme mocha`.
pub const THEME_NAME: &str = "mocha";

/// `(role, hex)` pairs defining the preset.
///
/// Peach is the single brand accent. Mauve is reserved for secondary emphasis
/// and is deliberately *not* used, so one accent means one accent.
pub const MOCHA: &[(Role, &str)] = &[
    // Signals and accents.
    (Role::Accent, "#fab387"),   // peach: brand accent
    (Role::User, "#fab387"),     // peach: user turns and the composer caret
    (Role::Ai, "#a6e3a1"),       // green: completed assistant rows
    (Role::Tool, "#7f849c"),     // overlay1: tool-row labels
    (Role::FileLink, "#89dceb"), // sky: paths inside tool output
    (Role::Dim, "#6c7086"),      // overlay0: metadata, hints, separators
    (Role::System, "#f2cdcd"),   // flamingo: system/account-router rows
    (Role::Queued, "#f9e2af"),   // yellow: queued counters
    (Role::Asap, "#94e2d5"),     // teal: asap bursts
    (Role::Pending, "#585b70"),  // surface2: placeholders and waiting text
    // Text.
    (Role::UserText, "#cdd6f4"),      // text
    (Role::AiText, "#bac2de"),        // subtext1
    (Role::HeaderSession, "#cdd6f4"), // text
    // Header chrome.
    (Role::HeaderIcon, "#74c7ec"), // sapphire: the icon
    (Role::HeaderName, "#fab387"), // peach: the wordmark, one accent
    // Semantic states.
    (Role::Success, "#a6e3a1"), // green
    (Role::Warning, "#f9e2af"), // marigold
    (Role::Error, "#f38ba8"),   // red
    (Role::Info, "#89b4fa"),    // blue
    // Surfaces and rules.
    (Role::Border, "#45475a"),      // surface1: rules, box borders
    (Role::UserBg, "#313244"),      // surface0: user prompt background
    (Role::SelectionBg, "#45475a"), // surface1: selected overlay rows
];

/// The preset as a [`Palette`] with every role marked as overridden, so the
/// frame pass substitutes it for the default look.
pub fn preset() -> Palette {
    let mut palette = Palette::default();
    for (role, hex) in MOCHA {
        if let Some(rgb) = palette::parse_hex(hex) {
            palette.set(*role, rgb);
        }
    }
    palette
}

/// Whether the preset covers every role. A missing role would fall back to the
/// default color, which reads as a half-applied theme, so this is enforced.
#[cfg(test)]
fn covers_every_role() -> bool {
    MOCHA.iter().all(|(role, _)| ALL_ROLES.contains(role)) && MOCHA.len() == ALL_ROLES.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_role_is_assigned_a_mocha_color() {
        assert!(
            covers_every_role(),
            "mocha must define all {} roles",
            ALL_ROLES.len()
        );
    }

    #[test]
    fn preset_marks_every_role_as_overridden() {
        let palette = preset();
        assert!(palette.has_overrides());
        for role in ALL_ROLES.iter().copied() {
            assert!(
                palette.is_overridden(role),
                "{} is not overridden by mocha",
                role.key()
            );
        }
    }

    #[test]
    fn preset_parses_every_hex_value() {
        for (role, hex) in MOCHA {
            assert!(
                palette::parse_hex(hex).is_some(),
                "{role:?} has invalid hex {hex}"
            );
        }
    }

    #[test]
    fn accent_is_peach_and_shared_by_the_wordmark_and_caret() {
        let palette = preset();
        assert_eq!(palette.rgb(Role::Accent), palette.rgb(Role::HeaderName));
        assert_eq!(palette.rgb(Role::Accent), palette.rgb(Role::User));
    }

    /// The runtime's backgrounds are `Reset` (the terminal's real background),
    /// so the preset must not hand out a near-black surface for text: those
    /// would be invisible.
    #[test]
    fn no_role_is_a_near_black_surface() {
        for role in ALL_ROLES.iter().copied() {
            let (r, g, b) = preset().rgb(role);
            let luminance = 0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32;
            assert!(
                luminance > 40.0,
                "{} is too dark to render as text ({}, {}, {})",
                role.key(),
                r,
                g,
                b
            );
        }
    }
}
