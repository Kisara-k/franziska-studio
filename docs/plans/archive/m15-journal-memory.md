---
status: done
milestone: M15
updated: 2026-12-01
---

# M15: help from what the character already knows

Covers the parts of R06, R11 and R13 about journal learning, dated follow-ups and reading the
journal, and S06, S09, S18, S45, S46, S48 and S49. Requirements stay in [../../SPEC.md](../../SPEC.md);
why this milestone exists is in
[the wellbeing record](../../history/records/2026-12-01-wellbeing-kept-journal-memory-next.md).

## Goal
The character saves the owner from re-explaining: what was written in the journal is remembered and
raised around the day it concerns, a bad day gets a proposed lighter plan, what helped before is
offered again, and questions about a period are answered from what was recorded.

Out of scope: changes to the wellbeing tracker or the module switches, mood scores or an emotion
classifier, stored emotion labels, voice tone, a reaction each time an entry is saved, and
removing the "not a medical professional" line from the prompt (`persona.rs` `ground_rules`).

## Context
Read in code on 2026-12-01 at `b95b27b` on `main`; nothing was run. Paths are
under `src-tauri/src/` unless they start with `src/`.

**Background learning** (`learn.rs`)
- `pending` (l. 59) finds normal chats with eligible user messages after their watermark, quiet for
  `IDLE_MINUTES` (10); `batch` (l. 85) takes up to 24 messages or 6,000 characters and cuts a longer
  message (l. 110).
- `learn_thread` (l. 160) sends `INSTRUCTIONS` (l. 115) with up to 20 known memories and the
  profile; it keeps an item only if `similarity(source_excerpt, said) >= 0.6` (l. 227), then
  `memory::add` or `memory::supersede`; it stores nothing if the chat was deleted meanwhile
  (l. 221); then it moves the watermark.
- `INSTRUCTIONS` tells the model to ignore tasks, timers and reminders and never to infer; it has no
  notion of a date.
- `run` (l. 298) gates on `conversation::background_learning_on` (the
  `memory.background_learning` setting), restore suspension, the time window (`in_window`), failure
  and unreachable back-off; `run_threads` (l. 339) runs one job `memory.learn` with progress per
  chat. `start` (l. 429) loops every 60 s. "Learn now" (`memory.learn_now`) ignores idle and window.
- Tests: `learn.rs` from l. 509.

**Memory** (`memory.rs`, `migrations/002_memory.sql`, `006_chat_modes.sql`)
- Columns: kind, content, certainty, status (active, removed, superseded), origin, `source_thread`,
  `source_excerpt`, created/updated, `valid_from`, `superseded_by`. No other kind of source.
- `add(core, AddInput, origin, thread)` (l. 174): `blocked` (l. 135) refuses content similar to an
  exclusion (0.6), a removed item (0.75) or a superseded item (0.9), except for origin `user`; a
  restatement at 0.85 or more updates the existing item and keeps its first source.
- `supersede` (l. 551) hardcodes origin `background`. `guard` (l. 114) refuses writes from a
  private chat or one whose memory switch is off. `op_delete_source` (l. 403) deletes the source
  chat and marks its items removed.
- `for_prompt` (l. 680): profile, `PROMPT_ITEMS` ranked items by `recall::memories`, and the first 5
  open topics. Assembled by `context::for_prompt` (`context.rs` l. 51) only when
  the chat may read memory. Memory is always on.
- Interface: `src/main/Memory.tsx` shows origin, "Open source" and "Delete source" only for
  `source_thread` (l. 110, 136, 211).

