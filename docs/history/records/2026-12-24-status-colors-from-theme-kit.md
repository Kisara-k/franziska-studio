---
id: 2026-12-24-status-colors-from-theme-kit
title: Errors, warnings, success and information have the kit's colors
date: 2026-12-24
kind: decision
summary: theme-kit 5.0.0 holds one value for each color with a meaning; every window refers to them, the close button and the orb's error included.
tags: [design, appearance, windows, library, ui]
decided-by: owner
owner-words: '"those should be unified and editable." (2026-12-24)'
related: [2026-12-24-appearance-through-theme-kit]
---

# Errors, warnings, success and information have the kit's colors

## Context
The owner on the colors for errors and warnings: "those should be unified and editable. Don't call it red. Instead, call it like what it's
used for. ... if I think that okay, I don't really like red, I should be able to tell you to just change the
value in the that one CSS, and it's you no longer see that red thing anywhere." (2026-12-24)

## Decision
theme-kit 5.0.0 is copied in and these refer to its tokens. The agent's choices:

| What | Before | Now | Why |
|---|---|---|---|
| Close button under the pointer | Own red | `--ui-danger-fill` | One value for all applications |
| The orb when an operation fails | Fixed orange | `--ui-danger`, read at that moment | It means an error |
| Finished steps and jobs, notices that something worked | The accent | `--ui-success` | They mean success, whatever the accent is |
| Studio's name in the title bar, events in the week | The warning and information colors | `--app-studio-name`, `--app-event-bg`, same look | They only tell things apart |
| Task estimate | 0 for none; removing one had no effect | Can be empty; 0 sent to `task.update` clears it | The library's number field can be empty now |
| Date fields, text areas, info badge, Enter in a time field | Own rules beside the library's | The library's | Fixed there |

A time typed without a colon (930) needs Enter twice in a dialog: the first completes it, the second saves.

## Consequences
Changing `--ui-danger-color` at the top of `src/theme-kit/ui/tokens.css` changes every error in every window.
The orb's other colors are artwork and stay.
