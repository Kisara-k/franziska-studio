---
id: 2026-12-10-history-of-memory
title: Long-term memory and the character's documents keep a history
date: 2026-12-10
kind: decision
summary: The owner wants to see how the character's memory and documents changed over time; a Git repository of its own is considered, not chosen.
tags: [memory, history, git]
decided-by: owner
owner-words: "It should be possible to see what the agent previously remembered, what it has added, changed or removed, and how its understanding has evolved over time." (2026-12-10)
related: [2026-12-01-layered-memory, 2026-12-01-journal-memory]
---

# Long-term memory and the character's documents keep a history

## Context
Today the history is partial (read in the code): a removed or replaced memory stays as a marked row,
but correcting one overwrites its text, and the profile and journal entries are overwritten or
deleted in place.

## Decision
By the owner: where appropriate, and without harming performance, long-term memory and written
documents are version-controlled, so that what was remembered before and what was added, changed or
removed can be seen (R13). Git repositories or worktrees are to be considered, apart from the
application's development history.

How it is stored is open; the proposal and its questions are in
[ARCHITECTURE.md](../../ARCHITECTURE.md), "Risks and open questions". Built as part of M18.

## Consequences
- The history is for the owner to read. The character neither uses it nor learns from it, so that
  forgetting (R13) still holds.
