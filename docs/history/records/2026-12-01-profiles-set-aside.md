---
id: 2026-12-01-profiles-set-aside
title: Profiles were built, then kept off main
date: 2026-12-01
kind: decision
summary: Profiles separating chats and memory were built and tested on feat/m14-profiles, then left unmerged: little benefit for one user beyond private chats and the memory switch, and a lasting scope question for every later feature.
tags: [profiles, memory, conversation, architecture, scope]
decided-by: owner
owner-words: "Yes, keep it off of main and appropriately document why we did not include profiles" (2026-12-01)
related: [2026-12-01-chat-memory-modes, 2026-12-01-layered-memory]
---

# Profiles were built, then kept off main

## Context
The owner asked for profiles that separate chats and memory and share everything else. They were
built as M14 on `feat/m14-profiles` (a `profile_id` on chats, memories, exclusions and topics, a
scope rule "the chat's profile, otherwise the active one", a switcher and a Profiles section),
verified with `pnpm verify` and in running builds with a live model, and merged. The owner then
asked whether the complexity was worth it, and on the recommendation decided to keep the work off
`main`.

## Decision
`main` was reset to the M13 merge (`080e1c8`); the profiles work stays on the local branch
`feat/m14-profiles` (tip `9c6d54a`). Fixes found while building it that do not depend on profiles
were applied to `main` again: the orb's dark backing, the instruction that lets background
learning write the short description, the devtools commands that click and type, and the lock
taken twice by an unprompted reply. The topic is recorded in [DEFERRED.md](../../DEFERRED.md).

## Reasons
- **Little benefit for one user.** Private chats, the per-chat memory switch, exclusions and
  removing items already cover keeping something out of memory or out of other chats.
- **The separation would be partial.** Sharing every record except chats and memory, as asked,
  means the character in one profile still sees the journal, check-ins, goals and day of the other.
  That neither separates two people nor fully separates work from personal life.
- **A lasting cost.** Every later feature over chats or memory needs a profile: which profile a
  follow-up, check-in or rule belongs to, what happens to a topic in a profile that is not active.
  A query that forgets falls back to the first profile without any error.
- **Measured size:** about 1,000 lines of code and tests, touching memory, search, background
  learning, conversations and the prompt.

## Consequences
- The dev and test data, already moved to schema 7 by the profiles migration, were taken back to
  schema 6 with a one-time script (the profile column dropped, all chats and memory kept in one
  set; copies of the databases were taken first). The personal data was never opened by a build
  with profiles.
- Migration number 7 on `main` will be whatever comes next; the branch's migration must be
  renumbered if it is ever merged.
- The ids M14, R19, S48 and C13 are reserved for this topic.