**Journal** (`ext/personal.rs`, `migrations/005_personal.sql` l. 38)
- Table `journal(id, date, title, body, source, thread_id, created_at, updated_at)`; `source` is
  `manual` (typed in Reflection) or `conversation` (`journal.write`, drafted by the model "in the
  user's voice", approved by the user). `save_journal` (l. 343) upserts and keeps `source` on edit;
  any edit, also of title or date, sets `updated_at`. Delete is a hard delete (l. 382).
- `journal.list` (l. 369) returns up to 300 full entries and is not a tool.

**Follow-ups** (`ext/automations.rs`)
- Trigger `TopicIdle { days }` (l. 399): the open topic untouched longest, at most one per 20 h
  per rule, occurrence `rule:<id>:topic:<topic id>:<updated_at>`. Action `FollowUp` (l. 739)
  asks for one optional check-in. Tests: `ext/automations_tests.rs` l. 367,
  398.

**Planning** (`ext/planner.rs`, `ext/tasks.rs`)
- Tools: `plan.day`, `plan.next`, `plan.propose` (l. 413 to 424). `plan.propose` takes
  `{changes: [{task_id, planned_date, planned_time?}]}`, an empty date unschedules, is
  `Risk::Confirm`, all or none, revalidated, and expires after 5 minutes.
- `task.update` (`tasks.rs` l. 164, op l. 339) is `Risk::Write`, accepts `planned_date` and
  `planned_time` and needs no approval by default (`capability::gate`). Tool input is passed to the
  operation unchecked (`agent/mod.rs` l. 407 to 417). `ops::caller_thread()` (`ops.rs` l. 88) is
  set when the character calls.
- `summary_for_prompt` (`planner.rs` l. 348) gives the count of planned tasks, free minutes and
  commitments, not task names.

**Support preference** (`persona.rs`)
- `support_text` (l. 23) comes before `initiative_text` (l. 40); the default initiative `low` says
  "Keep to what is asked"; tests (l. 122 to 143) only check that sections differ. ISSUES I6: under
  "advise" a bad-day message got only acknowledgement. Cause not confirmed.

**Data**
- `store.rs` applies migrations by count (l. 47, 54), so an edited migration never runs on an
  existing database, and a backup at version 7 still passes `verify_database` (l. 92). Learning
  swallows SQL prepare errors (`learn.rs` l. 62 to 71), so a missing column stops it silently.
- Profiles in use: dev (`%APPDATA%\studio.franziska.desktop.dev\franziska.db`) and test (`.test`).
  No personal profile exists. Until distribution the application gets no upgrade code
  ([record](../../history/records/2026-12-01-no-compatibility-before-distribution.md)).

## Settled decisions
1. **The journal is a second source of the existing learner**, with the same checks. Rejected: a
   separate journal memory, which would be a second place to correct and forget.
2. **Only entries with `source = 'manual'` are learned.** What led to a chat-written entry was open
   to learning from that chat, under its switches, and the entry text is the model's wording. An
   edited chat-written entry keeps its source and stays unlearned. No new setting: the Personal
   module, background learning and its time window apply. Existing entries are learned
   like new ones (test data only).
3. **A follow-up day belongs to a memory** (`concerns_on`), not to a topic: memory already has
   remove, exclude and blocking rules, and a deleted topic would be recreated on the next read.
   Learning from the journal creates no topics. Rejected: a reminder or task, because a worry is not
   work (R07).
4. **Deleting follows chats.** Deleting an entry keeps what was learned. "Delete source" on a
   memory from an entry deletes the entry and marks every memory whose recorded source is that entry
   removed. After an edit, supersession applies as in chats; a memory about text since removed stays
   until the user removes it.
5. **The character cannot change a plan date without approval.** The core refuses `planned_date`
   and `planned_time` in `task.update` when `caller_thread()` is set, with a message naming
   `plan.propose`. Creating a task with a date stays allowed: it moves no existing commitment, and
   several at once are approved anyway.
6. **Offering a lighter plan is prompt guidance**, bounded by the support preference: with
   "listen" only when asked; with initiative "off" never unasked.
7. **What worked is memory** (kind `experience`), plus `checkin.what_helped` when Wellbeing is on.
8. **Reading the journal is a bounded tool**: a date range, newest first, capped, stating what was
   left out and which days have no entry. It needs a chat that may read memory, and omits entries
   whose `thread_id` is a private chat or a chat that no longer exists.
9. **No hashing dependency.** Change detection compares the body with the body last learned.
10. **Modules** ([record](../../history/records/2026-12-01-two-modules.md)): the journal belongs to
    Personal; Memory, Tasks and Planner are always on. With Personal off, nothing new is learned
    from entries and `journal.read` is not offered, but memories already learned from entries stay
    and are used, as with ISSUES I7. "Delete source" still deletes the entry while Personal is off:
    the user may change records of a module that is off. Lighter plans and follow-ups need no check.

## Design

### Data (T2)
- `journal.learned_body TEXT` (NULL: never learned).
- `memories.source_journal TEXT` (entry id; a journal memory has `source_thread` NULL),
  `memories.concerns_on TEXT` (`YYYY-MM-DD`, NULL when not about a day), `memories.raised_at TEXT`
  (when a follow-up rule raised it).
- Edit `002_memory.sql` and `005_personal.sql` in place; change the comment above `MIGRATIONS` in
  `store.rs` to the rule in the no-compatibility record.

### Learning from entries (T3)
- `pending_entries(core, at, idle) -> Vec<String>`: entries with `source = 'manual'`,
  `updated_at <= at - idle` and `learned_body IS NULL OR learned_body != body`, oldest first, at
  most `ENTRIES_PER_RUN` (5).
- `learn_entry(core, provider, entry_id, cancel) -> Result<Stats, ProviderError>`: reads date and
  body once; splits the body at paragraph breaks into parts of at most `BATCH_CHARS`, one request
  per part; prompt `JOURNAL_INSTRUCTIONS` (below); after the model answers, stores nothing if the
  entry is gone or its body changed; otherwise applies items as `learn_thread` does and sets
  `learned_body` to the body that was read. The grounding check compares with the part sent.
- `run`/`run_threads` take both sources in one job, renamed "Learn from conversations and the
  journal", with progress per chat or entry. Journal learning also needs Personal on.
- `JOURNAL_INSTRUCTIONS`: as `INSTRUCTIONS`, but the text is "a journal entry the user wrote on
  <date>"; also keep coming events, worries and things tried with how they went; an item about a
  particular day gives `concerns_on`, resolved against the entry's date, only when the day is clear;
  the memories already removed or superseded whose `source_journal` is this entry are listed as not
  to be proposed again.
- `AddInput` gains `source_journal: Option<String>` and `concerns_on: Option<String>` (serde
  default, not in `remember_schema`; `memory.remember` may give `concerns_on` later if wanted).
  `add` validates the date, and on a restatement sets `concerns_on` if the new one has it.
  `supersede` passes both through.
- `op_delete_source`: if the item has `source_journal`, delete that entry and remove its items;
  otherwise as now.
- `src/main/Memory.tsx`: "Open source" and "Delete source" also for `source_journal` (open
  Reflection, Journal tab, at that entry); the excerpt reads "You wrote" for journal items; the
  learning section and its job name say "conversations and the journal".
- `src/config/MemorySettings.tsx`: the background-learning label and hint mention the journal.

### Days (T4)
- Near means from 2 days before to 2 days after `concerns_on`.
- `memory::for_prompt`: before the ranked items, a section "Coming up or just past" with active
  memories whose day is near (at most 5, soonest first), each with its day; they are left out of
  the ranked list to avoid repeats.
- Trigger `TopicIdle`: before the topic query, take an active memory whose `concerns_on` is today or
  the day before and `raised_at` is NULL; occurrence `rule:<id>:memory:<memory id>:<concerns_on>`;
  the action sets `raised_at`. The 20 h cooldown applies to both. The rule editor's description of
  the trigger mentions days.

### Reading the journal (T5)
- `journal.read { from, to }` (`YYYY-MM-DD`, to defaults to today, from to 30 days before; at most
  92 days), `Risk::Read`, a tool. Returns `{ entries: [{date, title, body}], omitted, empty_days }`:
  newest first, stops at 12,000 characters of body and counts the rest in `omitted`; `empty_days`
  is the number of days in the range with no entry. Applies `memory::guard_read` (`memory.rs` l. 452, private
  today; make it `pub(crate)`) inside the operation and is added to the `may_read` arm of `offered` (`agent/mod.rs` l. 112).

### Prompt and planning (T1, T6, T7)
- T1: reproduce I6 with `node scripts/say.mjs` after setting support to advise in Configuration,
  Personality; then make the support line hold over the default initiative (likely by ordering or
  wording; confirm before changing). Tests assert that each support value's text is present and
  that initiative "off" still forbids unasked suggestions.
- T6: a line in the ground rules: when the user is stuck or struggling with something, check what
  is remembered about what helped before, and offer it with its date as an option.
- T7: `summary_for_prompt` lists the titles and times of today's open planned tasks (at most 8,
  then a count). A line: when the user reports low capacity, offer to propose a lighter day with
  `plan.propose`, following the support preference. The refusal in `tasks.rs` `op_update`.

