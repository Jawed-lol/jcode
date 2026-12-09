# Mocha: an opt-in Catppuccin theme for the jcode TUI

This is the build brief for the `mocha` theme preset. It replaces the earlier
brainstorm notes with a concrete, implementable design: a token map onto
jcode's existing `Role` palette, a layout contract for each chrome surface, and
an implementation order that keeps the default look byte-identical until the
user opts in with `/theme mocha`.

## Why this exists

jcode's TUI is information-dense: a stacked startup header, per-message prompt
numbers, `›` carets, a full-width status bar, tool rows with colored bullets,
and a dozen floating info widgets. It is legible, but it reads as *instrumented*
rather than *designed*. Claude Code showed that the same density can sit inside
a warm, quiet chrome: one accent, hairline rules, a single rounded composer, and
metadata that dims out of the way.

The goal is not to clone Claude Code. It is to give jcode its own version of
that calmness, using a palette that is unmistakably Catppuccin Mocha rather than
Anthropic coral, and one accent (peach) that carries the brand so the rest of
the screen can stay quiet.

## Hard constraints

- **Opt-in only.** Nothing changes until the user runs `/theme mocha`. The
  default palette and every default layout byte stay as they are
  (`default_palette_is_frozen` in `crates/jcode-tui-style/src/palette.rs` keeps
  the defaults honest).
- **Chrome must not wrap.** Startup headers, status labels, and other compact
  rows must fit their terminal-cell width or truncate with an ellipsis, counting
  Unicode display cells, not characters (AGENTS.md).
- **No new dependencies.** This is a token remap plus a handful of layout
  changes, all in existing files.
- **Light mode must not break.** `mocha` is a dark palette; if the terminal is
  light, `adapt_buffer_for_theme` already flips it. The preset only has to be
  coherent, not perfect, on light.

## Token map: Catppuccin Mocha onto jcode's `Role`s

Every role in `ALL_ROLES` gets a Mocha value. Peach is the brand accent; mauve
is reserved for secondary emphasis (never both in the same span). Nothing
bright is used for chrome that sits between the user and the conversation.

| Role | Catppuccin name | Hex | What it paints under `mocha` |
| --- | --- | --- | --- |
| `user` | peach | `#fab387` | user turns, the `›` caret, prompt-entry shimmer |
| `ai` | green | `#a6e3a1` | completed assistant rows, `✓` feedback |
| `tool` | overlay1 | `#7f849c` | tool-row labels, the quiet middle distance |
| `file_link` | sky | `#89dceb` | paths and anchors inside tool output |
| `dim` | overlay0 | `#6c7086` | metadata, hints, separators, hint lines |
| `accent` | peach | `#fab387` | brand accent, selection keys, login hint |
| `system` | flamingo | `#f2cdcd` | system/account-router rows |
| `queued` | yellow | `#f9e2af` | queued counters, pending badges |
| `asap` | teal | `#94e2d5` | asap bursts |
| `pending` | surface2 | `#585b70` | `…` placeholders, waiting text |
| `user_text` | text | `#cdd6f4` | user prompt body |
| `user_bg` | surface0 | `#313244` | user prompt background block |
| `ai_text` | subtext1 | `#bac2de` | assistant body text |
| `header_icon` | sapphire | `#74c7ec` | the jcode icon and mascot |
| `header_name` | peach | `#fab387` | the `jcode` wordmark |
| `header_session` | text | `#cdd6f4` | session/client rows |
| `success` | green | `#a6e3a1` | success, additions |
| `warning` | marigold | `#f9e2af` | warnings, version mismatch |
| `error` | red | `#f38ba8` | errors, deletions |
| `info` | blue | `#89b4fa` | informational lines |
| `border` | surface1 | `#45475a` | rules and box borders |
| `selection_bg` | surface1 | `#45475a` | selected overlay rows |

Backgrounds are the one place `mocha` deliberately *adds* warmth rather than
reusing the runtime base: the composer border and user-block background come
from the surface ramp, and the icon/wordmark come from the same peach accent as
the caret so the launch banner reads as one object instead of a control panel.

Catppuccin's background ramp (`base` `#1e1e2e`, `surface0` `#313244`,
`surface1` `#45475a`, `surface2` `#585b70`) is reserved for backgrounds and
rules only. It never becomes a text color, because that is how "dim" stops
reading as low-contrast-aesthetic and starts reading as invisible.

