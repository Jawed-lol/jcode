---
title: Palette role substitution path
author: Jawed-lol
date: 2026-12-09
branch: master
id: l-2bed68a2
scope: repo
status: active
src: agent
touches:
  - crates/jcode-tui-style/src/palette.rs
  - crates/jcode-tui/src/tui/theme_detect.rs
  - crates/jcode-tui-style/src/mocha.rs
---

TUI palette architecture: crates/jcode-tui-style/palette.rs holds Role (22 slots) + Palette (set(), is_overridden(), from_pairs(), parse_hex()). Once per frame, crates/jcode-tui/src/tui/ui_frame_rendering.rs calls jcode_tui_style::adapt_buffer_for_display(), which rewrites any buffer cell whose color is exactly a role's default RGB onto that role's configured color. Consequence: a preset with every role overridden recolors the whole TUI with zero widget edits - which is why the mocha preset (crates/jcode-tui-style/src/mocha.rs) needs no render call sites changed. Palette installs happen in crates/jcode-tui/src/tui/theme_detect.rs init_palette()/overlay_preset(); user [display.colors] entries are layered on top of the preset so an explicit role edit still wins (clippy/rust: overlay order matters, preset first then user pairs re-applied via result.set()).
