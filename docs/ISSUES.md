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
- An issue that needs steps to reproduce or a screenshot gets a ticket file in
  [issues/](issues/README.md), linked from its row.

## Open
| Id | Class | Observed | Where | Since |
|---|---|---|---|---|
| I1 | important | A break suggestion counts a window left in front as activity; nobody need be at the keyboard. Not yet seen in use, known from the code. | `ext/activity.rs` sample, `ext/automations.rs` stretch | 2026-12-01 |
| I3 | refinement | A notification from an automation carries a link to its rule that the notifications panel does not follow. | `src/app/Panels.tsx` | 2026-12-01 |
| I4 | refinement | An automation runs at most a fixed set of five operations; wanting another one means a code change. Wait for a real request. | `ext/automations.rs` `RULE_OPERATIONS` | 2026-12-01 |
| I5 | important | `main` is ahead of and behind `origin/main`; not investigated. Nothing has been pushed since. | Git | 2026-12-01 |
| I8 | refinement | The approval card for saving several tasks reads "Create many task needs your approval". | approval card label for `task.create_many` | 2026-12-01 |
| I17 | important | The user was asked to approve saving a journal entry with no text ([ticket](issues/I17-approval-for-empty-entry.md)). | approval before validation; `journal.write` | 2026-12-01 |
| I18 | important | In Planner the time of a planned task reads "09:30 AN": the field cuts off the end ([ticket](issues/I18-planner-time-clipped.md)). | `src/main/Planner.tsx` time field | 2026-12-01 |
| I19 | important | The bin on a journal entry deletes it at once, with no confirmation or undo ([ticket](issues/I19-journal-delete-without-confirmation.md)). | `src/main/Personal.tsx` journal list | 2026-12-01 |
| I20 | refinement | Steps the character took read as rearranged operation names: "What helped checkin done", "Record checkin done", "List task done"; a proposal reads "Renew passport to off the plan". Same root as I8. Seen in `docs/screenshots/m15-lighter-plan-approval.png`. | tool rows and approval text in a conversation | 2026-12-01 |
| I21 | refinement | The six "Use" buttons of the ready-made rules have the same accessible name, so a screen reader or `devtools.mjs click` cannot tell them apart. | `src/main/Automations.tsx` templates | 2026-12-01 |
| I22 | refinement | A journal entry without a title shows its day twice, as the heading and again below the text. | `src/main/Personal.tsx` journal list | 2026-12-01 |
| I23 | refinement | Reviews lists focus time per task including rows of "0 min" and "No task 0 min". | `src/main/Personal.tsx` Reviews | 2026-12-01 |
| I24 | refinement | Replies used an em dash in 2 of 3 runs of one prompt although the instructions say not to. | `persona.rs` `ground_rules`; model behavior | 2026-12-01 |
| I25 | refinement | Today shows "Next: Email the landlord, planned for 09:30 today" at 22:45 without saying that the time has passed. | `src/main` Today, Next | 2026-12-01 |
| I26 | refinement | Memory settings are under Configuration, Data; there is no entry named Memory in Configuration, and looking for one finds nothing. Personal Memory's "Settings" link does lead there. | Configuration navigation | 2026-12-01 |
| I27 | refinement | Items learned in the background are worded "They have..." while items saved during a chat say "The user...", so Personal Memory mixes both. | `learn.rs` instructions, `memory.rs` `remember_schema` | 2026-12-01 |
| I28 | refinement | M15, from use: a strategy from the journal was offered with "recently", not its date; a follow-up remark opened with "Morning!" at 22:40, echoing the chat it was added to. Whether journal memory helps over weeks is not known yet. | `persona.rs` guidance; `automations.rs` follow-up | 2026-12-01 |

## Accepted
Checked by the owner and left as it is.

| Id | Class | Observed | Why it stays | Accepted |
|---|---|---|---|---|
| I7 | important | With Wellbeing off the character has no check-in tool and no check-in in its context, but it repeated a check-in the user had typed into an earlier chat, found by searching chats. | The switch governs the tracker, not what was said in conversation. | 2026-12-01 |

## Closed
| Id | Class | Observed | Fixed in |
|---|---|---|---|
| I0 | blocking | With Wellbeing off, the latest check-in still reached the character's context and the review. | `2d60cda`, `f063ed2` |
| I6 | refinement | With support set to "advise", a message about a bad day got only acknowledgement and vague comfort, close to "listen". The advise line spoke of "a problem" and the default initiative said "keep to what is asked". | the commit that adds this line (M15 T1) |
| I9 | important | The Reviews page kept showing a module's section after the module was switched off, until something else refreshed it. | the commit that adds this line |
| I10 | important | The timer widget's pause, resume and stop buttons had no accessible name. | the commit that adds this line |
| I2 | refinement | Reflection asked the core for check-ins while Wellbeing was off. | the commit that adds this line |
| I11 | important | Turning Automations back on replayed completions made while it was off. Automations is always on. | the commit that adds this line |
| I12 | important | Records of a module that was off could not be changed or deleted by the user. | the commit that adds this line |
| I13 | refinement | A rule running an operation of a module that was off was not marked blocked. Every rule operation now belongs to an always-on part. | the commit that adds this line |
| I14 | refinement | The Shortcuts section stayed visible while Shortcuts was off. Shortcuts is always on. | the commit that adds this line |
| I15 | refinement | Turning Focus off could stop a session and leave Focus on. Focus is always on. | the commit that adds this line |
| I16 | refinement | A private chat was told it could use memory while the Memory module was off. Memory is always on. | the commit that adds this line |
