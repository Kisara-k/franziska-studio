---
id: 2026-12-02-reference-comparison
title: Compared with eight reference projects, the gaps are small; a registry, model roles and a heartbeat are not taken
date: 2026-12-02
kind: finding
summary: The application already has what the references do for memory, scheduling and speech; fifteen small adoptions are proposed as M16 and twelve larger ideas are rejected with reasons.
tags: [references, agent, memory, automations, character, prompt, planning]
related: [2026-12-01-two-modules, 2026-12-01-automation-rules, 2026-12-01-journal-memory]
commits: [e3556f9]
---

# Compared with eight reference projects, the gaps are small

## Context
The owner keeps read-only checkouts of eight projects as references
(`C:\Dev\Agentic\References\franziska-studio`, outside this repository) and asked which of their
implementations are worth adapting. Four read-only investigations compared them with the code at
`e3556f9`, one each for memory and initiative, the agent runtime, the character and voice, and
personality and modularity.

## What was found
- On memory, recall, corrections, scheduling after a restart, sentence-by-sentence speech and
  the separation of persona from permissions, the application already does what the references
  do, and is ahead on the provenance of a remembered item.
- The real gaps are narrow: a model that repeats a failing tool call is stopped only by the step
  cap; a dropped connection is a failed reply; the prompt has no total budget; unasked remarks do
  not back off when they go unanswered; the character's loop at rest still wakes every frame.
- The proposals, their references and their order are in
  [the M16 plan](../../plans/m16-reference-adoptions.md), status proposed.

## Rejected, so they are not proposed again without new evidence
- A contribution or plugin registry (companion-desktop): internal modules are a decision, and a
  registry is the first step to runtime plugins.
- Separate model roles and constant reflection (OpenAmika), a heartbeat agent turn (moltis):
  extra model calls per turn or at idle.
- Parallel tool calls (moltis): one database connection behind one mutex.
- Evidence decay of memories (N.E.K.O): new signals against the two write paths, while the user
  already curates.
- Always-on voice detection and a playback manager (airi), a settings interface generated from a
  schema (Sentient, moltis), an undo window (Sentient), sitting on windows (Mate-Engine).

## Evidence
- Reference revisions: moltis `8a12400`, N.E.K.O `dc8e16e`, OpenAmika `eaf2a64`, airi `f18ae34`,
  companion-desktop `ec07f7e`, Sentient `e6d599c`, SillyTavern `82b64a4`, Mate-Engine `2c5ea6b`.
- Verified: the symbols the plan names exist at the stated paths in the references and in this
  repository (searched on 2026-12-02).
- Reported: what each reference function does in detail (read by the investigations, not run).
  No reference application was started and nothing was measured.

## Follow-up
- Two groups of the plan (initiative back-off, "allow for this chat") change what SPEC promises
  and wait for the owner.
- SillyTavern and Sentient are AGPL and Mate-Engine is source-available: ideas only.
