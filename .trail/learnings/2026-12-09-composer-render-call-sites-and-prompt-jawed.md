---
title: Composer render call sites and prompt geometry
author: Jawed-lol
date: 2026-12-09
branch: master
id: l-09c590a4
scope: repo
status: active
src: agent
touches:
  - crates/jcode-tui/src/tui/ui_input_status_rendering.rs
  - crates/jcode-tui/src/tui/ui_input.rs
  - crates/jcode-tui/src/tui/ui.rs
---

TUI composer (input) code layout: draw_input() lives in crates/jcode-tui/src/tui/ui_input_status_rendering.rs (l.384) and is the ONLY place the composer is drawn, called once from crates/jcode-tui/src/tui/ui.rs:3592 above/left of draw_status/draw_notification. The visible 'N>' prefix is NOT the prompt: it is num_str = format!("{}", next_prompt) (ui_input_status_rendering.rs:l.401) passed down to wrap_input_text_with_ghost() (crates/jcode-tui/src/tui/ui_input.rs:l.2066), which on segment idx==0 prefixes Span::styled(num_str, rainbow_prompt_color(0)) then the caret char, and on continuation rows Span::raw(' '.repeat(prompt_len)) for alignment. input_prompt() (ui_input.rs:l.320) returns the caret glyph+color ('> ', '… ', '» ', '$ ', ' login> '), and input_prompt_len() (ui_input.rs:l.336) = num digits + caret chars - any composer restyle must change BOTH the prefix spans inside wrap_input_text_with_ghost AND the width maths (line_width = area.width - prompt_len - reserved), or wrapped geometry breaks. draw_send_mode_indicator() and draw_status() draw into the same Rect and are sensitive to row counts.
