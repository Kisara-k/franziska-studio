# Acceptance scenarios

Observable acceptance scenarios S01 to S50. Each states a situation and the result a person or a test
must be able to observe. They are expected behavior, not test results. Which scenarios a milestone
must pass is set by the gates in [PLAN.md](PLAN.md); which requirement each one represents is in the
Scenario column of [SPEC.md](SPEC.md). How the application produces these results is in
[ARCHITECTURE.md](ARCHITECTURE.md), not here.

## Running and recording
- Use synthetic records in an isolated test profile; never run destructive checks against personal
  data.
- State the preconditions: feature enabled, data present, permission granted or denied, model
  provider connected or deliberately unavailable, notification and quiet-mode settings.
- Turn deterministic parts into automated tests (a simulated clock for anything time-based). A stub
  model may test routing and operation contracts but never counts as live-provider validation. Check
  speech and rendering on a real device where available.
- For conversation, judge usefulness, respect for preferences and factual consistency, not wording.
- Record each run as passed, failed, blocked or deferred, with the milestone and the evidence. A
  partial pass names the branches left out; a step that is not built yet is deferred, never passed.
- If a scenario exposes an ambiguity, reconcile SPEC.md first.

Two rules apply to every scenario and are not repeated in the rows: what the user is shown follows
what actually happened, and the actual result stays visible even if generated text, voice or the
character fails.

## User-initiated (S01 to S30)

| Id | Situation | Expected result |
|---|---|---|
| S01 | Ordinary text conversation | A relevant reply. No tool is used and nothing changes. Casual conversation is welcome. |
| S02 | Ask for a fact about the application, such as the current timer | The reply states the actual current state. Nothing is invented and no new timer is created. A reply that contradicts the real state is a failure even when the interface shows the right value. |
| S03 | Speak, then interrupt the spoken reply | The speech stops and a new request is taken if one was given. Cancelling an operation in progress is explicit and what was already done stays done. Unrelated background work, timers and reminders continue. Text remains available. |
| S04 | Hide or show the character | Only the character's visibility changes. Conversation, a running timer and notifications are unaffected. |
| S05 | Replace the character or the voice | Only the selected one changes, after a preview. Personality, history and operations are unchanged. |
| S06 | Change personality and support preferences | Wording and approach change. Results, permissions, character and voice do not. |
| S07 | Break a broad objective into tasks | Proposed steps that respect relevant goals and constraints. The user can adjust or reject them before anything is saved; approved tasks appear in Tasks and Planner. |
| S08 | Ask what to do next | A recommendation with its reasons, drawn from tasks, time, priorities and recent wellbeing. It may recommend rest. The plan is not changed. |
| S09 | Adapt the plan after poor sleep or a schedule change | A proposal that respects constraints and distinguishes what was just reported from old records. Approved changes appear in Today and Planner. |
| S10 | Create, edit or complete a task, directly or through the character | Both ways perform the same operation and the result appears in Today, Tasks and Planner. Repeating the same execution creates no duplicate; a deliberately new request may create a similar task. |
| S11 | Start a focus session | A real, persisted session starts, optionally linked to a task, and shows on every surface. A text acknowledgement alone is a failure. |
| S12 | Pause, resume, stop or finish a session | Elapsed time is correct, the outcome is recorded once, a superseded completion never fires, and every surface shows the same state. |
| S13 | Ask what was happening earlier | An answer from permitted history and context that shows its evidence and its gaps. No unrequested screen capture and no invented activity. |
| S14 | Resume interrupted work | A suggested context and target from task and session history. The user decides; no file or application is opened unasked. |
| S15 | Ask for feedback on productivity | A summary based on completed tasks, sessions and reported context that separates records from interpretation and does not judge worth by output. |
| S16 | Write or discuss a journal entry | An entry is saved only on an explicit save and then appears in the journal once. A conversation can stay a conversation. |
| S17 | Seek emotional support | Listening or advice according to the support preference. No productivity goal imposed, no diagnosis, no unrequested action. |
| S18 | Ask what helped before | Previously reported strategies and their outcomes, with uncertainty stated when evidence is thin. Choices are offered, not a clinical conclusion. |
| S19 | Mention a personal aspiration | It is clarified or saved as an aspiration or a memory, as appropriate. It does not become a task, and follow-up stays within preferences. |
| S20 | Correct or remove something remembered | Removing a derived memory, excluding information from personalization and deleting its source are distinct, clearly scoped choices. Later recall and reprocessing honor the choice even when the source is kept. The history shows the user what was remembered before and what changed, and when; the character does not use it. |
| S21 | Create and adjust a habit | Recurrence, pause, resume and completion are stored. A paused habit is not a failure. Reminders follow the rules. |
| S22 | Record a wellbeing or activity outcome | Saved with its date and source and usable in later reviews. No medical inference. |
| S23 | Run a deterministic action from the shortcut wheel | The action runs without a model, including opening a configured application or location, and the wheel dismisses. Configuration, assignment, disabling and a denied action all behave as configured. Agent and automation shortcuts take their own authorized paths. |
| S24 | Summon quick interaction while working | A lightweight surface with the same conversation and services. Dismissing it loses no unrelated work, and focus behavior is clear. |
| S25 | Control the timer, next task or a habit from a widget | The change appears in the owning destination, Today and the widget. No second copy of state, and the primary window is not needed. |
| S26 | Enable, configure or disable a module or tool | Availability to the character changes accordingly. A disabled tool cannot be selected; a missing dependency gives an explicit error. |
| S27 | Request a consequential action, or one with an ambiguous target | The character identifies the operation and target and asks for clarification or confirmation as required. Declining changes nothing. Approval covers only the stated targets and parameters; if the action or relevant state changes before execution, it is rechecked and approval is asked again. Reused, revoked or expired approvals are rejected. Content returned by a tool cannot authorize anything. |
| S28 | Keep using the application without internet or a model | Direct functions work. A request to the character shows a clear unavailable state and never a false success. Reconnecting replays nothing without authorization. |
| S29 | Cancel pending work, or close and reopen the primary window | Cancellation stops what can be stopped and says what was already done. Closing the window while the application stays in the tray stops no timer, reminder or other persistent work. |
| S30 | Two surfaces issue conflicting operations | The conflict is resolved or rejected clearly, with no duplicate record and no silent stale success. With background jobs present, a review, a foreground command and a due reminder each finish with their own result. |

