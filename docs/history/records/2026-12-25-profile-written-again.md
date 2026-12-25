---
id: 2026-12-25-profile-written-again
title: A dropped profile is written again from the confirmed memories
date: 2026-12-25
kind: decision
summary: Correcting a memory still drops the written profile at once, and background learning now writes it again after ten quiet minutes without waiting for a new chat.
tags: [memory, privacy, learning, database]
decided-by: agent
related: [2026-12-01-layered-memory, 2026-12-01-journal-memory, 2026-12-11-memory-history-by-triggers]
---

# A dropped profile is written again from the confirmed memories

## Context
Correcting, removing or excluding a memory deletes the profile the application wrote, because it may
say the old thing in words of its own. The code and the Memory page said that background learning
writes it again, but a run started only with a new chat message or journal entry to read, so after a
correction the profile stayed empty until the next conversation. Two more faults were found:
confirming a memory or changing its kind dropped the profile too, though no wording was taken back;
and a correction made while the model was reading a chat was undone, because the profile it then
returned was stored with the old wording in it.

## Decision
- The profile is still dropped at once.
- A row in `memory_profile_due` (migration 009) says that it is to be written again. A run does that
  as one request, from the confirmed active memories only: no chat text, no old profile, no guesses.
  It keeps the rules of the other runs: the learning switch, ten quiet minutes, the time window,
  "Learn now", and the stop after three failures.
- A profile from the model is stored only if no memory changed since the model was asked.
- An answer that cannot be kept (empty, too long, about something excluded) is not asked for again.
- Only a corrected wording drops the profile, not a confirmation or a changed kind.
- The page says why there is no profile and that Learn now writes it at once.

## Alternatives considered
- Keep the old profile until the new one is ready: it would go on accompanying every message.
- Cut out the sentence that matches the old wording: a profile paraphrases, so this misses cases.
- Write it whenever it is absent, without a stored mark: a user with a single journal memory would
  get it as their profile, which [journal memory](2026-12-01-journal-memory.md) prevents.

## Evidence
Rust tests, failing before and passing after; the correction, the page's text and Learn now seen in
the demo build with a scripted model.

## Consequences
- One more small model request after a change to memory, at most one for each quiet period.
- Not checked with a live model: how good the profile is.
- With background learning off, the profile stays empty until the user writes it.