## Converting existing data (T2)
A one-off PowerShell script kept outside the repository (scratchpad) that, for the dev and test
profiles: makes a backup copy of `franziska.db`, then runs `ALTER TABLE journal ADD COLUMN
learned_body TEXT` and `ALTER TABLE memories ADD COLUMN source_journal TEXT`, `concerns_on TEXT`,
`raised_at TEXT`, using the `sqlite3` command or a short Rust test-binary. Run with the application
closed, before the first run of the new build. Check: the column sets (`pragma table_info`) equal
those of a database made fresh by the new build (order may differ); record counts unchanged. A
backup made before M15 needs the same script after restore. The commit message of T2 states that
the script was run on both profiles.

## Tasks
Sequential: they share `persona.rs`, `learn.rs`, `memory.rs` and `ext/personal.rs`. Each task is
one commit with `pnpm verify` passing.

| Id | Task | Needs | Done when |
|---|---|---|---|
| T1 | Fix I6 | | Live: a bad-day message under "advise" gets concrete steps and under "listen" does not (S06); tests above; I6 closed |
| T2 | Data changes and conversion | | Column sets match a fresh database; counts unchanged |
| T3 | Learning from typed entries, sources in Personal Memory | T2 | Tests: learned once; body edit re-read; title-only edit not; chat-written entry, Personal off and learning off learn nothing; excluded and removed items do not return; edit or delete during a run stores nothing; long entry split; delete source removes the entry and its items |
| T4 | Days in prompt and follow-up rule | T3 | Tests: a near-day memory is in the prompt with many newer items; outside the window it is not; the rule raises it once and sets `raised_at` |
| T5 | `journal.read` | | Tests: range, default range, cap and `omitted`, `empty_days`, Personal off, chat without memory use, private-chat entry omitted |
| T6 | "What worked" guidance | T3 | Live: a strategy written in an entry is offered later with its date (S18) |
| T7 | Lighter plan | T1 | Test: `task.update` with `planned_date` from a chat is refused, from the interface allowed; live: the plan changes only after approval (S09) |
| T8 | Gate run and documents | all | S48, S49, S06, S09, S18, private branch of S46 recorded in ACCEPTANCE; ARCHITECTURE (memory sources), DESIGN (Personal Memory sources), HANDOFF and a history record for decisions 2, 3 and 5 |

Checkpoints: after T1 (visible fix), after T4 (journal remembered and followed up), after T7.

## Verification
- Rust tests as listed, then `pnpm verify`.
- Live in the dev profile with a real model, by a few runs each for model behavior (T1, T6, T7):
  S48, S49, S09, S18, S06 and the private-chat branch of S46.
- Not verifiable here: whether this is useful over weeks; note it in ISSUES from use.

## Risks
- A model may read a day or a worry into a passing remark. Memories stay visible and removable.
- Entry text read by `journal.read` is kept in that chat's history, so deleting the entry leaves
  that copy.
- The model may not offer a lighter plan reliably. If guidance is not enough, record it in ISSUES
  and decide then.

## Review
`architecture-critic`, 2026-12-01, "sound with changes": the date bypass through `task.update`,
which entries are eligible, removed topics coming back, a due item falling out of the prompt,
re-reading edited entries, deletion wording, the first run and long entries, and migrations
edited in place. All adopted except restricting task creation with a date (decision 5). Its
alternative, dates on memories instead of topics, was adopted. The revised plan was not
re-reviewed.