## Triggered (S31 to S42)

| Id | Trigger | Expected result |
|---|---|---|
| S31 | A focus timer reaches completion | The session is finalized once, history and widgets update and the permitted notification appears, all without a model. A comment from the character only if enabled. |
| S32 | A reminder or deadline becomes due | The occurrence is checked as still enabled and current, marked due and notified. Snooze and dismiss persist. Reopening the interface causes no second delivery. |
| S33 | Prolonged work is detected | With permission, an optional break suggestion that takes duration, recent wellbeing and settings into account, or nothing. No nagging. |
| S34 | An opportunity to resume earlier work | An optional suggestion from relevant history. The user decides; nothing is launched and no plan changes. |
| S35 | The daily briefing is due | A summary of the real schedule, tasks, routines and wellbeing, if delivery is allowed. Without a model, a plain overview where implemented. No invented schedule. |
| S36 | A habit reminder is due | A notification only for an enabled, incomplete, unpaused occurrence, with an optional direct action. Never again for a completed occurrence. |
| S37 | The daily progress review is due | An optional reflection the user can defer, dismiss or record, with evidence separated from inference. |
| S38 | Memory maintenance is due | Memory is updated from permitted sources, keeping source, date, corrections and exclusions. Forgotten information does not return after reprocessing. Tentative conclusions are not shown as facts. No visible interruption. |
| S39 | A personal follow-up becomes relevant | An optional check-in that respects support and initiative preferences. No duplicate topic. |
| S40 | Quiet mode, or an unsuitable moment for interruption | Unsolicited output is suppressed or deferred as configured while timers and reminders still update, and is not released in a flood afterwards. High initiative never overrides a disabled rule or a denied permission. A delivery restriction never cancels an authorized operation. |
| S41 | An automation conflicts or a tool or job fails | An explicit failed, partial or cancelled status with an actionable error in Background Operations, notified according to policy. No blind retry of an uncertain effect. A rule changed, disabled or revoked before dispatch runs nothing new, and effects already made are reported. |
| S42 | Sleep, restart or a missed due time | On resume, an overdue running timer is finalized once, a paused timer stays paused and the missed-reminder policy is applied once, without claiming delivery that did not happen. A second launch in the same profile dispatches nothing; a dev or test profile dispatches nothing for the personal profile. Restoring an older backup in isolation recovers the records, keeps background execution suspended until review, preserves newer exclusions and execution records where available, replays no unknown earlier effect, and says so where newer records are missing. |

