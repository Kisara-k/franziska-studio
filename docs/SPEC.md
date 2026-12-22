---
status: draft
updated: 2026-12-15
---

# Specification: franziska-studio

Required product behavior: what must be true and why, not how. Design is in
[ARCHITECTURE.md](ARCHITECTURE.md) and the interface specification in [DESIGN.md](DESIGN.md), work in
[PLAN.md](PLAN.md). Product intent and principles are in [VISION.md](VISION.md); the observable
acceptance scenarios S01 to S50 are in [SCENARIOS.md](SCENARIOS.md). Requirements and acceptance
criteria exist only here; other documents refer to their ids.

## Objective
One person wants a character on their Windows computer: a context-aware agent with its own
personality, desktop presence and voice, that they can talk to at any moment and that keeps
continuity with them ([VISION.md](VISION.md)). The character and its interactions are the core and
the first deliverable. Tasks, time, plans, routines, wellbeing, reflection and desktop actions are
extensions on that core: each must be usable directly and without a model, and equally through the
character, which operates the same real capabilities. Presentation never carries authority over what
the application does, and the user can hide the character, silence the voice or use plain responses
without losing any capability.

Success: the owner interacts with the character daily and, as extensions arrive, uses it for real work
and personal management, with state that stays consistent and results that are truthful (S43).

## Users and journeys
One user: the owner of the computer, on a local, single-user installation. Until the owner says
otherwise, the application is developed for their own use, not for distribution. Journeys are listed
in the order they are delivered; each of the first two is a usable result on its own. Scenario ids
refer to [SCENARIOS.md](SCENARIOS.md).

| Id | Journey | What the user does | Independent check |
|---|---|---|---|
| J1 | Talk with the character (core) | Converse in text, see the character present and expressive on the desktop or hide it, choose its personality and support style, and find conversation and settings intact after a restart. | S01, S04 to S06, S17, S40 |
| J2 | Voice, a rendered character and continuity (core) | Speak and listen with interruption, see a rendered character driven by what the agent is doing, and have it remember what matters, with memory that can be inspected, corrected and removed. | S03, S05, S06, S19, S20 |
| J3 | Manage the day directly (extension) | Create and complete tasks, run focus sessions, set and handle reminders, with no model needed. | S10 to S12, S28 to S32, S42 |
| J4 | Ask the character to act (extension) | Ask about status and have the character create tasks, start timers and set reminders, with confirmation where needed and real results. | S02, S10 to S12, S27 to S30 |
| J5 | Everyday convenience (extension) | Plan the day and week, ask what is next, use shortcuts, the wheel, quick interaction and widgets on one shared state. | S07 to S15, S23 to S25 |
| J6 | Personal management and context (extension) | Track habits, journal, goals and what helped, review progress, and let the character use opt-in activity context. | S09, S13 to S22 |
| J7 | Automations and proactive assistance (extension) | Configure rules; receive briefings, follow-ups and reminders that respect quiet mode and permissions; inspect background jobs. | S31 to S42 |

## Functional requirements
When each requirement is delivered, in whole or in part, is stated once, in the "Covers" column and
the gates of [PLAN.md](PLAN.md); a requirement is complete only when AC1 holds for all of it. The
Scenario column lists the scenarios that represent it. The core is R10 to R13, R17 and R18; R01 to
R09 and R14 to R16 are extensions.