## The one accent rule

Peach is spent in exactly one place per view. The composer caret gets it while
the user is typing. The launch banner gets it when no message exists yet. The
`›` caret in the transcript gets it while a prompt is nearby in view. Mauve
exists for secondary emphasis and nothing else; if a design decision needs both
accent and secondary in one span, the design is wrong, not the palette.

## Layout contract

Four surfaces, each with one job. Everything else is the transcript.

### 1. Launch banner (replaces the stacked startup header)

```
  🐹 jcode                     <- icon in sapphire, wordmark in peach
  Juno · v1.5.0                 <- only while a self-dev build runs
  nvidia/nemotron-3.5-super…    <- provider · model
  ~/Projects/selfDev           <- cwd
```

Three content lines, one blank separator, no `/model` hint text, no account
router block, no MCP/skills inventory. The inventory still exists; it lives in
the info widget, which is where it was least intrusive before.

### 2. Rounded composer

```
╭──────────────────────────────────────────────╮
│ ❯ type here                                  │
│                                              │
╰──────────────────────────────────────────────╯
```

- Border in `border` (surface1), background transparent so the terminal's real
  background shows through, as today's `Reset`-based cells do.
- Caret in peach while the line is non-empty, `overlay0` while empty.
- Prompt-number prefix is gone: no `4›`, just `❯`.
- Hint lines (shell mode, `Ctrl/Cmd+Enter to queue`, new-session armed) are
  emitted *below* the box in `dim`, one line, never two.
- Suggestions render as an overlay pass underneath the box, as they do today.

### 3. Status line

One line under the composer: `~/Projects/selfDev  ·  47k/1.0M  ·  4% used  ·
$0.00  ·  provider  ·  Model  ·  medium`. Same data as today's status bar, one
row shorter, all `dim` except the accent-colored cwd.

### 4. Transcript rows

- **User turns**: full-width `user_bg` block with a `│` gutter bar in `user`,
  no `N›` number prefix, a one-space left inset. Continuation lines of the same
  turn get the same background so the block is a block, not a striped hint.
- **Assistant turns**: unchanged markdown on the terminal background.
- **Tool rows**: one compact line per completed call —
  `● Read src/main.rs`, past-tense verb in `tool`, argument in `dim`. Running
  calls keep the spinner and peach accent they have today.
- **Meta rows** (await notices, completion reports): `  ` inset, `dim`.

### Overlays

Slash palette, permission prompts, model picker, and session picker keep their
current structure and keybindings. They gain the same rounded-box border, the
same selection background (`selection_bg`), and their accent-highlighted row
moves from mauve to peach so one accent is one accent.

## Info widgets

The Overview panel, todo card, swarm cards, usage bars, and the floating panels
keep their content and limits. They are recolored through the same role
substitution (`tool`, `dim`, `border`, `selection_bg`), which is what makes this
a preset rather than a rewrite: the widget code does not change, only the tokens.

## Non-goals

- No new keybindings, no new commands, no removed commands.
- No change to the default theme, the light-mode adaptation pass, or the
  `/colors` machinery.
- No change to transcript content or wrapping behavior.

## Implementation order

1. `crates/jcode-tui-style/src/theme.rs`: add `pub const MOCHA: &[(Role, &str)]`
   role to hex pairs; export `mocha_preset() -> Palette`.
2. `/theme` command parsing: `mocha` selects the preset; anything else is
   rejected with the current unknown-theme behavior. Store the choice in
   `[display]` as `theme_palette = "mocha"` (a sibling of `theme`, which stays
   the light/dark *mode* setting).
3. `crates/jcode-tui/src/tui/theme_detect.rs`: when `theme_palette` is set,
   overlay the preset's overrides on top of the configured palette so user
   `[display.colors]` edits still win.
4. Banner + composer + transcript restyle gated on the preset being active
   (`jcode_tui_style::mocha_active()`), so the default layout is untouched.
5. Recolor the info widgets by role only; no widget logic changes.
6. Verify: `selfdev build-reload`, then before/after screenshots.

## Verification

- `default_palette_is_frozen` still passes (defaults untouched).
- `config_template_documents_colors` still passes.
- Mocha applied in a synthetic screenshot: border visible on base, user block
  distinguishable from the assistant background, caret accent matches between
  banner and composer.
- `/theme mocha` then `/colors reset` returns the TUI to the default look.