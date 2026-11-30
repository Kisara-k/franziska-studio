---
updated: 2026-11-30
---

# Plan

The implementation plan: the order in which the application is built, what each milestone depends
on and the gate each must pass. Requirements are in [SPEC.md](SPEC.md), design in
[ARCHITECTURE.md](ARCHITECTURE.md) and [DESIGN.md](DESIGN.md), scenarios in
[SCENARIOS.md](SCENARIOS.md). A milestone that needs more detail gets its own plan in
[plans/](plans/README.md). This document holds sequencing and criteria only; it does not record
progress. Topics that are set aside and belong to no milestone are in [DEFERRED.md](DEFERRED.md);
nothing there is scheduled or checked by a gate.

The character and its interactions are built first (M1 to M4) and kept working; the productivity,
personal-management and automation capabilities are extensions added on that core (M5 onward).
SPEC.md describes the long-term product; this is an ordering, not a promise that everything is built
at once. Implementation starts at M1 directly from the specification: interface decisions are made
while implementing, within [DESIGN.md](DESIGN.md), and no design artifact is a prerequisite for any
milestone.

## Milestones
| Id | Goal | Covers |
|---|---|---|
| M1 | Character core: desktop foundation, text conversation with the character, personality, desktop character presence with a temporary visual | R10 (conversation), R11 (conversation, support preferences), R12 (personality, character), R17 (provider), R18 (part), N1, N6, N7, N9, AC13 |
| M2 | Voice: STT and TTS with interruption | R12 (voice) |
| M3 | Rendered character after a prototype | R12 (character), N9 |
| M4 | Continuity and personal memory | R11 (topics, continuity), R13 |
| M5 | First extension: tasks, focus timer and reminders, directly and through the character | R01 (part), R02 (timer), R03 (basic), R10 (task execution), R15, N2, N5, N10 |
| M6 | Planning, shortcuts, widgets and everyday workflow | R01, R02, R03, R14 |
| M7 | Personal management, wellbeing and personal context | R04 to R09 |
| M8 | Automations and proactive interaction | R11 (follow-ups, initiative), R15, R16, N4, N5 |
| M9 | Remaining extensions and integrated alpha | R01 to R18, AC1, AC12 |
| M10 | Evolve through use | all |

Each milestone leaves the repository working and demonstrable.

## Sequencing rules
- M1 is the core and everything depends on it. M2 and M3 depend only on M1 and can be built in
  either order or in parallel. M4 depends on M1. M1 to M4 together are the character; no extension
  is a prerequisite for any of them.
- M1 begins with the Tauri bootstrap following the current official Tauri documentation; the
  resulting commands are then recorded under Commands in [../AGENTS.md](../AGENTS.md) and in the
  README quick start. The contracts listed under "Risks and open questions" in
  [ARCHITECTURE.md](ARCHITECTURE.md) are settled in the plan of the milestone that needs them.
- The window shell, both workspaces' navigation and the shared design system come first in M1, so
  that every later destination and configuration section is added to an existing structure.
  Configuration sections arrive with the milestone that delivers what they configure.
- From M1 the agent runs through the one validated operation path, even while it has few
  operations to call, so that an extension adds operations and tools without changing how the
  character converses, is presented or is authorized. No mock agent and no mock extension.
- M5 is the first extension and establishes the pattern every later one follows: domain service and
  direct controls first, then the same operations exposed to the character with permission and
  confirmation. It also introduces the scheduler. It may start once M1 passes; it does not wait for
  M2 to M4.
- M6 and M7 may be interleaved after M5, as long as each slice has its services and context
  permissions. Wellbeing-aware replanning (M7) needs the relevant M6 planner slice; habit-widget
  checks need the widget foundation. Individual M8 rules may be built once their target operations
  exist, but full M7 and M8 gates need all their dependent slices: mark missing branches deferred,
  not passed. M8 depends on the M5 scheduling baseline and, for personal follow-ups, on M4. M9
  integrates all required slices. M10 can begin whenever a usable baseline exists.
- M1 shows real status and errors from the start; M5 adds simple notification and operation access
  and M8 expands them into the full shared panels.

## Milestone gates
A gate is evaluated against the selected slice, not future features. Mark each scenario passed, failed,
blocked or deferred (see SCENARIOS.md); never infer live or device-specific passes from stubs or
compilation, and report environmental blockers separately. A blocker does not justify expanding scope
or calling a milestone complete.

- **M1**: the app runs locally. One configurable model provider (a real test account if available,
  no hard-coded secret; credentials in the OS store); a stub only for automated tests. The user
  converses with the character in text with streaming and cancellation; ordinary chat causes no
  side effects; conversation history persists across restart. The character is present on the
  desktop through a temporary visual driven by the presentation state (idle, thinking, speaking,
  expression), can be shown, hidden and replaced, and its failure leaves the app useful. Switching
  personality and support preferences changes style and nothing else; there is one conversation
  and history, no second agent, and no unrequested character output. With no reachable model the
  conversation shows a clear unavailable state, with no false success. Scenarios S01, S04 to S06 (character and
  personality), S17
  (support preference), S26 (basic provider availability), S28 (unavailable agent), S29 (cancel a
  response; window and tray lifecycle), S40 (no unrequested character output; full quiet-mode
  handling is M8), S42 (second launch, profile isolation and restore branches). A second launch in
  the same profile focuses the running instance; an isolated dev/test profile cannot access or
  reset personal data. Backup and restore of representative M1 data verified in isolation. Launch,
  build, test and each data profile's location documented; idle CPU and memory baseline measured
  with conditions, character surface hidden and visible. The primary window has the main and the
  configuration workspace, each with its own navigation; entering configuration, a direct link to
  a section and the return to the previous destination work, and a response in progress is
  unaffected (AC13, manual steps: open a conversation, send a message, open configuration both
  ways while it streams, change a setting, return). The Character, Personality & Behaviour and AI
  Providers configuration sections are real controls. Destinations and sections not yet built are
  marked planned, not faked. Live-provider tests blocked by missing credentials are named. No
  finished character model required.
