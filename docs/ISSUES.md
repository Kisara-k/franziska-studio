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
| I4 | refinement | An automation runs at most a fixed set of five operations; wanting another one means a code change. Wait for a real request. | `ext/automations.rs` `RULE_OPERATIONS` | 2026-12-01 |
| I5 | important | `main` is 27 commits ahead of `origin/main` and not behind it, by the local copy of the remote branch (`git rev-list --left-right --count main...origin/main`, 2026-12-01; the remote was not fetched). Nothing has been pushed; pushing is the owner's call. | Git | 2026-12-01 |
| I26 | refinement | Memory settings are under Configuration, Data; there is no entry named Memory in Configuration, and looking for one finds nothing. Personal Memory's "Settings" link does lead there. Left open: where a section lives is a design decision (DESIGN, C01 to C12) for the owner. | Configuration navigation | 2026-12-01 |
| I28 | refinement | M15, from use: whether journal memory helps over weeks is not known yet. A follow-up remark opened with "Morning!" at 22:40, echoing the chat it was added to (seen once). The guidance now asks for the day a strategy was tried (`f6914c2`); whether replies then name it was not checked. | `persona.rs` guidance; `automations.rs` follow-up | 2026-12-01 |

## Accepted
Checked by the owner and left as it is.

| Id | Class | Observed | Why it stays | Accepted |
|---|---|---|---|---|
| I7 | important | With Wellbeing off the character has no check-in tool and no check-in in its context, but it repeated a check-in the user had typed into an earlier chat, found by searching chats. | The switch governs the tracker, not what was said in conversation. | 2026-12-01 |

## Closed
| Id | Class | Observed | Fixed in |
|---|---|---|---|
| I0 | blocking | With Wellbeing off, the latest check-in still reached the character's context and the review. | `2d60cda`, `f063ed2` |
| I1 | important | A break suggestion counted a window left in front as activity. Nothing is recorded now after three minutes without input ([record](history/records/2026-12-01-activity-needs-input.md)). Not observed on a machine left idle. | `e8b98b0` |
| I3 | refinement | A notification from an automation carried a link to its rule that the notifications panel did not follow. It has "Open Automations" now. | `68cca00` |
| I8 | refinement | The approval card for saving several tasks read "Create many task needs your approval". | `b77c8b7` |
| I17 | important | The user was asked to approve saving a journal entry with no text ([ticket](issues/I17-approval-for-empty-entry.md)). | `b77c8b7` |
| I18 | important | In Planner the time of a planned task read "09:30 AN" ([ticket](issues/I18-planner-time-clipped.md)). | `81bba87` |
| I19 | important | The bin on a journal entry deleted it at once ([ticket](issues/I19-journal-delete-without-confirmation.md)). | `223fcc3` |
| I20 | refinement | Steps the character took read as rearranged operation names ("What helped checkin done"); a proposal read "Renew passport to off the plan". | `b77c8b7`, `81bba87` |
| I21 | refinement | The six "Use" buttons of the ready-made rules had the same accessible name. | `68cca00` |
| I22 | refinement | A journal entry without a title showed its day twice. | `223fcc3` |
| I23 | refinement | Reviews listed focus time per task including rows of "0 min". | `81bba87` |
| I24 | refinement | Replies used an em dash in 2 of 3 runs of one prompt. After naming the character and what to write instead: 0 of 3 runs of the same prompt. Model behavior, so it may recur. | `f6914c2` |
| I25 | refinement | Next showed "planned for 09:30 today" late in the evening without saying that the time had passed. | `81bba87` |
| I27 | refinement | Remembered items were worded "They have..." or "The user...". Both ways of saving now ask for "The user"; items saved earlier keep their wording. | `f6914c2` |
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
