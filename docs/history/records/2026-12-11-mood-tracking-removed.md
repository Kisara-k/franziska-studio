---
id: 2026-12-11-mood-tracking-removed
title: Mood tracking is removed; the journal, habits and what helped stay
date: 2026-12-11
kind: decision
summary: The owner removed the mood, energy, stress and sleep check-ins and kept the journal and habits; the Wellbeing module switch goes, and what helped moves under Personal.
tags: [wellbeing, scope, modules, data]
decided-by: owner
owner-words: "For now, simply keep the journal and habit tracker but remove the mood tracker." (2026-12-11)
supersedes: [2026-12-01-wellbeing-kept-journal-memory-next]
related: [2026-12-01-two-modules, 2026-12-01-journal-memory]
commits: [1a3e8b1]
---

# Mood tracking is removed; the journal, habits and what helped stay

## Context
The owner asked what removing the journal and the manual trackers would cost, with a later move to
Engram or Chronicle in mind. What it costs in capability: the journal feeds memory and answers about
a period, and habits and state give the character context to connect.

## Decision
- By the owner: "for now", keep the journal and the habit tracker and remove the mood tracker.
  Moving any of it to another application is not a requirement at this stage.
- Read by the assistant: the mood tracker is the whole check-in (mood, energy, stress, sleep and its
  note). "What helped" was not named, so it stays, under Personal.
- The Wellbeing module held only check-ins and what helped, so its switch is removed, and with it
  the mechanism of a module being part of another. `checkin.outcome` and `checkin.what_helped` are
  now `outcome.record` and `outcome.list`.
- The character still listens, remembers what is said about a bad day and offers a lighter plan;
  those rest on the conversation and on memory.
- From the superseded record, the rejections of mood scores, emotion classifiers and voice tone
  still hold.

## Evidence
- `pnpm verify` passed (57 Vitest, 182 Rust tests and 3 in the launcher, 2 ignored).
- In the dev build Today, Reflection, Habits, Reviews, Modules and Workings showed no check-in and
  kept their other content; no live model was used.
- The dev and test databases were converted in place (`checkins` dropped); each profile folder keeps
  `franziska.db.before-mood-removal`. The dev copy holds the one check-in there was.

## Consequences
- A briefing and a break suggestion no longer mention how the user is.
- Restoring an older backup brings back an unused `checkins` table, which nothing reads.
