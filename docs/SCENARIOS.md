# Acceptance scenarios — end-to-end coverage

This suite defines 43 observable acceptance scenarios for the application. Use it as a behavioral litmus test; milestone gates specify which scenarios or subsets must be supported at each stage. Each row describes input/trigger, component path and observable outcome. Turn relevant deterministic portions into focused tests and exercise subjective or device-specific behavior manually. Expected results are requirements, not claimed test results.

Abbreviations: **UI** = any application surface; **IC** = interaction controller; **A** = agent; **C** = selective context/memory; **O** = validated operation; **S** = owning domain service and storage; **E** = event dispatch, scheduler and jobs; **P** = permission/interruption policy; **R** = response/presentation (text, optional voice/character). User-facing effects follow actual successful operations. Tests may use a stub model for deterministic routing but must distinguish live provider validation. Test privacy guards with synthetic sensitive payloads and captured provider-bound requests, never by sending real private information to a live provider.

## Test setup and interpretation

Use synthetic records and an isolated test profile with separate data/configuration and scheduler ownership; never run destructive tests against personal data. Verify development notifications cannot be confused with or duplicate personal ones. Establish preconditions explicitly: required feature enabled, relevant data present, permission granted or denied as appropriate, provider connected or deliberately unavailable, and notification/quiet-mode preferences known. For triggered cases, create an actual eligible schedule or event and verify its occurrence identity, authoritative state and delivery outcome; a simulated clock is useful for automated tests. Test denial, stale events, repeat delivery and restart where relevant. For speech and rendering, include a real device/asset check when available. A stub provider can test deterministic operation contracts but cannot establish live model quality.

Record each check as passed, failed, blocked or deferred, with the tested milestone and evidence. A subset pass must identify the omitted branches. For subjective conversation, validate usefulness, respect for preferences and factual consistency rather than exact wording. Requirements and architecture define expected behavior; if a scenario exposes an ambiguity, reconcile the documents before treating it as a new product requirement.

## User-initiated interactions (S01–S30)

