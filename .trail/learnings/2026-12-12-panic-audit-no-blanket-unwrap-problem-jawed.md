---
title: "Panic audit: no blanket unwrap problem, fix only reachable sites"
author: Jawed-lol
date: 2026-12-12
branch: master
id: l-b65e37bb
scope: repo
status: active
src: agent
touches:
  - CONTRIBUTING.md
  - crates/jcode-base/src/prompt_tests.rs
  - crates/jcode-base/src/auth/account_store.rs
  - crates/jcode-base/src/mcp/manager.rs
  - crates/jcode-tui/src/tui/app/commands_cloud.rs
---

## Decided
The repo has ~10,464 raw `.unwrap()`/`.expect()` hits but the overwhelming
majority are test code. After stripping `#[cfg(test)]` blocks and `tests*`
paths, the production set is ~25 sites. Four were genuinely reachable and were
replaced with handled errors in commit 55d167093:
- `crates/jcode-base/src/auth/account_store.rs:104` `path.file_name().unwrap()`
  inside a `?`-returning function, so an odd store path panicked instead of
  erroring. Now `anyhow::bail!`.
- `crates/jcode-base/src/mcp/manager.rs` two expects that unwrap an MPSC
  `Receiver`/`Sender` out of a contended `connecting` map slot
  (waiter path returns the watcher message, leader path returns `Ok(())` so a
  second task cannot double-connect).
- `crates/jcode-tui/src/tui/app/commands_cloud.rs:245`
  `app.pending_cloud_handoff.as_ref().unwrap()` now early-returns a system
  message.
The remaining sites are either documented invariants whose `expect` message
explains the condition, static `include_str!` data, or build-time schema checks.

## Tried and ruled out
A repo-wide sweep converting every unwrap. It is not worth the churn or the
review cost, because almost every hit is inside `#[cfg(test)]`.
`trail ask` for the panic audit. The ranked result returned an unrelated mermaid
render path when the query mentioned generic words like "panic", so ripgrep plus
a Python script that strips cfg(test) regions was used instead.

## Watch out
`cargo test -p jcode-base --lib auth::` has 4 pre-existing failures that touch the
real HOME account store
(`auth::codex::tests::multi_account_active_switch_works`,
`auth::oauth::tests::basic::save_claude_tokens_preserves_existing_account_metadata`,
`auth::oauth::tests::basic::save_claude_tokens_updates_fox_without_touching_otter`,
`auth::tests::claude_rejected_refresh_readiness_matches_full_fast_and_model_routes`).
They fail identically with or without local edits, so treat them as baseline
noise rather than a regression. Run tests with an isolated `JCODE_HOME` if you
need them green.
