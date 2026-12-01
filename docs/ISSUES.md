---
updated: 2026-12-01
---

# Issues found in use

The working list for evolving through use ([PLAN.md](PLAN.md), "Outside the milestones"): what breaks, annoys or could be better once the
application is in regular use. It is a list of observations, not a plan and not requirements;
required behavior stays in [SPEC.md](SPEC.md), and a fix that involves a real decision gets a
history record.

## How to use it
- Add one line when something is noticed while using a build: what happened, where, and the build
  or commit. Describe what was observed, not the fix.
- Class: **blocking** (wrong behavior, lost or wrong data, a security problem): fix at once, before
  other work. **important** (the same friction more than once): schedule. **refinement**
  (would be nicer): batch.
- Measure before a large rewrite: record the number that shows the problem here first.
- When use contradicts the design, change the design document, with the owner's agreement where it
  changes required behavior.
- A fixed line moves to Closed with the commit. Lines are not deleted.

## Open
| Id | Class | Observed | Where | Since |
|---|---|---|---|---|
| I1 | important | A break suggestion counts a window left in front as activity; nobody need be at the keyboard. Not yet seen in use, known from the code. | `ext/activity.rs` sample, `ext/automations.rs` stretch | 2026-12-01 |
| I2 | refinement | Reflection still asks the core for check-ins when Wellbeing is off; they are not drawn, but the read happens. | `src/main/Personal.tsx` `JournalWellbeingPage` | 2026-12-01 |
| I3 | refinement | A notification from an automation carries a link to its rule that the notifications panel does not follow. | `src/app/Panels.tsx` | 2026-12-01 |
| I4 | refinement | An automation runs at most a fixed set of five operations; wanting another one means a code change. Wait for a real request. | `ext/automations.rs` `RULE_OPERATIONS` | 2026-12-01 |
| I5 | important | `main` is ahead of and behind `origin/main`; not investigated. Nothing has been pushed since. | Git | 2026-12-01 |
| I6 | refinement | With support set to "advise", a message about a bad day got only acknowledgement and a question, the same as "listen". A practical question did get advice. | `persona.rs` `support_text` | 2026-12-01 |
| I8 | refinement | The approval card for saving several tasks reads "Create many task needs your approval". | approval card label for `task.create_many` | 2026-12-01 |
| I11 | important | Turning Automations back on lets each event rule act on every focus session or task completed while it was off, five per tick, because rule cursors do not move while the module is off. Known from the code. | `ext/automations.rs` `completed_records`, `capability.rs` `op_set` | 2026-12-01 |
| I12 | important | With a module off, its records cannot be edited or deleted, even by the user (every write is refused). For Activity this also stops the 30-day pruning, which runs only when a sample is taken. Known from the code. | `capability.rs` `check_module`, `ext/activity.rs` `sample` | 2026-12-01 |
| I13 | refinement | A rule whose action runs an operation of a module that is off is not marked as blocked; it fails on every run with a failure notification. Known from the code. | `ext/automations.rs` `blocked` | 2026-12-01 |
| I14 | refinement | With Shortcuts off its configuration section is still shown, and its buttons fail with "turned off". A shortcut bound to an operation of a module that is off fails only when run. Known from the code. | `src/config/UtilitySections.tsx`, `ext/shortcuts.rs` | 2026-12-01 |
| I15 | refinement | Turning Focus off stops a running session before the switch is saved; if saving fails, the session is stopped and Focus stays on. Known from the code. | `capability.rs` `op_set` | 2026-12-01 |
| I16 | refinement | In a private chat that uses memory, with the Memory module off, the character is told it can still use what it remembers, though nothing remembered is given to it. Known from the code. | `context.rs` `mode_note` | 2026-12-01 |

## Accepted
Checked by the owner and left as it is.

| Id | Class | Observed | Why it stays | Accepted |
|---|---|---|---|---|
| I7 | important | With Wellbeing off the character has no check-in tool and no check-in in its context, but it repeated a check-in the user had typed into an earlier chat, found by searching chats. | The switch governs the tracker, not what was said in conversation. | 2026-12-01 |

## Closed
| Id | Class | Observed | Fixed in |
|---|---|---|---|
| I0 | blocking | With Wellbeing off, the latest check-in still reached the character's context and the review. | `2d60cda`, `f063ed2` |
| I9 | important | The Reviews page kept showing a module's section after the module was switched off, until something else refreshed it. | the commit that adds this line |
| I10 | important | The timer widget's pause, resume and stop buttons had no accessible name. | the commit that adds this line |
