---
title: theme_palette knob in DisplayConfig
author: Jawed-lol
date: 2026-12-09
branch: master
id: l-3c3b8b1d
scope: repo
status: active
src: agent
---

display.theme_palette (String in DisplayConfig) selects an opt-in palette preset because the existing theme field is taken by light/dark/auto and a separate knob keeps the default palette untouched. mocha_layout::is_mocha() gates layout changes, refreshed from init_palette() so it can never disagree with the live palette.