| ID | User action | Expected component flow and observable result |
|---|---|---|
| S01 | Ordinary text conversation | UI → IC → A with relevant conversational C only → R. No unnecessary tool calls or side effects; casual conversation is welcome. |
| S02 | Ask for a factual app status (e.g. current timer) | IC → A → relevant query O → S → R. Report actual current state; direct status remains visible even if generated output fails. A contradictory generated response fails factual-consistency validation even if authoritative UI status remains correct. Avoid inventing an answer or creating a new timer. |
| S03 | Speak, then interrupt a voice response | STT → IC → A → TTS/R; user interruption stops applicable speech and routes a new request if provided; cancellation of in-flight operations is explicit and committed effects remain; no duplicate action. Unrelated background review and persistent timer/reminder continue; results remain associated with their own job/thread. Text fallback remains accessible. |
| S04 | Hide or show the avatar | UI → saved preference/presentation state → renderer. Conversation, active timer and notifications remain intact. |
| S05 | Replace character or voice independently | Dedicated page → preview/apply → relevant configuration/presentation. Change only selected component; unrelated persona, history and operations remain unchanged. |
| S06 | Change personality and support preferences | Personality UI → saved configuration → A/R. Different wording/approach, same truthful results and permission rules; no forced change of character or voice. |
| S07 | Break broad objective into tasks | IC → A + relevant goals/constraints C → proposed steps → approval if applicable → O/S → tasks and planner update. User can adjust or reject before committing consequential changes. |
| S08 | Ask what to do next | IC → A → relevant task, time, priorities and recent wellbeing queries → R recommendation with rationale; may recommend rest. No silent plan modification. |
| S09 | Adapt a plan after poor sleep or schedule change | IC → C + planner query → proposal respecting constraints → approved O/S → Today/Planner refresh. Distinguish current report and old records. |
| S10 | Create/edit/complete a task manually or by agent | UI direct or IC/A → same O → S → E/UI. Persist exact status, reflect in Today/Tasks/Planner; an identified repeat of the same execution does not create a duplicate task; an intentionally new request may create a similar task. |
| S11 | Start a focus session | UI or IC/A → timer O/S → E → UI/widget. Persist timing, optional task link; start real session, not just text acknowledgment. |
| S12 | Pause, resume, stop or finish a session | UI or IC/A → timer O/S → state events; derive elapsed duration correctly, record outcome once, cancel superseded due event. Show actual state everywhere. |
| S13 | Ask what was happening earlier | IC → A → authorized history/session/context query → R with evidence and gaps. Test local observation allowed but external disclosure denied: no prohibited payload reaches the provider, even if local retrieval is allowed. Also test a later tool result containing disallowed context, a subsequent provider request and a permission change before retry/dispatch; inspect captured outbound payloads in isolation to verify no prohibited data is sent. Where supported, test attachments, history, summaries and external speech inputs. Give a local result or explain limits. No unauthorized screen capture or invented prior activity. |
| S14 | Resume interrupted work | UI/IC → C + task/session history → suggest context and target → approved O where needed. User chooses whether to resume; no arbitrary opening of files/apps. |
| S15 | Request productivity feedback | A → selected completed tasks/session and reported context → R evidence-based summary; distinguishes actual records from interpretations and avoids judging worth by productivity. |
| S16 | Write or discuss a journal entry | UI or IC/A → explicit save O → journal S → relevant page. Conversation can remain conversation without automatic journaling; no duplicate copy. |
| S17 | Seek emotional support | IC → A + support preferences → R with listening or advice as appropriate. No compulsory productivity goal, diagnosis or unrequested action. |
| S18 | Ask for something that helped previously | IC → A/C → relevant reported strategy and outcome → R, with uncertainty if no evidence; offer choices, not a clinical conclusion. |
| S19 | Mention a personal aspiration | IC → A → clarify or save aspiration/memory as appropriate → S. Goal remains distinct from tasks; follow-up only within preferences. |
| S20 | Correct or remove remembered information | Memory UI or IC/A → O/S → distinguish removing an extracted item, excluding from personalization and deleting the source; update record and invalidate affected derived context/indexes. Subsequent recall and maintenance/reindexing honor corrections and exclusions even when the source is retained; deletion scope and backup limits are clear. |
| S21 | Create and adjust a habit | UI/IC → O → routine S/E; recurrence, pause, resume and completion stored. Avoid treating a paused habit as a failure; reminders follow rules. |
| S22 | Record wellbeing/activity outcome | UI/IC → relevant O/S with date/source → UI/C. Later review can use the reported outcome; no unverified medical inference. |
| S23 | Use shortcut wheel for deterministic action | Gesture/shortcut → wheel → O/S → UI/R; no model call for internal or scoped desktop actions (e.g. launch a configured app/location), quick dismissal, permission/target validation; verify configuration, assignment, disablement and denied action. Agent and automation shortcuts route to their own authorized paths when available. |
| S24 | Summon quick interaction while working | Hotkey → lightweight UI → IC/A or direct O → R. Same conversation/services; dismiss without losing unrelated jobs; clear focus behavior. |
| S25 | Control timer, next task or habit via widget | Widget → O/S → state event → owning page/Today/widget refresh; no duplicate timer, task or habit state or full main window required. |
| S26 | Enable, configure or disable a module/tool | Modules page → configuration and permissions → capability availability → agent/tool registry. Disabled tool no longer selectable; unavailable dependency produces explicit error. |
| S27 | Request a consequential action or ambiguous target | IC/A → identify proposed operation/target → P clarification/confirmation as required → O only if authorized. Declining leaves state unchanged. Approve specific targets/parameters; change the proposed action or relevant state before execution and verify revalidation and fresh approval where needed. Reject reused, revoked or expired approvals. Untrusted tool content cannot authorize new actions. |
| S28 | Continue using app without internet/model | Direct UI/wheel → O/S/E works; agent request returns clear unavailable state, no false success. Reconnect does not replay stale side effects without authorization. |
| S29 | Cancel pending work or close/reopen main window | IC/job cancellation → E/S with accurate status; stop cancellable work, disclose committed effects. Closing window while tray app remains running does not kill intended persistent timers/reminders. |
| S30 | Two surfaces issue conflicting operations | Both paths → O/S transaction/invariants → E/UI. Resolve or reject conflict clearly; no duplicate records or silent stale success. Where background jobs exist, run a review concurrently with a foreground command and due reminder; verify independent job/thread results, cancellation scope and timely direct actions. |

## Triggered interactions (S31–S42)

