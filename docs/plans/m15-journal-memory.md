---
status: proposed
milestone: M15
updated: 2026-12-01
---

# M15: help from what the character already knows

Covers the parts of R06, R11 and R13 about journal learning, dated follow-ups and reading the
journal, and S06, S09, S18, S45, S46, S48 and S49. Requirements stay in [../SPEC.md](../SPEC.md).

The wellbeing tracker and its module switch stay as they are. Out of scope: mood scores or an
emotion classifier, stored emotion labels, voice tone, and a reaction each time an entry is saved.

## Context
Read in code on 2026-12-01 (base `main`); nothing was run.
- Background learning (`learn.rs`) reads only the user's chat messages, tracked by a per-chat
  watermark, and fixes eligibility when a message is sent.
- A memory records `source_thread` and `source_excerpt`; it has no other kind of source.
- The character can write a journal entry with approval (the model drafts the text) and cannot read
  one (`journal.list` has no tool).
- `plan.propose` moves or unschedules tasks behind an approval. `task.update` also accepts
  `planned_date` and `planned_time` with no approval by default, and tool input is passed through
  unchecked (`agent/mod.rs`).
- The prompt gives the number of planned tasks and free minutes, not which tasks are planned.
- The follow-up rule picks an ongoing topic only after it has been idle, not on a date.
- Support wording comes before initiative wording in the prompt, and the default initiative says
  "keep to what is asked" (`persona.rs`), the likely cause of ISSUES I6 (not confirmed).

## Settled decisions
1. **The journal is a second source of the existing learner**, with the same checks (grounding,
   exclusions, removed items, supersession). Rejected: a separate journal memory.
2. **Only entries typed by the user are learned** (`source` is manual). What led to a chat-written
   entry was already open to learning from that chat, under that chat's switches, and its text is
   the model's wording. No new setting: the Memory and Journal modules, background learning and its
   time window apply.
3. **A follow-up day belongs to a memory** (`concerns_on`), not to a topic. Memory already has
   remove, exclude and blocking rules; a deleted topic would be recreated on the next read. Rejected:
   topics learned from the journal, and a reminder or task, because a worry is not work (R07).
4. **Deleting follows chats.** Deleting an entry keeps what was learned; "delete source" removes the
   entry and the memories whose recorded source is that entry. After an edit, supersession applies;
   a memory about text since removed stays until the user removes it.
5. **The character cannot change a plan date without approval.** The core refuses `planned_date`
   and `planned_time` on `task.update` from the character; it uses `plan.propose`. Creating a task
   with a date stays as it is: it moves no existing commitment, and several at once are approved.
6. **Offering a lighter plan is prompt guidance**, bounded by the support preference: with "listen"
   only when asked. Initiative "off" still adds no suggestions.
7. **What worked is memory**, plus the "What helped" records when Wellbeing is on.
8. **Reading the journal is a bounded tool**: a date range, newest first, capped, saying what was
   left out and which days have no entry. It needs a chat that may use memory, and omits entries
   written from a chat that is private or no longer exists.

## Design
- `learn.rs`: a batch has a source, chat or journal entry. An entry is ready when it has been
  unchanged for the chat quiet period and the hash of its body differs from the one last learned
  (a title or date change does not count). The hash is that of the text read; nothing is stored if
  the entry changed or went away meanwhile. A run takes a few entries at most, and a long entry is
  split, not cut. The journal prompt gets the entry's date, asks also for coming events, worries,
  and things tried with how they went, may give an item a day, and lists items already removed from
  this entry as not to be proposed again.
- `memory.rs`: `add`, `supersede` and their input take the journal source and the day. A journal
  memory has no `source_thread`. The day must be a real date.
- Data: `journal.learned_hash`, `memories.source_journal`, `memories.concerns_on`,
  `memories.raised_at`. Edit migrations 002 and 005 in place and update the comment in `store.rs`.
- Surfacing: the prompt always includes memories whose day is near, with the day, ahead of the
  ranked ones. The follow-up rule also takes a memory whose day has arrived and sets `raised_at`.
  Without a rule it is mentioned only in conversation, while the day is near.
- `journal.read { from, to }` in `ext/personal.rs`, with the memory-read guard inside the operation
  and in `offered`.
- `ext/mod.rs` and `ext/planner.rs`: the plan line names today's planned tasks.
- `persona.rs`: guidance for capacity ("I barely slept") and "what worked", and support wording
  that holds under the default initiative.

## Converting existing data
Migrations are skipped by count, so edited files never run on an existing database, and learning
would then stop without an error. Before the first run of the new build, a one-off script outside
the application adds the columns to the local, dev and test profile databases. Check by comparing
column sets (`pragma table_info`) with a fresh database. A backup made earlier needs the same script
after restore.

## Tasks
Sequential: they share `persona.rs`, `learn.rs` and `ext/personal.rs`. Each task is one commit with
`pnpm verify` passing.

| Id | Task | Needs | Done when |
|---|---|---|---|
| T1 | Fix I6: reproduce with `scripts/say.mjs`, then make "advise" hold | | A bad-day message under "advise" gets concrete steps and under "listen" does not (S06) |
| T2 | Data changes and conversion of existing databases | | Column sets match a fresh database; existing records are intact |
| T3 | Learn from typed entries; show the source in Personal Memory; "delete source" for entries | T2 | Tests: learned once; body edit re-read; title edit not; chat-written, module off and learning off learn nothing; excluded and removed items do not return; edit or delete during a run stores nothing stale |
| T4 | Memories with a day: prompt and follow-up rule | T3 | Tests: a near day is in the prompt however many newer items exist; the rule raises it once |
| T5 | `journal.read` | | Tests: range, cap, empty days, module off, chat without memory use, private-chat entry omitted |
| T6 | "What worked": learning and prompt guidance | T3 | A strategy written in the journal is offered later with its date |
| T7 | Lighter plan: planned names in context, guidance, refuse unapproved date changes | T1 | Test in the core for the refusal; live, the plan changes only after approval (S09) |
| T8 | Live run of the gate scenarios, then ARCHITECTURE, DESIGN, ACCEPTANCE and a history record | all | Results recorded |

Checkpoints: after T1 (visible fix), after T4 (journal is remembered and followed up), after T7.

## Verification
- Rust tests as listed, then `pnpm verify`.
- Live in the dev profile with a real model: S48, S49, S09, S18, S06, and the private-chat branch of
  S46. Model behavior in T1, T6 and T7 can only be judged live, by a few runs each.
- Not verifiable here: whether this is useful over weeks. Note it in ISSUES from use.

## Risks
- A model may read a day or a worry into a passing remark. Memories stay visible and removable.
- Entry text read by `journal.read` is kept in that chat's history, so deleting the entry leaves
  that copy.
- The model may not offer a lighter plan reliably. If guidance is not enough, record it and decide
  then.

## Review
`architecture-critic`, 2026-12-01, "sound with changes". Adopted, except that task creation with a
date is not restricted (decision 5). The revised plan was not re-reviewed.
