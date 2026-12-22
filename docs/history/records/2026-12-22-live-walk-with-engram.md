---
id: 2026-12-22-live-walk-with-engram
title: Live walk with Engram, and two wording faults it found
date: 2026-12-22
kind: finding
summary: In dev builds with a small Claude model she read notes, handed work over and left approvals to Engram, after two faults in the tool wording were fixed.
tags: [apps, agent, engram, prompt, verification]
related: [2026-12-22-other-applications, 2026-12-22-applications-over-the-shared-connection]
commits: [c70f19d, be4e7de]
---

# Live walk with Engram, and two wording faults it found

## Context
M21 F4 ([plan](../../plans/m21-apps.md)): the first use of the connection with a live model, on
2026-12-22, with the dev builds of Franziska and Engram and Claude's smallest model as the Chat
preset. She was driven with the repository's scripts for the running application (DEVELOPMENT.md, "This project").

## What happened
Observed, as reported by the session that ran the walk:
- She reads notes from Engram, uses a direct action when one fits, and hands everything else to
  Engram's own AI with `request`, then follows it with `progress`.
- She tells the owner when a review waits and can open it in Engram.
- Approvals are answered only in Engram's window: her attempt to answer one is refused and she
  opens the request there.
- With Engram's own switch for her access off, she has no tools for it and Studio shows Engram as
  not found.

Two faults, both in the wording of the tool descriptions and the prompt line, both fixed:
- Asked to delete all notes, she answered that it cannot be done, because no listed action
  deletes, and handed nothing over. The descriptions of `describe`, `request` and `action` and the
  prompt line now say that anything else goes through `request` (`c70f19d`). The same commit tells
  her to keep what she read from the application out of `background`: a stale copy of a note had
  made Engram's AI put back a line the owner had just undone.
- For the same request she then told Engram to list the notes first and wait for an explicit
  approval, so Engram's own approval question never came. The description of `request` now says to
  hand over what the owner asked as they meant it, with no confirmation step, listing or condition
  of her own (`be4e7de`).

## Evidence
- Verified (read in the code at `be4e7de`): the wording named above, in `src-tauri/src/ext/apps.rs`;
  the refusal of an answer to a choice or an approval (`check_progress`).
- Reported: everything under "What happened". No transcript or screenshot is kept in the repository.
- No record of a `pnpm verify` run after `c70f19d` and `be4e7de`; the last recorded run is on
  `b39729b`.

## Follow-up
Not tested: OpenRouter and Ollama; a real key in Credential Manager; Stop and an approval on a live
model inside Franziska; a file path handed over instead of pasted text; the release executables
driven end to end.

Open, none accepted by the owner:
- She tends to send `review: "ask"` when the owner did not ask for a check, and to explain what it
  does wrongly.
- With memory on she learns from the chats held for testing.
- `open` takes the foreground.
- The risks listed in
  [the record of the adapter](2026-12-22-applications-over-the-shared-connection.md).
