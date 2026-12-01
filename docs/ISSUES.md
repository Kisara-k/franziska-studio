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

## Closed
| Id | Class | Observed | Fixed in |
|---|---|---|---|
| I0 | blocking | With Wellbeing off, the latest check-in still reached the character's context and the review. | `2d60cda`, `f063ed2` |
