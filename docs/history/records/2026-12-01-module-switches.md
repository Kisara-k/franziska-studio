---
id: 2026-12-01-module-switches
title: A module that is off leaves the interface, the tools and the schedule
date: 2026-12-01
kind: decision
summary: Module switches gate the whole application, not only the character's tools; data is kept, reads stay possible, writes are refused in the core.
tags: [modules, architecture, ui, scheduler]
decided-by: agent
related: [2026-11-30-modular-monolith, 2026-11-30-operation-registry-and-provider]
---

# A module that is off leaves the interface, the tools and the schedule

## Context
The owner asked for a modular interface in which components can be switched off and the application
stays useful with any subset (R17, S44). Module switches existed but only removed a module's
operations from the character; destinations, widgets and reminders carried on, and remembered items
still reached the prompt with Memory off.

## Decision
- One catalogue in the core (`capability::MODULES`: key, name, what it needs) and two operations,
  `modules.list` and `modules.set`. The switches stay in the `modules` setting.
- Off means: hidden in the interface (destination, sections on Today, widgets, key combinations),
  not offered to the character, absent from the prompt, and no scheduled dispatch. Records are kept.
- The core enforces it: `ops::execute` refuses every operation that is not a read when its module is
  off (`module_off`), whoever calls. Reads stay possible so an open view shows what is there.
- The scheduler filters `tick` and `next_deadline` alike, so an overdue record of a module that is
  off cannot keep the loop awake.
- Turning Focus off stops a running session (the interface asks first). Turning Reminders on marks
  what came due meanwhile as due and reports it in one notification.
- Dependencies cascade: turning a module on turns on what it needs, turning one off turns off what
  needs it (Planner needs Tasks).
- The interface keeps its own map from module to destinations (`src/core/modules.ts`); a link to a
  hidden destination shows how to turn it back on.

## Alternatives considered
- Deleting a module's data when it is turned off: rejected, a switch must be reversible.
- Refusing reads as well: rejected, it breaks views that are still mounted and protects nothing.
- Letting reminders fire silently while hidden: rejected, the user turned the module off.

## Evidence
- Verified: Rust tests `a_module_that_is_off_dispatches_nothing_and_reports_once_when_turned_on`,
  `a_module_brings_along_what_it_needs_and_takes_along_what_needs_it`,
  `with_memory_off_nothing_remembered_reaches_the_prompt`; Vitest `modules.test.ts`.
- Verified in the running dev profile: with Tasks off, Tasks and Planner left the navigation, Today
  kept only its remaining parts, `task.create` was refused with `module_off`, the next-task widget
  window was hidden and returned with the module; the Companion and Everything presets.

## Consequences
- A new module needs an entry in `MODULES`, a prefix in `module_of` and, if it shows anything, a
  line in the interface map.
- A shortcut whose action belongs to a module that is off fails with the `module_off` message.
