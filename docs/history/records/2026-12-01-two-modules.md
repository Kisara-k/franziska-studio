---
id: 2026-12-01-two-modules
title: Two optional modules instead of thirteen; the user may change records of a module that is off
date: 2026-12-01
kind: decision
summary: Only Personal (with Wellbeing tracking as a part) and Activity history can be switched off; the rest is always on. Off no longer refuses the user's own changes.
tags: [modules, architecture, ui, activity, wellbeing]
decided-by: owner
owner-words: "Modularize personal (together) and activity, 2 modules, like proposed." (2026-12-01)
supersedes: [2026-12-01-module-switches]
related: [2026-12-01-modularity-assessed, 2026-12-01-wellbeing-kept-journal-memory-next]
---

# Two optional modules instead of thirteen; the user may change records of a module that is off

## Context
Thirteen modules each needed an "is it on?" check wherever they fed a shared place (Today, the
prompt, reviews, the briefing, the scheduler, widgets, hotkeys), about 69 places in all, plus
behavior that existed only for the switches: stopping a running timer, catching up on reminders, the
Planner-needs-Tasks dependency. A survey (ISSUES I11 to I16) found faults only those switches
caused. Activity history had two switches, a module that was on and a permission that was off.

## Decision
- Modules: **Personal** (Habits, Reflection with the journal, Goals, Reviews), **Wellbeing tracking**
  as a part of Personal (on only while Personal is on; turning it on turns Personal on), and
  **Activity history**, which replaces the activity-context permission and is off by default.
- Tasks, Planner, Focus, Reminders, Memory, Shortcuts and Automations are always on.
- A module that is off refuses changes only from the character (`ops::caller_thread`), including
  approvals given before it was switched off. The user may still change or delete its records.
- No presets. Settings in the dev and test profiles were converted in place by a one-off script.

## Alternatives considered
- Keep thirteen switches: rejected, the cost grew with every feature and the combinations could not
  be tested.
- Personal without a wellbeing switch: rejected by the owner, who wants tracking optional. Its
  checks already existed, so keeping them cost nothing new.
- Activity history inside Personal: rejected, it observes the computer and needs its own opt-in.

## Evidence
- Verified: `pnpm verify` passed (20 Vitest, 135 Rust tests, 2 ignored). In the running dev build
  the Modules page, Reflection with wellbeing tracking off and the navigation with Personal off
  behaved as described in ACCEPTANCE S44.

## Consequences
- A new feature is always on unless it captures sensitive data or acts on its own, or it is a part
  of Personal.
- Closes ISSUES I2, I11 to I16: the modules they concerned are always on, or the rule they hit is gone.
