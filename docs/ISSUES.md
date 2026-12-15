---
updated: 2026-12-11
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
| I37 | important | A first start gives no way in. The window opens on Today with every card empty and "The character is unavailable: no model is configured" as the last card on the page; nothing says that a model, the speech models and a character are the three things to set up, or in what order. AI Providers asks for an address and a model name with no ready-made choices for the usual local servers. | Today, Character, Configuration (AI Providers) | `7e77593`, test build with an empty profile |
| I38 | important | A reply that failed or was stopped cannot be tried again: the message has to be typed again. A reply cannot be copied with one click, and a sent message cannot be changed. Read in the code (`Conversations.tsx`, `Item`), not run against a model. | Conversations, quick interaction | `7e77593` |
| I39 | refinement | Several direct actions drop a refusal without showing it: completing a task or a habit, starting focus from a task row or a widget, pausing a habit, approving from the conversation (`.catch(() => {})` or no handler). Nothing was seen to fail; if one does, the click simply does nothing. | Tasks, Habits, widgets, Conversations | `7e77593` |
| I40 | refinement | Today says "An open day. Add a task below" while Tasks holds open tasks that are not planned for today; nothing on Today mentions them or leads to them. | Today | `7e77593` |
| I41 | refinement | A reminder's time is set only through the date-and-time field: no "in 10 minutes", "in an hour" or "tomorrow morning", and no repeating reminder. "Open" on a reminder or notification for a task opens Tasks without showing which task; "Open tasks" on a focus session does the same. | Notifications panel, Activity History | `7e77593` |
| I42 | refinement | The shortcut wheel is empty until shortcuts are made, so its key combination shows "No shortcuts in the wheel yet" on first use, and it cannot be operated from the keyboard it was opened with (no arrow or number keys; read in `Surfaces.tsx`). | Shortcut wheel | `7e77593` |
| I43 | refinement | Personal Memory and the journal can be filtered by kind or not at all, not by text; a long list has to be read through. | Personal Memory, Reflection | `7e77593` |
| I44 | refinement | Switching Memory in a new conversation before the first message creates an empty conversation in the list (read in `Conversations.tsx`, `setMemory`). "Preview a state" in Character Setup lists raw lowercase state names. | Conversations, Character Setup | `7e77593` |

Not looked at in the run of 2026-12-02: a conversation with a live model, voice, dragging and
resizing the character, narrow window sizes, the whole interface by keyboard alone, and the pages
with many records (the run used an empty test profile).

## Accepted
Checked and left as it is: by the owner, or, where the row says so, decided on the owner's
instruction to apply the sensible practice.

| Id | Class | Observed | Why it stays | Accepted |
|---|---|---|---|---|
| I4 | refinement | An automation runs at most a fixed set of five operations; wanting another one means a code change. | Decided for the owner, 2026-12-02 ([record](history/records/2026-12-02-memory-section-and-rule-operations.md)): a rule acts with nobody watching, so what it may run stays a short reviewed list (least privilege). An operation is added to the list when a rule that needs it is asked for. | 2026-12-02 |
| I5 | important | `main` differs from `origin/main` (36 commits ahead, not behind, by the local copy of the remote). | The owner, 2026-12-02: a difference between the local and the remote branch is not an issue. Do not record it as one. | 2026-12-02 |
| I7 | important | With Wellbeing off the character has no check-in tool and no check-in in its context, but it repeated a check-in the user had typed into an earlier chat, found by searching chats. | The switch governs the tracker, not what was said in conversation. | 2026-12-01 |

