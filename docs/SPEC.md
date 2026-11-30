---
status: draft
updated: 2026-11-30
---

# Specification: franziska-studio

Required product behavior: what must be true and why, not how. Design is in
[ARCHITECTURE.md](ARCHITECTURE.md) and the interface specification in [DESIGN.md](DESIGN.md), work in
[PLAN.md](PLAN.md). Product intent and principles are in [VISION.md](VISION.md); the observable
acceptance scenarios S01 to S43 are in [SCENARIOS.md](SCENARIOS.md). Requirements and acceptance
criteria exist only here; other documents refer to their ids.

## Objective
A single person wants a personal character on their Windows computer: a context-aware agent with its
own personality, desktop presence and voice that they can talk to at any moment, that keeps continuity
with them and understands their circumstances. Assistants that understand context usually have no
presence or continuity and cannot act on real application state; tools that manage work and personal
life understand nothing about the person.

The character and its interactions are the core of the application and its first deliverable:
conversation, personality, presence and expression, then voice, a rendered character and personal
continuity. Tasks, time, plans, routines, wellbeing, reflection and desktop actions are extensions
built on that core. Each extension must be genuinely usable on its own, directly and without a model,
and equally through the character, which operates the same real capabilities on request. Casual
conversation, quiet presence and reflection are legitimate uses. Presentation never carries authority
over the application's behavior, and the user can hide the character, silence the voice or use plain
responses without losing any capability.

Success: the owner interacts with the character daily and, as extensions arrive, uses it for real work
and personal management, manually and through the character, with state that stays consistent and
results that are truthful (full-day scenario S43).

## Users and scenarios
One user: the owner of the computer, on a local, single-user installation. Journeys in priority order;
each P1 journey delivered alone is a usable result. Scenario ids refer to [SCENARIOS.md](SCENARIOS.md).

### J3 (P1): Talk with the character
Converse with the character in text, see it present and expressive on the desktop or hide it, choose
its personality and support style, and find the conversation and settings intact after closing the
window or restarting, all without changing what actions do. Independent check: S01, S04 to S06
(character and personality), S17, S40 (no unrequested character output).

### J7 (P2): Voice, a rendered character and continuity
Speak and listen with interruption, see a rendered character driven by what the agent is doing, and
have the character remember what matters, with memory the user can inspect, correct and remove.
Independent check: S03, S05 and S06 (voice portions), S19, S20.

### J1 (P3): Manage the day directly, without AI
Create and complete tasks, run focus sessions, set and handle reminders, and find everything intact
after closing the window or restarting. Independent check: S10 to S12 and S28 to S32 (manual paths
only) and S42 with no model configured.

### J2 (P3): Ask the character to act on the same state
Ask about current status and have the character create tasks, start timers and set reminders with
confirmation where needed, seeing real results even when the model fails. Independent check: S02,
S10 to S12, S27 to S30.

### J4 (P3): Everyday convenience across surfaces
Plan the day and week, ask what is next, and use shortcuts, the shortcut wheel, quick interaction and
widgets that all share one state. Independent check: S07 to S15 (task, time and history portions),
S23 to S25.

### J5 (P3): Personal management and context
Track habits, wellbeing, journal entries and goals, review progress, and let the agent use selective
personal memory and opt-in activity context that the user can inspect, correct and delete.
Independent check: S09, S13 to S22.

### J6 (P3): Automations and proactive assistance
Configure triggers and rules, receive briefings, follow-ups and reminders that respect quiet mode and
permissions, and inspect background jobs. Independent check: S31 to S42.

## Functional requirements
Priority is the milestone at which a requirement is first delivered in part, following
[PLAN.md](PLAN.md) (P1: M1, the character core; P2: M2 to M4, voice, the rendered character,
continuity and memory; P3: M5 onward, the productivity, personal-management and automation
extensions). Several requirements grow over later milestones (for example R10 gains task execution
in M5 and R11 follow-ups in M8); the milestone gates say which
subset is due when, and a requirement is complete only when AC1 holds for all of it. The Scenario
column lists the representative scenarios from SCENARIOS.md's coverage map.

