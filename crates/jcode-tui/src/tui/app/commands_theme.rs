//! `/theme`: select a palette preset.
//!
//! Presets replace the whole 22-role palette at once, which is the difference
//! between *theming* and *configuring*: `/colors` is for tuning one role,
//! `/theme` is for adopting a coherent set jcode already ships. This keeps the
//! default palette the default - a preset applies only when asked for.

use super::{App, DisplayMessage};

const USAGE: &str = "Usage:\n  \
    /theme            Apply the recommended preset (mocha)\n  \
    /theme <preset>   Apply a palette preset (e.g. mocha)\n  \
    /theme list       List the available presets\n  \
    /theme status     Show the active preset\n  \
    /theme reset      Return to jcode's default palette";

/// Presets registered for `/theme`.
const PRESETS: &[(&str, &str)] = &[(
    "mocha",
    "Catppuccin Mocha: warm dark surfaces, peach accent",
)];

pub(super) fn handle_theme_command(app: &mut App, trimmed: &str) -> bool {
    let Some(rest) = trimmed
        .strip_prefix("/theme")
        .or_else(|| trimmed.strip_prefix("/themes"))
    else {
        return false;
    };
    // Claim only the exact command or `command <args>`, never `/theme-picker`.
    if !rest.is_empty() && !rest.starts_with(' ') {
        return false;
    }
    let rest = rest.trim();

    let mut words = rest.split_whitespace();
    match words.next() {
        None => set_theme_palette(app, jcode_tui_style::MOCHA_THEME_NAME),
        Some("list") | Some("ls") => list_presets(app),
        Some("status") | Some("current") => show_current(app),
        Some("reset") => set_theme_palette(app, ""),
        Some(preset) => set_theme_palette(app, preset),
    }
    true
}

/// Report the active preset. Bare `/theme` applies the recommended preset rather
/// than reporting it, because that is what the person typing it wants.
fn show_current(app: &mut App) {
    let active = active_preset();
    let wording = if active.is_empty() {
        "default (jcode's built-in palette)".to_string()
    } else {
        active
    };
    app.push_display_message(DisplayMessage::system(format!(
        "Active preset: {wording}.\n\n/theme list shows the presets, /theme <name> applies one, \
         /theme reset goes back."
    )));
}

/// The configured preset name, normalized to how it is written in config.
fn active_preset() -> String {
    crate::config::config()
        .display
        .theme_palette
        .trim()
        .to_string()
}

fn list_presets(app: &mut App) {
    let mut lines = vec!["Palette presets:".to_string()];
    for (name, description) in PRESETS {
        lines.push(format!("  {name:<12} {description}"));
    }
    lines.push(String::new());
    lines.push("Apply one with /theme <name>, or /theme reset for the default.".to_string());
    app.push_display_message(DisplayMessage::system(lines.join("\n")));
}

fn set_theme_palette(app: &mut App, preset: &str) {
    let normalized = preset.trim().to_ascii_lowercase();
    if !normalized.is_empty() && !known_preset(&normalized) {
        app.push_display_message(DisplayMessage::error(format!(
            "Unknown preset '{preset}'.

{USAGE}"
        )));
        return;
    }
    match apply_preset(&normalized) {
        Ok(()) => {
            let message = if normalized.is_empty() {
                "Reset to jcode's default palette.".to_string()
            } else {
                format!("Applied the {normalized} preset.")
            };
            app.push_display_message(DisplayMessage::system(format!(
                "{message} Applied immediately.\n\nRun /theme list to see the others, /colors to tune \
                 individual roles."
            )));
        }
        Err(error) => app.push_display_message(DisplayMessage::error(format!(
            "Failed to save the preset: {error}"
        ))),
    }
}

fn known_preset(name: &str) -> bool {
    name == jcode_tui_style::MOCHA_THEME_NAME
}

/// Persist `display.theme_palette` and reinstall the live palette.
///
/// Reload-then-patch-then-save, matching `/colors`, so a concurrent config edit
/// by another jcode session is not clobbered.
///
/// The preset also replaces the `[display.colors]` table rather than sitting
/// underneath it: a user who has tuned individual roles has *all* of them set,
/// so an underlay would never show. The previous colors are preserved in
/// `display.palette_before_preset` so `/theme reset` restores them exactly.
fn apply_preset(preset: &str) -> anyhow::Result<()> {
    let mut config = crate::config::Config::load();
    let previous = std::mem::take(&mut config.display.colors);
    config.display.theme_palette = preset.to_string();
    if preset.is_empty() {
        // Reset: put the user's own colors back and forget the stash.
        config.display.colors = std::mem::take(&mut config.display.palette_before_preset);
    } else if !previous.is_empty() {
        config.display.palette_before_preset = previous;
    }
    config.save()?;
    crate::tui::theme_detect::init_palette();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `/theme-palette` and `/themes` must not both be a footgun: the command
    /// claims only the exact spelling or `command <args>`.
    fn claims(input: &str) -> bool {
        let Some(rest) = input
            .strip_prefix("/theme")
            .or_else(|| input.strip_prefix("/themes"))
        else {
            return false;
        };
        rest.is_empty() || rest.starts_with(' ')
    }

    #[test]
    fn only_claims_the_theme_command() {
        assert!(claims("/theme"));
        assert!(claims("/theme mocha"));
        assert!(claims("/themes"));
        assert!(!claims("/theme-picker"));
        assert!(!claims("/themechooser now"));
    }

    #[test]
    fn known_presets_match_the_style_crate() {
        assert!(known_preset("mocha"));
        assert!(known_preset(jcode_tui_style::MOCHA_THEME_NAME));
        assert!(!known_preset("dracula"));
        // The empty string means "reset to default", never an unknown preset.
        assert!(!known_preset(""));
    }

    #[test]
    fn every_listed_preset_is_known() {
        for (name, _) in PRESETS {
            assert!(known_preset(name), "/theme list advertises unknown {name}");
        }
    }
}
