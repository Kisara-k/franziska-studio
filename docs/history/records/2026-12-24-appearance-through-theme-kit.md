---
id: 2026-12-24-appearance-through-theme-kit
title: The look comes from theme-kit, with an Appearance section in Studio
date: 2026-12-24
kind: decision
summary: Every window is drawn with the shared library's tokens and follows one Appearance panel; the first look stays green glass, with mint primary buttons.
tags: [design, appearance, windows, library, ui]
decided-by: agent
related: [2026-12-22-models-through-the-shared-library, 2026-12-10-franziska-and-studio-start-separately]
---

# The look comes from theme-kit, with an Appearance section in Studio

## Context
The application had one fixed dark look and its own switches, segmented controls and dialogs beside
the browser's lists, date and time fields. The library's glass look was taken from here. The owner
approved the change as a whole: "Then take these into the library and make the changes in the other
applications as well." (2026-12-24). The choices below are the agent's.

## Decision
theme-kit 4.0.0 is copied in unmodified, in Rust and web. `theme-kit.json` holds the first look.

| What | Before | Now | Why |
|---|---|---|---|
| Appearance setting | None | Studio, Appearance (C17): the library's panel | One look per owner, in all applications |
| Colors, sizes, corners, durations | Own tokens, some raw values | `--t-...` and `--ui-...`; own values only as `--app-...` | Every setting reaches every screen |
| Light mode | None | Every window | Part of the panel |
| Primary buttons, switches, checks | Darker green with white | The accent, mint with dark text | A pinned green would ignore the accent setting |
| Lists, date, time, number, sliders | Drawn by the browser | The library's fields | Same look and keyboard behavior everywhere |
| Dates and times in fields | 12/24/2026, 10:00 PM | 2026-12-24, 22:00 | The library's fields have this one form |
| Task estimate | Empty for none | 0 for none | The number field has no empty state |
| Status marks | Chip | Badge | In the library a chip is something to press |
| Day and length choices | Small buttons | Chips | Same |
| Tooltips | The browser's | The library's; the navigation has them only when it shows icons alone | They repeated the visible name and covered the next entry |
| Button "Appearance" on Character | Opened Character Setup | "Character Setup" | Appearance now names something else |
| Orb motion "System" | Followed Windows | "Automatic": follows Animations, which can follow Windows | One switch for motion |
| Enter in a dialog | Pressed the main button at once | After the field has saved its text | A typed time was not saved yet |
| Window background | Fixed dark | Follows the look, from the first paint | No dark flash in light mode |
| Backup | Database and character folder | Also `appearance.toml` | N6: a backup covers all settings |

The six see-through windows keep no page background (`data-see-through`, set before the first
paint). The character artwork, its shadow and the red close button are the same in every look.

## Alternatives considered
- Keep the old green for primary buttons with a pinned role: the accent setting would not reach them.
- A Tauri command of its own for the library: the application has one command, so the panel uses
  the operation `theme.ui`, which is not offered to the character.
- Convert the Models page's lists too: it is a copy of agent-kit. It gets colors and corners through
  its variables, and its lists stay the browser's, styled.

## Evidence
Test build, seen on 2026-12-24: the main screens in dark and light, and a selection with corners
0 and 20, borders 0 and 100, transparency on and off, more contrast, and animations off. A change
reached all open windows; started in light mode, the page had its light background before any script
of the application ran. Not seen: Windows transparency effects on, other display scales.

## Consequences
New screens use the library's controls and tokens. Faults in the library are fixed there and copied
again. Presets are shared with the owner's other applications and are not part of a backup.