| Id | Priority | Requirement | Scenario |
|---|---|---|---|
| R01 | P3 | **Today.** The system must show the current day: priorities, next activity, schedule, tasks, timers, relevant reminders, quick actions and compact personal context, using information shared with the owning modules rather than maintained separately. | S08 to S12, S35, S43 |
| R02 | P3 | **Planning and time.** The system must let the user plan and replan days and activities around available time, constraints, priorities and reported capacity; keep a calendar or schedule; answer "what's next?"; and start, pause, resume, stop and review work and focus sessions and timers. It must not silently change commitments. | S07 to S12, S25, S31, S42, S43 |
| R03 | P3 | **Tasks and projects.** The system must let the user create, edit, organize, prioritize, complete, review and break down tasks, associate work with projects and goals where appropriate, show progress and preserve history. | S07, S10, S11, S30, S43 |
| R04 | P3 | **Habits and routines.** The system must support routine definitions and recurrence, completion records, pausing, adjusting and resuming after interruption, and progress tracking that does not treat missed days as failure. | S21, S25, S36, S43 |
| R05 | P3 | **Health and wellbeing.** The system must support manual and conversational check-ins and history for selected wellbeing categories (such as sleep and recovery, mood, energy, stress, activity, rest), with context-aware suggestions, helpful activities and outcomes. It must distinguish dated observations from current state and must not diagnose or infer medical conditions. | S08, S09, S17, S18, S22, S33, S43 |
| R06 | P3 | **Journal and reflection.** The system must let the user capture and revisit reflections, events, experiences and outcomes, edit or delete them, and optionally reflect through conversation without duplicating entries. | S16, S37, S43 |
| R07 | P3 | **Goals and aspirations.** The system must track personally meaningful goals, aspirations, progress and follow-ups and link them to plans and tasks when useful, without automatically converting every aspiration into work. | S07, S08, S19, S39 |
| R08 | P3 | **Reviews and insights.** The system must support reviews of productivity, routines, personal progress and wellbeing over time, deriving insights from available evidence and distinguishing measured data, self-report and tentative interpretation, without invented certainty. | S15, S18, S22, S37, S43 |
| R09 | P3 | **Activity and context.** With explicit opt-in, the system must make relevant current and recent activity, application or window and screen context available for assistance, history and work resumption; minimize capture and retention; distinguish factual activity from inferred intention; and provide pause and deletion controls. Screen monitoring must not be required. | S13, S14, S33, S34, S43 |
| R10 | P1 | **Agentic interaction.** The system must offer text conversation with selected contextual inputs, natural-language task execution, queries, multi-step planning, cancellation and clarification, streaming responses where supported, and visible real outcomes, pending work and errors. Ordinary chat must not invoke unrelated tools. | S01 to S03, S07 to S10, S24, S27 to S30 |
| R11 | P1 | **Character continuity.** The system must support ongoing personal topics, meaningful follow-ups, casual discussion, shared activities and quiet presence, listening-versus-advising preferences, constructive support and configurable initiative, using the same agent, context and memory as every other interface. | S01, S04, S06, S17 to S19, S39, S40, S43 |
| R12 | P1 | **Personality, character, voice.** The system must manage character model and appearance, expressions, animation and presence independently from personality and style, support preferences and voice configuration, and permit plain responses, no avatar, no speech or any independent combination. Voice input uses STT; speech output uses TTS with interruption and cancellation. The character is replaceable; asset and provider selection stays open. | S03 to S06, S17, S43 |
| R13 | P2 | **Personal memory.** The system must selectively retain and retrieve useful facts, preferences, aspirations, experiences, temporary circumstances and tentative interpretations, with source and date where useful. The user can inspect, correct or remove an extracted memory, exclude information from future personalization, or delete its source where supported, with the chosen scope made clear. Forgetting and corrections must survive reprocessing of retained sources; an inference must never silently become a confirmed fact; memory is distinct from authoritative application state. | S18 to S20, S38, S39, S43 |
| R14 | P3 | **Shortcuts and widgets.** The system must provide configurable shortcuts for internal operations, scoped desktop actions (such as opening a configured application or location), agent invocation with permitted context and authorized automation sequences where implemented; create, edit, assign and disable them in the configuration workspace, linking to automation definitions rather than duplicating them; and offer direct quick actions, a gesture or shortcut wheel, a quick interaction surface, tray and compact individual widgets (such as timer, next task or plan, habit progress), not a widget-hosting dashboard. Deterministic actions must not require an LLM; the agent uses the same capabilities and all surfaces share state. | S23 to S25, S28, S30, S43 |
| R15 | P3 | **Reminders and notifications.** The system must let the user create, edit and cancel reminders and snooze, dismiss and review due and completion notifications, respecting notification preferences and interruption policies. Durable scheduling must survive restarts as appropriate. | S29, S31, S32, S36, S40, S42, S43 |
| R16 | P3 | **Automation and proactive behavior.** The system must support user-configured triggers, conditions, actions and enable/disable controls, and event-, time-, activity- and context-based assistance and follow-ups. Rules distinguish trigger, conditions, authorized action and delivery preferences; unattended actions stay within explicitly authorized scope and materially expanded scope needs fresh authorization; disabling or revoking a rule prevents new dispatches, including pending uncommitted actions; failure or suppression is recorded without inventing a result. Relevance, permissions and interruption policy are evaluated separately from composing a message, and a trigger does not imply a visible interruption. | S31 to S42 |
| R17 | P1 | **Modules and tools.** The system must let the user enable and configure supported capability modules and provider or tool integrations, expose available capabilities to the agent and handle unavailable tools clearly. New modules must not require redesigning unrelated functionality; a universal plugin platform is not required for the initial release. | S26 to S28, S41 |
| R18 | P1 | **Operations and settings.** The system must show meaningful background jobs, status and errors with cancellation where possible, and provide settings for general behavior, permissions, data controls, providers, notifications, shortcuts and widgets and system lifecycle, kept distinct from personality, character and voice settings. The primary window must present a main workspace (agent interaction, personal records and functional capabilities) and a configuration workspace (application, agent, character, voice and system configuration), each with its own navigation, with direct navigation to a relevant configuration section; returning from configuration restores the previous main destination and its interaction state, and switching interrupts no timer, conversation or background operation. | S04 to S06, S20, S26 to S30, S40 to S43 |

