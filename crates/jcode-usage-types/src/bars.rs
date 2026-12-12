//! Shared plain-string progress-bar primitives.
//!
//! Every usage indicator in jcode renders through a small number of bar
//! helpers, and those helpers had drifted apart: `jcode-base` right-aligned the
//! percentage (`{:>3.0}%`) while `jcode-tui-usage-overlay` did not, and both
//! were separate copies of the same glyph logic. This module is the single
//! source of truth for the plain-string variants, so both surfaces agree on
//! the glyph set, the rounding, and the percentage formatting.
//!
//! The ratatui-flavored variant lives in `jcode-tui` as
//! [`crate::LimitBar`], built on the same primitives here; keep the two in
//! sync when either changes.

/// Filled bar segment. Spaces are never used, so a bar reads as one block.
pub const BAR_FULL: char = '█';
/// Empty bar segment.
pub const BAR_EMPTY: char = '░';

/// Number of bar cells for `percent` (0-100) of `width`, rounded to the
/// nearest cell and clamped to the bar.
#[inline]
pub fn filled_cells(percent: f32, width: usize) -> usize {
    let width_cells = width.min(usize::from(u16::MAX));
    let filled = ((percent / 100.0) * width_cells as f32).round() as usize;
    filled.min(width_cells)
}

/// The bar body alone: `width` cells of filled/empty segments.
///
/// `width` is measured in terminal cells, and every segment is one cell wide,
/// so the result is always exactly `width` display cells.
pub fn bar(percent: f32, width: usize) -> String {
    let filled = filled_cells(percent, width);
    let empty = width.min(usize::from(u16::MAX)) - filled;
    let mut out = String::with_capacity(filled + empty);
    out.extend(std::iter::repeat_n(BAR_FULL, filled));
    out.extend(std::iter::repeat_n(BAR_EMPTY, empty));
    out
}

/// A bar followed by a right-aligned percentage: `"█████░░░░░  50%"`.
///
/// The percentage is right-aligned to three cells so the `%` (and any
/// trailing reset countdown) lines up across rows with different percentages.
pub fn bar_with_percent(percent: f32, width: usize) -> String {
    format!("{} {:>3.0}%", bar(percent, width), percent)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Exact strings, not `contains`: alignment drift is the bug this module
    /// exists to prevent, and only a golden string catches it.
    #[test]
    fn bar_with_percent_matches_the_agreed_golden_strings() {
        assert_eq!(bar(0.0, 10), "░░░░░░░░░░");
        assert_eq!(bar(50.0, 10), "█████░░░░░");
        assert_eq!(bar(100.0, 10), "██████████");
        assert_eq!(bar_with_percent(0.0, 10), "░░░░░░░░░░   0%");
        assert_eq!(bar_with_percent(50.0, 10), "█████░░░░░  50%");
        assert_eq!(bar_with_percent(100.0, 10), "██████████ 100%");
    }

    #[test]
    fn bar_cells_stay_within_the_requested_width() {
        for percent in [
            0.0, 1.0, 12.5, 33.0, 49.6, 50.0, 66.7, 99.9, 100.0, 250.0, -10.0,
        ] {
            for width in [1, 2, 4, 12, 18, 20] {
                let rendered = bar(percent, width);
                assert_eq!(
                    unicode_width::UnicodeWidthStr::width(rendered.as_str()),
                    width,
                    "percent {percent} width {width} produced {rendered:?}"
                );
            }
        }
    }

    #[test]
    fn percentages_align_across_rows() {
        let rows = [bar_with_percent(5.0, 10), bar_with_percent(83.0, 10)];
        let columns = rows
            .iter()
            .map(|row| row.chars().filter(|c| *c == '%').count())
            .collect::<Vec<_>>();
        assert_eq!(columns, vec![1, 1]);
    }

    #[test]
    fn out_of_range_percents_clamp_instead_of_overflowing_the_bar() {
        assert_eq!(bar(-50.0, 8), "░░░░░░░░");
        assert_eq!(bar(150.0, 8), "████████");
        assert_eq!(filled_cells(150.0, 8), 8);
        assert_eq!(filled_cells(-50.0, 8), 0);
    }

    #[test]
    fn zero_width_bar_is_empty_not_a_panic() {
        assert_eq!(bar(50.0, 0), "");
        assert_eq!(filled_cells(50.0, 0), 0);
    }
}