## Closed
| Id | Class | Observed | Fixed in |
|---|---|---|---|
| I45 | accepted | A fact removed in Personal Memory ("Remove", source kept) was still answered in a new chat, from its kept conversation (seen in Workings, 2026-12-11). Not a fault: "Remove" takes the derived item and says the conversation is unchanged; "Exclude" and "Delete source" are the choices that keep the subject out. M18 adds visibility and changes no behavior, so nothing was changed. | none (the agent's call, 2026-12-11, after the owner said M18 is "to provide more visibility, not change behavior" and to "decide the answer") |
| I0 | blocking | With Wellbeing off, the latest check-in still reached the character's context and the review. | `8174187`, `8cea275` |
| I29 | important | Tab left an open dialog for the page behind it, and from there Escape no longer closed the dialog (seen in "New task": 22 presses of Tab reached the navigation). Focus now cycles inside the dialog. | the commit that adds this line |
| I30 | important | A reminder that was refused ("That time has already passed") lost the text that had been typed. The text is kept now. | the commit that adds this line |
| I31 | important | The bin deleted at once, with no question, on a goal, a check-in, a "what helped" record and a shortcut. Each asks first now and says what is and is not removed. | the commit that adds this line |
| I32 | refinement | Enter saved in some dialogs (new task, rename) and did nothing in others (habit, goal, journal title, commitment, shortcut). Enter in a one-line field now presses the dialog's main button everywhere. Enter that confirms an input-method composition no longer sends a message (read in the code, not reproduced). | the commit that adds this line |
| I33 | refinement | A key combination had to be spelled out as text ("Ctrl+Alt+Space"). The field now takes the combination that is pressed, Backspace clears it, and unapplied wheel and quick-interaction keys can be discarded. | the commit that adds this line |
| I34 | refinement | Durations read "0 h 0 min planned" and "9 h 0 min free". They read "0 min" and "9 h" now. | the commit that adds this line |
| I35 | refinement | Three texts pointed the wrong way: Widgets named a destination "Habits & Routines" that does not exist, Activity History sent the user to Permissions for a switch that is in Modules, and the focus button on a task said "25 minutes" whatever its estimate. | the commit that adds this line |
| I36 | refinement | No way to find one conversation or task in a long list. Both lists get a filter field once they hold more than five. | the commit that adds this line |
| I26 | refinement | Memory settings were under Configuration, Data, with no entry named Memory. Configuration has a Memory section now (C14), beside Personality; Personal Memory's "Settings" opens it. | the commit that adds this line |
| I28 | refinement | A strategy from the journal was offered with "recently" instead of its date: a journal memory is now dated by its entry in the character's context, and 2 of 3 live replies named the day. A follow-up remark opened with "Morning!" late in the evening, copying an earlier chat: the remark is now told the time, and one live remark at 00:50 after a "Good morning" chat did not copy it. Whether journal memory helps over weeks is a question for use, kept in the handoff's next steps and not an issue. | the commit that adds this line |
| I1 | important | A break suggestion counted a window left in front as activity. Nothing is recorded now after three minutes without input ([record](history/records/2026-12-01-activity-needs-input.md)). Not observed on a machine left idle. | `c2ccfd8` |
| I3 | refinement | A notification from an automation carried a link to its rule that the notifications panel did not follow. It has "Open Automations" now. | `4805ebe` |
| I8 | refinement | The approval card for saving several tasks read "Create many task needs your approval". | `9a2ef8e` |
| I17 | important | The user was asked to approve saving a journal entry with no text ([ticket](issues/I17-approval-for-empty-entry.md)). | `9a2ef8e` |
| I18 | important | In Planner the time of a planned task read "09:30 AN" ([ticket](issues/I18-planner-time-clipped.md)). | `491d5c4` |
| I19 | important | The bin on a journal entry deleted it at once ([ticket](issues/I19-journal-delete-without-confirmation.md)). | `08bd662` |
| I20 | refinement | Steps the character took read as rearranged operation names ("What helped checkin done"); a proposal read "Renew passport to off the plan". | `9a2ef8e`, `491d5c4` |
| I21 | refinement | The six "Use" buttons of the ready-made rules had the same accessible name. | `4805ebe` |
| I22 | refinement | A journal entry without a title showed its day twice. | `08bd662` |
| I23 | refinement | Reviews listed focus time per task including rows of "0 min". | `491d5c4` |
| I24 | refinement | Replies used an em dash in 2 of 3 runs of one prompt. After naming the character and what to write instead: 0 of 3 runs of the same prompt. Model behavior, so it may recur. | `18f576b` |
| I25 | refinement | Next showed "planned for 09:30 today" late in the evening without saying that the time had passed. | `491d5c4` |
| I27 | refinement | Remembered items were worded "They have..." or "The user...". Both ways of saving now ask for "The user"; items saved earlier keep their wording. | `18f576b` |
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