## Non-functional requirements
| Id | Requirement | Measure |
|---|---|---|
| N1 | **Degraded operation.** Deterministic functions keep working when the agent, internet, character or voice is unavailable; conversation fails gracefully when no model is reachable, with no false success. | S28 and S04 pass with the provider deliberately unavailable and the avatar hidden. |
| N2 | **Action safety.** Agent proposals are untrusted until validated. Ambiguous targets are clarified; consequential actions follow permission and confirmation policy; a confirmation authorizes only the specific operation, target and material parameters and is revalidated before execution, with fresh approval if scope changes. Success is never claimed before it happens; partial completion of compound requests is shown; authoritative results are visible independently of generated commentary. | S02, S10 and S27 pass, including declined, changed, reused, revoked and expired approvals. |
| N4 | **Proactive policy precedence.** Hard permissions and user authority come first, global interruption restrictions constrain delivery, enabled rules constrain eligibility, character initiative decides whether optional help is worthwhile and personality shapes only allowed output. Suppressing delivery does not cancel an authorized deterministic operation. | S40 and S41 pass. |
| N5 | **Reliable background work.** Durable schedules and job states survive restart and sleep; due occurrences are finalized once without duplicates; exactly one scheduler owner exists per data profile; foreground requests, background jobs, speech playback and durable operations have independent lifecycles and cancellation; closing a surface does not cancel persistent work. | S29 to S32 and S42 pass, including a second launch in the same profile. |
| N6 | **Backup, restore and updates.** From the first working release a verified basic backup and restore path covers all persisted data and settings. Restoring an older backup reconciles newer execution records where available and requires review of uncertain effects before background execution resumes. Updates do not risk personal data. | Backup and restore of representative data in an isolated profile, per the restore branch of S42 and the personal-use readiness gate in PLAN.md. |
| N7 | **Profile isolation.** Development and test data, configuration, scheduler ownership and notifications are isolated from the personal profile. | An isolated dev/test profile cannot read, reset or dispatch personal data, and its notifications are disabled or clearly marked (S42). |
| N8 | **Truthful personal content.** Facts, user reports, model interpretations and temporary context are distinguished and correctable; generated insights are never presented as clinical conclusions. | S15, S18 and S22 reviewed by a person (Check: human). |
| N9 | **Resource use.** Idle CPU and memory use of the desktop foundation is measured and tracked; the character renderer's cost is measured against it. No target value is set until a baseline exists. | Baseline with recorded environment at M1, repeated with the renderer at M3 (hidden and visible). |
| N10 | **One state, many surfaces.** Manual controls, agent requests, shortcuts, widgets and automations use the same validated operations and authoritative state; surfaces update from actual state changes and no surface holds a duplicate copy. | S25 and S30 pass. |

