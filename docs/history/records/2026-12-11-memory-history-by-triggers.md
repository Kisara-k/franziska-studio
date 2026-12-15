---
id: 2026-12-11-memory-history-by-triggers
title: The history of memory is a table filled by triggers, and recent replies are kept in memory only
date: 2026-12-11
kind: decision
summary: M18 as built; SQL triggers keep replaced and removed wording, the last 20 replies keep their prompt in memory, and a removed memory was found to be answered from its kept conversation.
tags: [memory, history, sqlite, workings, ui]
decided-by: agent
related: [2026-12-10-history-of-memory, 2026-12-10-personal-use-open-workings]
commits: [f2513ab, 728663f]
---

# The history of memory is a table filled by triggers, and recent replies are kept in memory only

## Context
The owner asked for a history of what the character remembers and writes (R13) and for the
internal workings in Franziska Studio (R18). The [plan](../../plans/m18-open-workings.md) compared
Git, text files, an event log and a small SQLite table, and chose the table. The owner said to
proceed on 2026-12-11.

## Decision
- **History**: table `history` (migration 008), filled by eight SQL triggers on `memories`,
  `memory_profile`, `topics` and `journal`. No write path changed, and a new write path is covered
  without knowing about it. Only `history.list` and `history.erase` touch the table; neither is a
  tool, so recall and learning never see it.
- **Replies**: `trace.rs` keeps what each of the last 20 replies was first sent, the tools offered
  and the operations it ran, in `Core::traces`. Nothing is written to disk. A deleted chat takes
  its replies along.
- **Placement** (the question DESIGN.md left open): Studio gets one section, C15 Workings. Memory,
  rules and their runs stay in P11 and P12 in Franziska; Workings links to them.

## Departures from the plan
- `history` has a `label` column: a removed topic or journal entry would otherwise have no name.
- A journal entry begun within the last ten minutes records nothing, beside the planned rule for
  repeated saves. Without it every new entry left its first typed fragment in the history.
- Two operations for replies, `trace.list` and `trace.get`, where the plan named one.
- A memory replaced by learning (`superseded`) is recorded as replaced, beside its successor.

## Consequences
- Erasing a history entry does not erase a removed memory's own row: that row is what stops it from
  being learned again (`memory::blocked`). The erase dialog says so.
- "Delete source" leaves no copy: `op_delete_source` clears the history of the entry and of what
  was learned from it (changed the same day; first it kept the text like any deletion).
- The app-written profile is dropped after every removal or correction (`forget_from_profile`), so
  each of those also records the profile as removed.
- A reply that fails before a prompt exists (no provider configured) has nothing to look into.
- The prompt of a private chat's reply is kept like any other until restart or until the chat is
  deleted.

## Finding
[verified, live, dev build, 2026-12-11] After a memory was removed with `memory.remove`, a new chat
still answered it: the prompt held the two messages of the kept source conversation, found by
recall of past chats. The reply's entry in Workings showed this. It predates M18 and is not caused
by the history; it is I45 in [ISSUES.md](../../ISSUES.md), and S20 stays partial for it.

## Verification
`pnpm verify` passed on 2026-12-11 (57 Vitest, 185 Rust tests, 2 ignored). Live in the dev build
through `scripts/devtools.mjs` and `scripts/say.mjs`: remembering through the character, correcting
and removing through operations, the three history entries, the two replies with prompt and
operation, erasing one entry through the dialog, Escape on "Erase all".

## Owner's direction, same day
After seeing the first version the owner said: M18 is for visibility, not for changing behavior;
visibility matters most where it gives control; the Studio section is for somewhat expert use and
must not be cluttered or showy, nor cut down arbitrarily. What followed:
- **I45 is accepted, nothing changed.** "Remove" takes the derived item and keeps its source, as its
  own result text says; "Exclude" and "Delete source" keep a subject out. Recall of past chats is
  unchanged.
- **Workings was reduced** to the shared record list. Gone: the explanatory paragraphs, the empty
  states with icons, the "Before / Now" grid with a filler for removed items, the status mark on
  a finished reply, the card of general links. Added, because they lead to a control: Open on a
  history entry, and on each operation a link to where what it touched is managed.
- **Rejected by the assistant, not the owner:** a bare table without the application's record
  style (the first reaction to "no clutter"); the owner asked for proportion instead.
