---
title: trail-code wiring plus the duplicated usage-bar renderers
author: Jawed-lol
date: 2026-12-12
branch: master
id: l-e0a1d9e2
scope: repo
status: active
src: agent
touches:
  - AGENTS.md
  - ".github/copilot-instructions.md"
  - crates/jcode-tui/src/tui/info_widget_usage.rs
  - crates/jcode-base/src/usage/display.rs
  - crates/jcode-app-core/src/usage_display.rs
  - crates/jcode-tui-usage-overlay/src/lib.rs
  - crates/jcode-update-core/src/lib.rs
  - crates/jcode-tui-markdown/src/markdown_wrap.rs
  - crates/jcode-tui/src/tui/ui_messages_overnight_progress.rs
  - crates/jcode-productivity-core/src/markdown.rs
---

## Decided
Trail-code is wired into this repo (b4749e96b): `trail init --yes` appended a fenced `<!-- trail:start -->` section to AGENTS.md, created .github/copilot-instructions.md, wrote .trail/hook.cjs and .trail/statusline.cjs, and registered ~/.claude hooks. Nothing outside the repo is committed. Use `trail ask "<q>" --source` before grepping; `trail skeleton <file>` to skim an API; `trail grep "<literal>"` for exhaustive search (ranked `ask` is top-N only); `trail callers <symbol>` for structural/blast-radius questions.

## Tried and ruled out
`trail init --yes --dry-run` first. It revealed init also writes user-level files (~/.claude/settings.json, ~/.pi hooks) affecting ALL repos, so ~/.claude/settings.json was backed up to ~/.claude/settings.json.pre-trail-backup before the real run. `trail build` was NOT run: `trail status` already reported 54,414 nodes in sync with HEAD, and the graph passes `trail build --check`.

## Watch out
There are seven independent implementations of the filled/empty usage bar, so any glyph, rounding, or used-vs-remaining convention change must land in all of them: crates/jcode-tui/src/tui/info_widget_usage.rs (canonical `LimitBar::render` + `render_inline_limit_bar`, colored spans, compact wording, card columns), crates/jcode-base/src/usage/display.rs:176 `format_usage_bar`, crates/jcode-app-core/src/usage_display.rs:169 `format_usage_bar`, crates/jcode-tui-usage-overlay/src/lib.rs:798 `format_usage_bar`, crates/jcode-update-core/src/lib.rs:398 `format_download_progress_bar`, crates/jcode-tui-markdown/src/markdown_wrap.rs:551 `progress_bar`/`progress_line`, crates/jcode-tui/src/tui/ui_messages_overnight_progress.rs, crates/jcode-productivity-core/src/markdown.rs `bar_for`, and crates/jcode-app-core/src/startup_profile.rs:65. The three `format_usage_bar` copies already disagree on percent formatting:
 jcode-base uses `{:>3.0}` (right-aligned) while jcode-app-core and jcode-tui-usage-overlay use `{:.0}`. jcode-base is the one the binary actually calls at runtime (src/cli/commands/report_info.rs:518,525 re-exports `crate::usage::format_usage_bar`), so the other two copies are near-dead drift. Consolidating them is the single highest-leverage polish item and directly satisfies the AGENTS.md rule "Reuse the info widget's limit-bar renderer for usage indicators instead of introducing a different bar glyph, color, or used/remaining convention."