## Constraints
- Windows-first, local-first, single-user desktop application; one Tauri application contains the
  primary window and all lightweight surfaces (R18).
- The main and configuration workspaces are two interfaces in the one primary window, built from one
  frontend and sharing the same state, services and agent; neither is a separate application or window.
- Speech starts as STT to text agent to TTS; audio-native models are a later extension.
- Use relevant personal context selectively; activity observation is opt-in.
- Credentials are kept in the operating system's credential store and never enter prompts, logs or
  Git.
- The interface is implemented from this specification and [DESIGN.md](DESIGN.md); visual design is
  not prescribed and no separate design artifact is a prerequisite.

## Out of scope
- Data protection, privacy and disclosure control beyond the constraints above. The topic is set
  aside in [DEFERRED.md](DEFERRED.md), outside any milestone; the ids N3 and AC4 went with it and
  are not in use.
- Email, as a feature or as an example integration.
- Cloud sync, multi-user service, a marketplace, a comprehensive medical or fitness platform, and a
  continuous screen archive.
- Audio-native AI in the initial releases.
- A universal plugin platform and an external workflow engine for the initial release.
- An integration with an external activity history source (possible later, not required).

## Acceptance criteria
A criterion holds only when its check has been run and observed. Scenario checks follow the setup and recording rules in
[SCENARIOS.md](SCENARIOS.md) (synthetic data, isolated profile, results recorded as passed, failed,
blocked or deferred). Which scenarios are due at which milestone is set by the gates in
[PLAN.md](PLAN.md).
- AC1 (R01 to R18): Every requirement's representative scenarios in SCENARIOS.md "Requirement
  coverage" pass at the milestone that delivers it, and no requirement is called complete while a
  branch is deferred. Check: scenario runs recorded per milestone gate.
- AC2 (N1): Given no reachable model and a hidden avatar, when the user manages tasks, timers and
  reminders directly, then that work succeeds, and agent requests show a clear unavailable state with
  no false success. Check: S28, S04.
- AC3 (N2): Given consequential or ambiguous agent requests, then execution happens only after a
  valid, scope-bound, revalidated approval and results shown match actual state. Check: S02, S10, S27.
- AC5 (N4): Given quiet mode, high initiative, a disabled rule or a denied permission, then no
  optional action happens and authorized deterministic operations still run. Check: S40,
  S41.
- AC6 (N5): Given running timers, due reminders and a second launch in the same profile, when the
  app sleeps, restarts or misses a due time, then each occurrence is finalized once and only one
  scheduler dispatches. Check: S29 to S32, S42.
- AC7 (N6): Given a backup of representative data, when it is restored into an isolated profile,
  then the data recovers and background execution stays suspended until review.
  Check: restore branch of S42.
- AC8 (N7): Given a dev/test profile, then it cannot access, reset or dispatch personal data, and
  development notifications are disabled or clearly marked. Check: manual steps in the M1 gate.
- AC9 (N8): Reviews, suggestions and recalled strategies separate evidence from interpretation and
  make no clinical claims. Check: human, on S15, S18, S22.
- AC10 (N9): An idle CPU and memory baseline with recorded environment exists for M1 and is
  repeated with the renderer at M3. Check: stored measurement record.
- AC11 (N10): Actions from a widget, the primary window and the agent on the same item stay
  consistent, and conflicting operations are resolved or rejected clearly. Check: S25, S30.
- AC12 (all): The full-day scenario passes with every step implemented. Check: S43.
- AC13 (R18): Given a main-workspace destination with an item open, an agent response in progress
  and, once timers and jobs exist, a running timer or background job, when the user opens the configuration
  workspace (directly and through a link to a specific section), changes a setting and returns, then
  the same destination and item are restored and the timer, response and job were not interrupted.
  Check: manual steps in the M1 gate with an agent response, repeated with a running timer in the
  M5 gate.

## Open questions
- Model, STT and TTS providers, character asset and renderer, memory algorithms and whether Python is
  used at all are open by intent (see ARCHITECTURE.md); they are decided at the milestone that needs
  them.

## Changing this specification
Requirement changes need the user's agreement. Record the reason as a history record and, if an earlier
requirement is replaced, say which one. Refine a covered requirement in place; never renumber or reuse ids.