| ID | Trigger | Expected component flow and observable result |
|---|---|---|
| S31 | Focus timer reaches completion | Scheduler or reconciliation → timer O/S validates occurrence and finalizes once → completion event → P → notification/R; optional conversational comment only if enabled. History and widget update without LLM dependency. |
| S32 | Scheduled reminder/deadline becomes due | Scheduler → validate enabled/current occurrence → S persists due state → P → notification. Authorized configured actions run via O, not via notification rendering. Snooze/dismiss updates durable state; no duplicate delivery caused by UI reopen. |
| S33 | Prolonged work detected | Authorized context/E → rule evaluates duration, recent wellbeing and settings → P → optional A/R break suggestion or no interruption. No repeated nagging. |
| S34 | Opportunity to resume previous work | Context event → relevant history/C → rule/P → optional suggestion; user decides whether to act. No unauthorized launch or plan change. |
| S35 | Daily briefing due | E → relevant schedule/tasks/routines/wellbeing query → P → optional A summary/R. If model unavailable, useful deterministic overview where implemented; no fabricated schedule. |
| S36 | Habit reminder due | Scheduler → habit S checks enabled and incomplete occurrence → P → notification with optional direct action; honor pause and actual completion, no repeated due notification for completed occurrence. |
| S37 | Daily progress review | E → selected activity/task/personal records → P → optional A/R reflection. User can defer, dismiss or record reflection; distinguish inference and evidence. |
| S38 | Memory maintenance/consolidation eligible | E/job → selective source records → C processing → validated update; preserve source/date and explicit corrections/exclusions; reprocess a retained source after forgetting and verify no resurrection in retrieval or derived memory. Do not present tentative conclusions as facts. No visible interruption required. |
| S39 | Personal follow-up becomes relevant | Topic/outcome/time event → C + relevance rule → P → optional agent check-in; respect support and initiative preferences; no duplicate topic thread. |
| S40 | Quiet mode or unsuitable interruption context | Quiet-mode entry or delivery attempt → P → suppress/defer unsolicited output according to preferences; core timer/reminder state still updates. Reconsider delivery according to policy, not automatically flood after quiet mode. With high initiative and a disabled rule or denied permission, verify no optional action/disclosure; with an enabled rule during quiet mode, verify delivery restriction wins without cancelling an authorized deterministic operation. |
| S41 | Automation conflict or tool/job failure | E → authorized O/S or agent job encounters conflict/failure → explicit failed/partial/cancelled job status; actionable error in Background Operations, notify according to policy. Avoid blind retries of uncertain effects. Change a queued rule target or revoke/disable it before dispatch; verify no unapproved new action and accurate reporting of any effects already committed. |
| S42 | Sleep, restart or missed event | On resume/start → scheduler reconciliation → persisted timer/reminder occurrences → S/E/UI; finalize an overdue running timer once; leave paused timers paused; apply the configured missed-reminder policy once, without duplicate occurrence or misleading claims about delivery. Attempt a second launch in the same profile and verify it does not execute a second scheduler; isolated dev/test profile must not dispatch personal occurrences. Cannot deliver while entirely shut down. Restore an older backup in isolation: verify M1 records recover and background execution/external disclosure remain suspended until review; once memory/rules exist, preserve newer exclusions/execution records where available, and verify unknown prior effects are not replayed. Where newer records are missing, surface the limitation and require review before resuming. |

## S43 — A complete day with the application

1. A configured morning briefing reads the actual day plan and due tasks. The user reports low energy; the agent proposes, but does not silently commit, a lighter plan. The Planner and Today reflect the approved changes.
2. The user creates a task, starts a focus session from a widget or wheel, and works. The timer service persists completion and history, then publishes a completion event and produces the permitted notification; the companion may respond if enabled. No agent call is required to complete the timer.
3. The user pauses work, later asks what they were doing, and resumes from authorized recent context. Manual and agent operations share state. A reminder is snoozed and correctly rescheduled.
4. The user changes character/voice/personality independently. Ordinary task/timer operations keep working. Network/model unavailability is surfaced without breaking local functionality.
5. The user records a habit, a wellbeing check-in and a reflection; later review uses relevant records, acknowledges uncertainty, and retains the user's choice about saving memories or acting on suggestions. A personal follow-up is considered but suppressed during quiet mode.
6. On restart, task/session/reminder state is consistent and no due occurrence is duplicated. Inspect background jobs and activity/memory records, correct a personal fact, and verify future retrieval and maintenance use the correction without resurrecting excluded information. Verify permitted local context remains undisclosed if external disclosure is denied.

Pass if the app is useful both manually and agentically, boundaries hold, state is consistent and actual results are truthful. Mark any not-yet-implemented step as deferred rather than passing the full-day test. The suite is not a demand for maximal autonomy or unrequested data collection.

## Requirement coverage

The following map identifies representative scenarios, not exhaustive tests for every field or UI control. M8 must verify the complete functional requirements and any additional cases exposed during development.

| Requirement | Representative scenario IDs |
|---|---|
| R01 Today | S08–S12, S35, S43 |
| R02 Planning and time | S07–S12, S25, S31, S42–S43 |
| R03 Tasks and projects | S07, S10–S11, S30, S43 |
| R04 Habits and routines | S21, S25, S36, S43 |
| R05 Health and wellbeing | S08–S09, S17–S18, S22, S33, S43 |
| R06 Journal and reflection | S16, S37, S43 |
| R07 Goals and aspirations | S07–S08, S19, S39 |
| R08 Reviews and insights | S15, S18, S22, S37, S43 |
| R09 Activity and context | S13–S14, S33–S34, S43 |
| R10 Agentic interaction | S01–S03, S07–S10, S24, S27–S30 |
| R11 Companion continuity | S01, S04, S06, S17–S19, S39–S40, S43 |
| R12 Personality, character, voice | S03–S06, S17, S43 |
| R13 Personal memory | S18–S20, S38–S39, S43 |
| R14 Shortcuts and widgets | S23–S25, S28, S30, S43 |
| R15 Reminders and notifications | S29, S31–S32, S36, S40, S42–S43 |
| R16 Automations and proactive behavior | S31–S42 |
| R17 Modules and tools | S26–S28, S41 |
| R18 Operations and settings | S04–S06, S20, S26–S30, S40–S43 |
