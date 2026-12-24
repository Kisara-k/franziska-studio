---
id: 2026-12-24-shared-values-as-the-library-has-them
title: Shared values stay as the library has them, on the Models page too
date: 2026-12-24
kind: decision
summary: This application no longer changes theme-kit's text size, dialog width, badge or field spacing, and the Models page of agent-kit 0.2.0 is drawn with the library's controls without styles from here.
tags: [design, appearance, models, library, ui]
decided-by: owner
owner-words: '"Keep the library as is and consistently apply it to all applications." (2026-12-24)'
related: [2026-12-24-appearance-through-theme-kit, 2026-12-24-status-colors-from-theme-kit, 2026-12-22-models-through-the-shared-library]
---

# Shared values stay as the library has them, on the Models page too

## Context
The owner on the shared library: "Keep the library as is and consistently apply it to all applications." and
"give the models page the shared controls as well" (both 2026-12-24). This application still changed some
shared values for all its windows. No record showed that the owner had chosen them.

## Decision
The owner set the rule. Which values fall under it, and the replacements, are the agent's choice.

| What | Before | Now | Why |
|---|---|---|---|
| Text size | The library's, 4% larger | The library's | The same in every application |
| Dialog width | 440 px | The library's 560 px | The same |
| Badges | Own gap and no wrapping | The library's; the gap beside the lock of "Private" is set in the chat header only | The library's badge has no gap for an icon |
| Planner, week | Seven columns from 1001 px of window width | From 1131 px, two columns below | A badge wraps now, and the free time of a day did not fit a narrower column |
| Space between a field and its label | 5 px | The library's 4 px | The rule also reached the Models page |
| Models page | Browser lists, colored and shaped from `tokens.css` | agent-kit 0.2.0 with theme-kit's controls; this application sets only the page width | The same page everywhere |

agent-kit goes from 0.1.2 to 0.2.0. Its history changes (`Origin::Agent`, `Merge::Items`, the rollback file)
need nothing here: this application does not use the library's change journal.

## Consequences
`src/design/tokens.css` holds only `--app-*` values. The rules for bare headings leave out `.ak-models`.