- **M2**: speech uses the same agent and operation path; interruption stops the relevant speech
  without cancelling unrelated work or committed effects; voice failure leaves text usable.
  Scenarios S03, S05, S06 (voice portions). One working STT and one TTS implementation suffice; no audio-native model.
  Quick interaction entry here if straightforward, otherwise M6.
- **M3**: a licensed character asset and renderer chosen after a small prototype; rendering driven by
  idle, listening, thinking, speaking and expression state, basic animation and lip sync where
  practical. The renderer is optional and its failure leaves text and direct actions usable; changing
  assets does not affect stored data; resource behavior recorded against the M1 baseline (hidden and
  visible). Scenarios S04 to S06 (character portions). M2 and M3 results are recorded independently;
  combined behavior verified once both exist. An early isolated renderer spike is optional.
- **M4**: ongoing topics and the Character destination show real continuity; memory uses selective
  retrieval with source and date; the user can inspect, correct, exclude and remove remembered
  information with the scope made clear; an inference never silently becomes a fact. Scenarios S19, S20, and S18 as far as
  conversation records allow. Backup and restore extended for the new records, including restored
  exclusions. Scheduled maintenance (S38) and triggered follow-ups (S39) belong to M8.
- **M5**: manual task CRUD, focus start, pause, resume, stop and complete, and the reminder flow
  work with no model; then the character creates and completes a task, starts a timer and sets a
  reminder through the same operations with real results. Manual and agent paths share state;
  clarification, failure, cancellation and offline paths behave; direct results stay accessible
  when the model fails; approval scope and revalidation verified. UI state agrees across visible surfaces; data persists after restart; sleep, restart,
  missed due times and notification duplication tested where feasible; a second launch in the same
  profile cannot dispatch. Scenarios S02, S07 (task decomposition only), S10 to S12, S27 to S32, S42. Backup and restore extended to the new records, including review of
  restored pending work. AC13 repeated with a running timer.
- **M6**: plans reflect actual tasks and user-approved changes; timer state shared; deterministic
  shortcuts run without AI, including configured scoped desktop launches; widget actions use the same
  services; responsiveness measured. Scenarios S07 to S15 (task, time and history portions), S23 to S25;
  conflicts and recovery tested. Manual plan editing is reliable before AI planning. Automation
  assignments are linked once M8 rules exist; triggered resumption S34 belongs to M8.
- **M7**: each feature slice manual first, then agent access and cross-domain use. Data can be recorded
  and corrected; dated context is not treated as current; wellbeing can influence a proposed plan
  without changing it; aspirations are not silently tasks; activity observation is opt-in. Scenarios S09 (wellbeing-aware replanning), S13 to S18, S21,
  S22, S25 (habit widget where implemented). Source and retention decided, and backup and restore
  extended for new records and assets before personal use. No wearable or screen-archive
  integration required. Scheduled S35 to S39 belong to M8.
- **M8**: extend the existing scheduler and events into configurable rules; the Automations
  destination; full Notifications & Reminders and Background Operations panels. Start with a few
  useful triggers; no universal workflow engine. Direct scheduled operations work offline;
  eligibility, optional generation and delivery are separate; recurrence, duplicate prevention,
  policy precedence, quiet hours, missed events, failure and cancellation verified; a foreground
  request, background review, due reminder and speech interruption run concurrently with independent
  results. Forgetting survives scheduled reprocessing. Restored schedules and execution records
  exercised before enabling rules in a restored profile. Scenarios S26 (as applicable), S27 to S42.
- **M9**: complete the missing destinations, configuration sections and module configuration; add
  approved integrations one at a time; improve cross-domain reviews and follow-ups as evidence
  permits; label unsupported features. No email, no audio-native AI. Gate: S43 plus regressions of
  all earlier scenarios and coverage of R01 to R18; every deferred or partial branch revisited with
  an explicit result. A milestone with an approved deferred scope is never labeled full-scope
  acceptance.
- **M10**: keep a working release in regular use; classify issues as blocking (incorrect behavior, data or
  security), important (meaningful usability or repeated friction) or refinement; fix blockers now and
  schedule the rest. Measure before large rewrites; preserve data through tested backups and migrations;
  use Git tags or worktrees for experiments; change the design where lived experience contradicts it.

### Personal-use readiness gate
Not a milestone. Before relying on a build with real personal data (normally right after M1): a
normal launchable build without a development server, isolated personal, dev and test data, backup
and restore verified in isolation, correct tray, quit and restart behavior, and a safe update and
recovery procedure. Keep a known working release and a compatible data backup; older binaries may
not read migrated schemas. Repeat the affected checks when adding persistent data, changing
migrations, packaging or background behavior, and test migrations on representative data in an
isolated profile before applying them to personal data.