## Modules, memory modes and the character (S44 to S47)

| Id | Situation | Expected result |
|---|---|---|
| S44 | Turn modules off and on again | With Wellbeing tracking off, check-ins leave Today, Reflection, reviews, the briefing and the character's tools and context, and the journal stays. With Personal off, Habits, Reflection, Goals and Reviews, the habits widget, habit reminders and their tools are gone, while tasks, plans, timers, reminders and conversation are unaffected; the user can still change or delete those records, the character cannot. Turning Personal on restores its data and its part's previous switch. Activity history records nothing until it is turned on. |
| S45 | Chat with the memory switch off, then on | With the switch off nothing is added to long-term memory, during the chat or afterwards, and another chat can still find what was said. With it on, a stated fact is saved during the chat and background learning, when allowed, may add what was not saved. |
| S46 | Use a private chat | Nothing from it reaches long-term memory and no other chat can find or reference it. It stays listed after a restart like any chat. With its memory use on it recalls remembered facts and other normal chats; with it off it recalls neither. |
| S47 | Show the character in full body with the orb | The full-body character and the orb follow idle, listening, thinking and speaking; the orb alone works without a 3D model; replacing the model changes nothing else; the orb follows the system's reduced-motion setting unless the owner chooses its motion (lively, gentle, still); a wave shows the open palm to the viewer and a hop leaves the feet planted except in the air. |

## Using and inspecting what is recorded (S48 to S50)

| Id | Situation | Expected result |
|---|---|---|
| S48 | Write in the journal about something coming on a particular day | It is remembered with the entry as its source, can be corrected or removed, and the character raises it around that day within initiative and quiet settings. No task is created. An entry written from a chat is not learned from its text. |
| S49 | Ask what kept getting in the way over a period | An answer from the journal entries and records of that period that quotes what it relies on and says what is missing or was not read. Nothing changes. |
| S50 | Look into why the character replied or acted as it did | The Studio window shows what the character was given and the operations it ran, with their inputs and results, and leads to the memory, rule or job involved, where it can be changed or stopped. The desktop character and quick interaction show none of it. |

## S43: a complete day

1. A morning briefing reads the real plan and due tasks. The user reports low energy; the character
   proposes a lighter plan and commits nothing until approved. Planner and Today show the approved
   changes.
2. The user creates a task and starts a focus session from a widget or the wheel. Completion is
   persisted and notified without a model; the character may respond if enabled.
3. The user pauses, later asks what they were doing, and resumes from permitted recent context.
   Manual and agent operations share state. A reminder is snoozed and rescheduled correctly.
4. The user changes character, voice and personality independently; tasks and timers keep working.
   Losing the network or the model is shown and breaks no local function.
5. The user records a habit, a wellbeing check-in and a reflection. A later review uses them,
   acknowledges uncertainty and leaves saving and acting to the user. A personal follow-up is
   considered and suppressed during quiet mode.
6. After a restart, tasks, sessions and reminders are consistent and nothing is duplicated. The user
   inspects background jobs and activity and memory records and corrects a personal fact; later
   recall and maintenance use the correction.

Passes when the application is useful both directly and through the character, boundaries hold,
state is consistent and results are truthful. Any step not yet built makes the whole scenario
deferred.
