---
id: 2026-12-01-journal-memory
title: The journal is a source of memory; days belong to memories; the character moves a plan only by proposal
date: 2026-12-01
kind: decision
summary: M15 as built. Typed journal entries are learned like chats, a memory can carry the day it is about, task.update refuses plan dates from the character, and the profile is written from chats only.
tags: [memory, journal, learning, planner, automations, persona]
decided-by: agent
related: [2026-12-01-wellbeing-kept-journal-memory-next, 2026-12-01-layered-memory, 2026-12-01-two-modules, 2026-12-01-no-compatibility-before-distribution]
commits: [7f34eb1, 1cb4ac7, a0803d9, 06efafd, eb9e4f9]
---

# The journal is a source of memory; days belong to memories; the character moves a plan only by proposal

## Context
M15 ([plan](../../plans/archive/m15-journal-memory.md)) lets the character use what was already
written down: the journal is remembered and followed up, a bad day gets an offered lighter plan,
what helped before is offered again, and a question about a period is answered from the entries.

## Decision
- **Only entries the user typed are learned** (`source = 'manual'`), by the existing background
  learner and through `memory::add`, so exclusions, removals and duplicates are checked as for
  chats. An entry saved from a chat is the model's wording, and that chat was already open to
  learning. An entry is read once and again when its body changes (`journal.learned_body`); a
  title or date edit is not new text. Everything is asked first and stored afterwards, and only if
  the entry still reads as it did.
- **A day belongs to a memory** (`memories.concerns_on`), not to a topic or a task. A memory about
  a day within two days of today is always in the prompt; the follow-up rule raises one once, on
  its day or the day after (`raised_at`). Learning from the journal makes no topic and no task.
- **Deleting follows chats.** Deleting an entry keeps what was learned; "Delete source" on a memory
  deletes the entry and removes every memory learned from it.
- **The character changes a planned day or time only through `plan.propose`.** `task.update`
  refuses `planned_date` and `planned_time` when a chat calls it, because tool input reaches an
  operation unchecked and `task.update` needs no approval. Creating a task with a date stays allowed.
- **The profile is written from chats only.** See Evidence.
- **Support and initiative.** The advise line names difficult days and asks for concrete steps; the
  default initiative limits other subjects and follow-up questions and no longer says "keep to what
  is asked", which had cancelled advise (ISSUES I6).

## Alternatives considered
- A separate journal memory: a second place to correct and forget. Rejected.
- A reminder or task for a day the user wrote about: a worry is not work (R07). Rejected.
- A day on a topic: a deleted topic would be recreated on the next read. Rejected in review.
- Restricting task creation with a date as well: it moves no existing commitment. Not done.
- Hashing the body to detect change: a dependency for what a string comparison does. Not done.

## Evidence
- `pnpm verify` passed at `eb9e4f9` (148 Rust tests, 2 ignored; 20 Vitest).
- Live, dev profile, `gpt-6-luna`: the rows S06, S09, S18, S46, S48 and S49 of
  [ACCEPTANCE.md](../../ACCEPTANCE.md).
- **Finding, live:** after reading one journal entry the model returned a profile that was one
  sentence about that entry ("They used a ten-minute timer..."), and it replaced the profile. The
  shared instructions ask for a profile "written from everything remembered", which one entry does
  not give. Fixed in `eb9e4f9` with a test.
- **Finding, live:** a strategy was first remembered without when it happened, so it could only be
  offered as "recently". The journal instructions now ask for what it was for, how it went and the
  entry's date; the re-learned memory began "On 2026-11-29".
- **Not as planned:** the walk that "helped a lot" in one entry made no new memory, because a
  similar memory from a chat already existed. That is the duplicate check working.
- The dev and test databases were converted in place (four `ALTER TABLE ... ADD COLUMN`); backups
  are `franziska.db.before-m15` in each profile folder.

## Consequences
- A backup made before M15 lacks the four columns and needs the same conversion after a restore.
- A user who only writes in the journal and never chats gets memories and no profile.
- Text returned by `journal.read` stays in that chat's history after the entry is deleted.
- Whether this is useful over weeks was not verifiable here; it goes to ISSUES from use.
