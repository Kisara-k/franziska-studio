---
status: proposed
milestone: M18
updated: 2026-12-10
---

# M18: open workings

A light history of what the character remembers and writes (R13), and a look into how it replied, in
Franziska Studio (R18). Gate: S20, S38, S50.

The split into Franziska (agent window) and Franziska Studio (settings, management and inspection) is
separate work in progress. M18 takes it as given; T3 waits until it is merged.

## Choice: how the history is kept

**A small SQLite table that keeps only text that was replaced or removed.** The current text is
already in its own record, with the date it was added, so an addition stores nothing.

| Option | For | Against, here |
|---|---|---|
| **SQLite table of replaced text** (chosen) | Saved with the change itself; in every backup already; erasing is one delete; no dependency | Viewed only through the application |
| Git beside the database | Diffs and browsing for free | A second copy to export, back up and keep in step; erasing means rewriting its history |
| Memory as text files in Git, replacing the tables | Memory readable and editable as files | Search by word and meaning still needs the database as an index, so two stores to keep in step |
| A full event log | Can rebuild any past state | Stores far more than is asked for |

What the choice rests on:
- **Letta** commits agent memory to Git
  ([docs](https://docs.letta.com/letta-agent/concepts/memfs),
  [reasons](https://www.letta.com/blog/context-repositories)), but its memory is files that several
  agents edit at once and merge. Here one process writes short rows.
- **Claude's managed memory** keeps versions with an option to blank one, not Git
  ([docs](https://platform.claude.com/docs/en/managed-agents/memory)). **mem0** keeps a SQLite table
  of old and new text (reported, [docs](https://docs.mem0.ai/api-reference/memory/history-memory)).
- **ai-memory** (files in Git, SQLite as index) names the price: no transaction spans both
  ([design](https://github.com/akitaonrails/ai-memory/blob/main/docs/design-decisions.md)).
- **The reference projects**: Sentient marks facts as superseded in SQLite and keeps the previous
  text; N.E.K.O keeps an event log, for crash recovery that SQLite already gives.
- **Measured here, 2026-12-10**: all 11 memories in the dev profile hold 577 characters. A hundred
  one-line edits through the `git` program took 24 s and left 328 files (170 KB).
  A library in place of the program would be faster, but is one more dependency.

Git fits better if the character ever changes the application's own files
([direction](../directions/agent-extends-application.md)); that is a separate choice.

## Design

**History.** One table, `history(id, at, kind, item_id, change, text)`, where `change` is replaced or
removed and `kind` is memory, profile, topic or journal. Plain SQL triggers fill it, so no existing
write changes. They fire only when the wording changes or a record is removed; repeated saves of one
journal entry within ten minutes keep only the wording before the first.
- `history.list` and `history.erase`, neither offered to the character. Nothing else reads the table.
- No retention rule: at ten changes a day it grows by well under 1 MB a year.

**A look into a reply.** The thread already stores the operations a reply ran, with inputs and
results. What is missing is the prompt it was given. The core keeps that for the last 20 replies **in
memory only**: nothing is written to disk, and it is gone after a restart.
- `trace.get`, not offered to the character.

**Studio** gets one section, Workings:
- *Memory history*: what was replaced or removed, newest first, beside what it says now; Erase.
- *Replies*: the last ones, each with its prompt and operations.

Jobs, rules and learning already have their own views and controls; Workings links to them.
Franziska's window gets nothing new.

## Tasks

| Id | Task | Needs | Files | Done when |
|---|---|---|---|---|
| T1 | History | | new migration, new `history.rs` | Tests: correcting, replacing, removing and deleting each keep the old text once; adding keeps nothing; erase works; a removed memory stays forgotten; no history operation is a tool |
| T2 | Prompts of recent replies | | `agent/mod.rs`, `core.rs` | Tests: kept for finished, failed and stopped replies; never more than 20; gone when the chat is deleted |
| T3 | Workings in Studio | T1, T2, split merged | new `src/config/Workings.tsx` and its entry in the section list | Seen in the dev build, empty and filled |
| T4 | Gate and documents | T3 | docs | `pnpm verify`; S20, S38 and S50 run live |

In order, one worker.
