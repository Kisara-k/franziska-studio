---
status: active
milestone: M8
updated: 2026-12-01
---

# M8: automations and proactive interaction

Covers R16, R11 (follow-ups, initiative), N4 and the triggered scenarios S33 to S41 that the
scheduler did not yet serve. Requirements stay in [../SPEC.md](../SPEC.md).

## Context
- Verified: the scheduler (`ext/scheduler.rs`) keeps no timers; each tick reads what is due from the
  database. Notifications record an intent once per occurrence id and decide delivery afterwards
  (`ext/notifications.rs`); quiet mode and its schedule exist. The one unprompted reply that exists
  (after a focus session) goes through `agent::start_prompted_turn`.
- Verified: events are forwarded to windows by one emitter; nothing inside the core listens to them.
- Verified: background learning (S38) runs as its own loop once a chat is quiet; it has no
  scheduling policy.

## Settled decisions
1. **Rules are rows, evaluated on the scheduler tick.** No in-core event bus and no workflow
   runtime: an event trigger reads the durable record of what happened (a completed session, a
   completed task) after the rule's cursor. Sleep, restart and a late wake-up stay one code path.
   Rejected: subscribing to emitted events, which loses whatever happened while no process ran.
2. **One run record per occurrence**, written before anything is delivered, with a unique
   occurrence id (`rule:<id>:<date>` and the like). It is the duplicate guard across restarts and
   the history shown in Automations and in Background Operations.
3. **A closed set of triggers and actions**, not a general expression language. Triggers: a time of
   day on chosen weekdays, the first tick of a day, a completed focus session, a completed task,
   prolonged activity, an ongoing topic left idle. Actions: a notification, one listed operation
   with fixed input, the daily overview, the review prompt, a break suggestion, a resume
   suggestion, a follow-up. Rejected: free-form conditions, which nobody asked for.
4. **Authorized scope is the rule as saved.** Only the user saves rules (no rule operation is
   offered to the character), an operation action names one operation from a fixed list of
   reversible ones with its exact input, and a run stores the rule's revision. Changing the action
   is a new revision saved by the user, which is the fresh authorization R16 asks for.
5. **Precedence (N4) is the order of the code**: restore review pending, module on, rule enabled,
   unattended-action permission, conditions; then the deterministic action; then delivery policy on
   its notification; then, only for a rule that lets the character speak, initiative, quiet mode
   and a configured model. Quiet mode never stops an operation, and what it held back is not
   replayed later.
6. **Missed time triggers**: fired late within three hours, otherwise recorded as missed and not
   fired. A rule fires only for instants after it was last saved or enabled.
7. **Memory maintenance** gets a window setting (learn only between two times of day) instead of a
   rule: it is a property of the learning loop, and it never notifies.

## Design
- `ext/automations.rs` owns the tables `rules` and `rule_runs` (migration 007), the operations
  `automation.*`, `tick` and `next_deadline`. Module key `automations`.
- It reads other modules through their existing functions (task list, plan, habits, check-ins,
  activity records, topics) and only when that module is on. It writes only through
  `ops::execute` and `notifications::record`.
- The scheduler calls `automations::tick` after focus and reminders, so a session completed in this
  tick can trigger a rule in the same tick. A successful write wakes the scheduler when an event
  rule is enabled.
- Interface: destination P12 Automations in the main workspace (templates, rule editor, enable
  switch, recent runs); a notification kind `automation` with its own switch in C06; the learning
  window in the memory settings; unattended actions in C10.

## Tasks
| Id | Task | Done when |
|---|---|---|
| T1 | Migration 007, rule model and validation, `automation.list/save/delete/set_enabled/runs/templates` | Rust tests for validation and revision |
| T2 | Evaluation: time, day start, events; conditions; run records; missed policy | Tests with an explicit clock, including restart and duplicate ticks |
| T3 | Actions: notify, operation, overview, review, break, resume, follow-up; optional speech | Tests per action, with the stub provider for speech |
| T4 | Policy: module off, rule disabled before dispatch, permission denied, quiet mode, initiative off, failure recorded | Tests for S40 and S41 |
| T5 | Learning window | Test |
| T6 | P12 Automations, settings switches, module map | Type-check, lint, the running application |
| T7 | Documents: SPEC scenario ranges unchanged; ARCHITECTURE "As built"; DESIGN P12 as built; history record | Read through |

Sequential; one writer.

## Status
T1 to T7 are done and verified as stated in
[the decision record](../history/records/2026-12-01-automation-rules.md): Rust tests with an
explicit clock, and P12 in the running dev build (a rule made from the daily briefing template,
run once, reported the real records). Left for the M9 gate, which records scenarios one by one:
S33 to S35, S37 and S39 with a live model for the spoken part; a break suggestion against real
use; a time rule across a real sleep and wake. Not built: a shortcut that invokes a rule (C07).

## Verification
S31, S32, S36 and S42 are already served by the scheduler and stay covered by its tests. S33 to S35,
S37, S39 to S41: Rust tests with an explicit clock and the stub provider, then the running dev
build for P12. Live-model wording of a spoken briefing or follow-up is a separate live check.

## Open questions and risks
- Prolonged-activity and resume suggestions need the Activity module and its opt-in; without them
  the rules stay idle and the interface says why.
- The branch `feat/m14-profiles` also adds a migration numbered 007; whoever merges it later
  renumbers.