| Id | Requirement | Scenario |
|---|---|---|
| R01 | **Today.** The system must show the current day: priorities, next activity, schedule, tasks, timers, relevant reminders, quick actions and compact personal context, using information shared with the owning modules rather than maintained separately. | S08 to S12, S35, S43 |
| R02 | **Planning and time.** The system must let the user plan and replan days and activities around available time, constraints, priorities and reported capacity; keep a calendar or schedule; answer "what's next?"; and start, pause, resume, stop and review work and focus sessions and timers. It must not silently change commitments. | S07 to S12, S25, S31, S42, S43 |
| R03 | **Tasks and projects.** The system must let the user create, edit, organize, prioritize, complete, review and break down tasks, associate work with projects and goals where appropriate, show progress and preserve history. | S07, S10, S11, S30, S43 |
| R04 | **Habits and routines.** The system must support routine definitions and recurrence, completion records, pausing, adjusting and resuming after interruption, and progress tracking that does not treat missed days as failure. | S21, S25, S36, S43 |
| R05 | **Wellbeing support.** The system must let the user record, directly or in conversation, what they tried to feel or do better and how it went, and offer it again as an option when it fits, with context-aware suggestions. It must distinguish what was reported on a date from the current state and must not diagnose or infer medical conditions. Mood, energy, stress and sleep are not tracked. | S08, S09, S17, S18, S22, S33, S43 |
| R06 | **Journal and reflection.** The system must let the user capture and revisit reflections, events, experiences and outcomes, edit or delete them, and optionally reflect through conversation without duplicating entries. On request the character can read entries from a stated period and answer from them, saying what it did not read. | S16, S37, S43, S49 |
| R07 | **Goals and aspirations.** The system must track personally meaningful goals, aspirations, progress and follow-ups and link them to plans and tasks when useful, without automatically converting every aspiration into work. | S07, S08, S19, S39 |
| R08 | **Reviews and insights.** The system must support reviews of productivity, routines and personal progress over time, deriving insights from available evidence and distinguishing measured data, self-report and tentative interpretation, without invented certainty. | S15, S18, S22, S37, S43 |
| R09 | **Activity and context.** With explicit opt-in, the system must make relevant current and recent activity, application or window and screen context available for assistance, history and work resumption; minimize capture and retention; distinguish factual activity from inferred intention; and provide pause and deletion controls. Screen monitoring must not be required. | S13, S14, S33, S34, S43 |
| R10 | **Agentic interaction.** The system must offer text conversation with selected contextual inputs, natural-language task execution, queries, multi-step planning, cancellation and clarification, streaming responses where supported, and visible real outcomes, pending work and errors. Ordinary chat must not invoke unrelated tools. | S01 to S03, S07 to S10, S24, S27 to S30 |
| R11 | **Character continuity.** The system must support ongoing personal topics, meaningful follow-ups, casual discussion, shared activities and quiet presence, listening-versus-advising preferences, constructive support and configurable initiative, using the same agent, context and memory as every other interface. Something remembered about a particular day can be followed up around that day. | S01, S04, S06, S17 to S19, S39, S40, S43, S48 |
| R12 | **Personality, character, voice.** The system must manage character model and appearance, expressions, animation and presence independently from personality and style, support preferences and voice configuration, and permit plain responses, no avatar, no speech or any independent combination. The rendered character can be shown in full body, and an optional companion visual (the orb) reflects the agent's state beside the character or in its place. The character's movement is continuous: a change of state or mood is a movement, never a jump. On the desktop it can be carried, and set down on the top edge of another window it sits there until that window goes. Voice input uses STT; speech output uses TTS with interruption and cancellation. The character is replaceable and no particular model is coupled to the application; asset and provider selection stays open. | S03 to S06, S17, S43, S47 |
| R13 | **Personal memory.** The system must selectively retain and retrieve useful facts, preferences, aspirations, experiences, temporary circumstances and tentative interpretations, with source and date where useful. The user can inspect, correct or remove an extracted memory, exclude information from future personalization, or delete its source where supported, with the chosen scope made clear. Forgetting and corrections must survive reprocessing of retained sources; an inference must never silently become a confirmed fact; memory is distinct from authoritative application state. Conversations have memory modes: a normal chat can be referenced by other chats and carries a switch that controls only whether it updates long-term memory; a private chat never updates long-term memory and is never referenced by other chats, and is otherwise kept like a normal chat. Memory is updated during a chat and, when the user allows it, from eligible conversations and journal entries the user typed, in the background. Where it does not harm performance, long-term memory and the documents the character writes keep a history, apart from the application's development history, in which the user can see what was remembered or written before and what was added, changed or removed, and when. This history never brings what was removed back into use. | S18 to S20, S38, S39, S43, S45, S46, S48 |
| R14 | **Shortcuts and widgets.** The system must provide configurable shortcuts for internal operations, scoped desktop actions (such as opening a configured application or location), agent invocation with permitted context and authorized automation sequences where implemented; create, edit, assign and disable them in the configuration workspace, linking to automation definitions rather than duplicating them; and offer direct quick actions, a gesture or shortcut wheel, a quick interaction surface, tray and compact individual widgets (such as timer, next task or plan, habit progress), not a widget-hosting dashboard. Deterministic actions must not require an LLM; the agent uses the same capabilities and all surfaces share state. | S23 to S25, S28, S30, S43 |
| R15 | **Reminders and notifications.** The system must let the user create, edit and cancel reminders and snooze, dismiss and review due and completion notifications, respecting notification preferences and interruption policies. Durable scheduling must survive restarts as appropriate. | S29, S31, S32, S36, S40, S42, S43 |
| R16 | **Automation and proactive behavior.** The system must support user-configured triggers, conditions, actions and enable/disable controls, and event-, time-, activity- and context-based assistance and follow-ups. Rules distinguish trigger, conditions, authorized action and delivery preferences; unattended actions stay within explicitly authorized scope and materially expanded scope needs fresh authorization; disabling or revoking a rule prevents new dispatches, including pending uncommitted actions; failure or suppression is recorded without inventing a result. Relevance, permissions and interruption policy are evaluated separately from composing a message, and a trigger does not imply a visible interruption. | S31 to S42 |
| R17 | **Modules and tools.** The system must let the user enable and configure supported capability modules and provider or tool integrations, expose available capabilities to the agent and handle unavailable tools clearly. New modules must not require redesigning unrelated functionality; a universal plugin platform is not required for the initial release. Optional capabilities that nothing else depends on (personal records, activity observation, and the link to Endroll) are modules; the rest is always on. With the Endroll module on, the character can read the user's time record and running timers in Endroll, the user's separate time tracking application, and on request start and stop the user's timer there and start a countdown; it does so only through Endroll's own agent program, whose location the user can set, and it changes nothing else in Endroll. This application's focus timer and activity history stay separate from it. A disabled module is removed from the interface, the character's tools and scheduled delivery while its data is kept and stays changeable by the user, and the application stays useful with any combination of modules. | S26 to S28, S41, S44 |
| R19 | **The owner's other applications.** The system must let the character work with the owner's other applications that offer the shared connection (Engram first; Envoy and Endroll later): read anything the owner can read in them, start their workflows, do what the owner can do by hand, change their settings when told to, and undo changes there. Work an application has its own AI for is handed to that application: the character works out what the owner wants, words the request for the application and adds what it needs to know, the owner's own words go with it, and the application does the work with its own model. She starts the application when it is closed, answers its factual questions from the conversation when she can and otherwise asks the owner, never answers its choices or confirmations herself, tells the owner when the work is done, and opens the application at its review when there is something to choose. Only the owner's own words can skip a review. For each application the settings show where it was found (found by the program, changeable by hand) and a switch "Franziska can use this" (on when the application is found). With the switch off the character is given none of that application's functions, is not told about it, and cannot start, read or change it; the character can neither see nor change the location or the switch, and no request overrides them. Keys and passwords in the other application are never readable. | S44 |
| R20 | **Model presets.** No model is built in. The system must reach models through Claude (the Claude Code program with the owner's subscription), OpenRouter and Ollama, using presets the owner defines (name, provider, model, reasoning level; Quick, Standard and Deep to start with) that are shared with the owner's other applications, and must let the owner choose the preset for each of the character's AI tasks on a Models page that lists every task and what it runs on. A preset can be named for one request. A model that fails stops the task with the reason; nothing switches by itself. | S04, S28 |
| R18 | **Operations and settings.** The system must show meaningful background jobs, status and errors with cancellation where possible, and provide settings for general behavior, permissions, data controls, providers, notifications, shortcuts and widgets and system lifecycle, kept distinct from personality, character and voice settings. The application must present two windows with different purposes: **Franziska**, the agent window (the primary window), with the main workspace (agent interaction, personal records and functional capabilities), and **Franziska Studio**, the Studio window (the configuration window), with the configuration workspace (application, agent, character, voice and system configuration), each with its own navigation, with direct navigation to a relevant configuration section. Each can be started on its own, from its own executable and from the tray, and used and closed without the other; both belong to one running application and share its data, services and agent. Opening or using Studio leaves the main workspace's destination and interaction state as they are, and interrupts no timer, conversation or background operation. The internal workings (such as what the character was given for a reply and the operations it ran, memory and learning, rules, schedule and jobs) can be inspected and, where they can be changed, managed in Franziska Studio, without cluttering Franziska, the desktop character or everyday interaction. | S04 to S06, S20, S26 to S30, S40 to S43, S50 |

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
- Windows-first, local-first, single-user desktop application; one Tauri application, running as
  one process per data profile, contains Franziska (the primary window), Franziska Studio (the
  configuration window) and all lightweight surfaces (R18).
- Franziska and Franziska Studio are two windows of that one application, built from one frontend
  and sharing the same state, services and agent. Each has its own executable to start it, but
  neither is a separate application: the second one started joins the process already running.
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
- Until the owner says otherwise: public distribution, compliance, and backward compatibility or data
  migration built into the application. Existing local data is converted directly where needed.
- Email, as a feature or as an example integration.
- Cloud sync, multi-user service, a marketplace, a comprehensive medical or fitness platform, and a
  continuous screen archive.
- Audio-native AI in the initial releases.
- A universal plugin platform and an external workflow engine for the initial release.
- External integrations other than the one with Endroll in R17 and the owner's applications in R19. Within R17: Endroll's recorded
  activity history, editing or deleting its time entries, and anything built into Endroll for this
  application (possible later, not required).

## Acceptance criteria
A criterion holds only when its check has been run and observed. Scenario checks follow the rules in
[SCENARIOS.md](SCENARIOS.md); which scenarios are due at which milestone is set by the gates in
[PLAN.md](PLAN.md).
- AC1 (R01 to R18): Every requirement's scenarios (Scenario column above) pass at the milestone
  that delivers it, and no requirement is called complete while a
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
- AC14 (R18): Given the application is not running, when Franziska Studio is started, then Studio
  opens and Franziska stays closed until asked for; when Franziska is started, then it opens
  without Studio. Given the application is running, when either is started again, then that window
  comes forward in the same process and no second process stays. Closing one leaves the other
  open and usable. Check: manual steps in the M19 gate.
- AC15 (R17): Given the Endroll module is on and Endroll's agent program is where the setting says,
  when the character is asked what is being tracked, to start or stop the user's timer, or to start
  a countdown, then Endroll's record shows exactly that and the character's answer comes from it;
  given the program is missing, slow or refuses, then the request fails with a plain reason and no
  false success; given the module is off, then the program is not run at all. Check: the
  `ext::endroll` tests (`pnpm rust:test`), which include Endroll's real program on a temporary data
  folder, and the operations run in a test build.
- AC16 (R19): Given a stand-in application serving the shared connection in a temporary shared
  folder: with the switch on, the character's tools for it exist, a read returns its data, a request
  carries the owner's own words as typed (not the model's wording) and is followed to its review, a
  setting is changed and undone, and a closed application is started; with the switch off, or the
  application not found, no tool for it is offered, the prompt does not mention it, and no call
  reaches it; the location and the switch cannot be read or changed through any tool. Check: the
  `ext::apps` tests (`pnpm rust:test`).
- AC17 (R20): Given a temporary shared folder, the character's tasks appear on the Models page, a
  task follows the preset chosen for it, and a task with no model chosen says so. Check: the
  `models` tests (`pnpm rust:test`).

## Open questions
- Model, STT and TTS providers, character asset and renderer, memory algorithms and whether Python is
  used at all are open by intent (see ARCHITECTURE.md); they are decided at the milestone that needs
  them.

## Changing this specification
Requirement changes need the user's agreement. Once application code exists, record the reason as a
history record and, if an earlier requirement is replaced, say which one. Refine a covered
requirement in place. Ids are permanent names: never renumber one and never reuse a retired one (N3
and AC4 are retired). The identifier scheme for all documents is in [README.md](README.md).
