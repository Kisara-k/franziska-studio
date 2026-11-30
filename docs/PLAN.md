---
status: active
updated: 2026-11-30
---

# Plan

The current implementation plan: milestones and the tasks of the current milestone. Requirements are
in [SPEC.md](SPEC.md), design in [ARCHITECTURE.md](ARCHITECTURE.md) and [DESIGN.md](DESIGN.md),
scenarios in [SCENARIOS.md](SCENARIOS.md). Detailed plans for a milestone go in
[plans/](plans/README.md); finished ones move to `plans/archive/`. Completed work is recorded in
[HANDOFF.md](HANDOFF.md) and `history/`, not kept here.

Build a usable version, keep it working, then add functionality. SPEC.md describes the long-term
product; this is an initial ordering, not a promise that everything is built in one session.
Design-only work is not implementation.

## Milestones
| Id | Goal | Covers | Status | Detailed plan |
|---|---|---|---|---|
| M0 | Interface design (Codex, OpenPencil): editable design, component vocabulary, frames and flows, DESIGN.md handoff | DESIGN.md, F1 to F9 | active | none (tasks below) |
| M1 | Working desktop foundation and first direct slice: tasks, focus timer, reminders, persistence, backup | R01 (part), R02 (timer), R03 (basic), R15, R18 (part), N5 to N7, N9 | planned | to write at start |
| M2 | Text agent on the shared operations | R10, R17 (provider), N1 to N3 | planned | to write at start |
| M3 | Personality and companion prototype, temporary character surface | R11, R12 (personality, character) | planned | none yet |
| M4a | Voice: STT and TTS with interruption | R12 (voice), N3 (speech) | planned | none yet |
| M4b | 3D character renderer after a prototype | R12 (character), N9 | planned | none yet |
| M5 | Planning, shortcuts, widgets and everyday workflow | R01, R02, R03, R14 | planned | none yet |
| M6 | Personal management, wellbeing and personal context | R04 to R09, R13 | planned | none yet |
| M7 | Automations and proactive interaction | R15, R16, N4, N5 | planned | none yet |
| M8 | Extensions and integrated alpha | R01 to R18, AC1, AC12 | planned | none yet |
| M9 | Evolve through use | all | planned (ongoing once a baseline exists) | none |

Status: `planned`, `active`, `done`. Each milestone leaves the repository working and demonstrable.

## Sequencing rules
- M0 supplies the design handoff for M1; M1 establishes reliable direct operations; M2 depends on M1;
  M3 on M2. M4a and M4b can be built separately after M3 and are not prerequisites for unrelated
  productivity work.
- M5 and M6 may be interleaved after M2, as long as each slice has its services and context
  permissions. Wellbeing-aware replanning (M6) needs the relevant M5 planner slice; habit-widget checks
  need the widget foundation. Individual M7 rules may be built once their target operations exist, but
  full M6 and M7 gates need all their dependent slices: mark missing branches deferred, not passed. M7
  depends on the M1 scheduling baseline. M8 integrates all required slices, including M4. M9 can begin
  whenever a usable baseline exists.
- Design for agentic entry from M0 and M1; keep M1 deliberately small and go to M2 right after the first
  reliable direct workflow. No mock agent, and no expansion of conventional productivity features
  before the agentic experience has been tried.
- M1 supplies simple notification and status access; M7 expands them into full shared panels. A real
  M1 or M2 error is visible from the start, not deferred to M7.

## Milestone gates
A gate is evaluated against the selected slice, not future features. Mark each scenario passed, failed,
blocked or deferred (see SCENARIOS.md); never infer live or device-specific passes from stubs or
compilation, and report environmental blockers separately. A blocker does not justify expanding scope
or calling a milestone complete.

- **M0**: the user can inspect the real design; the implementation agent has usable visual references
  for the first workflow (components, layout, styling); the first workflow including reminder
  management and the later settings and interaction surfaces are clear; agent entry and actual-result
  presentation are designed. No application code. Secondary design decisions may stay open.
- **M1**: the app runs locally; manual task CRUD, focus start, pause, resume, stop and complete, and the
  reminder flow work; UI state agrees across visible surfaces; data persists after restart; sleep,
  restart, missed due times and notification duplication tested where feasible; no model needed.
  Scenarios S10 to S12 (manual only), S28 (local operations), S29 (window and tray lifecycle), S31,
  S32, S42; S30 manual conflicts if several entry paths exist. A second launch in the same profile
  cannot dispatch; an isolated dev/test profile cannot access or reset personal data; development
  notifications are disabled or marked. Backup and restore of representative M1 data verified in
  isolation, including review of restored pending work. Launch, build, test and each data profile's
  location documented; idle CPU and memory baseline measured with conditions. Other navigation items
  are marked planned, not faked; the designed agent entry point is reserved without mock function.
- **M2**: one configurable model provider (a real test account if available, no hard-coded secret); a
  stub only for automated integration tests. Ordinary chat uses no unrelated tools; manual and agent
  paths share state; create and complete a task, start a timer and set a reminder with real results;
  clarification, failure, cancellation and offline paths behave; direct results stay accessible when
  the model fails; denied disclosure never reaches the provider on initial or later calls, including
  sensitive tool results; approval scope and revalidation verified. Scenarios S01, S02, S07 (task
  decomposition only), S10 to S12, S13 (outbound disclosure with synthetic context and tool results),
  S27 to S30, basic provider availability from S26. Live-provider tests blocked by missing credentials
  are named. Quick interaction entry here if straightforward, otherwise M5.
- **M3**: switching personality changes style without changing validated action effects; the character
  can be hidden or replaced; same conversation and history, no second agent; no unnecessary
  interruptions; avatar failure leaves the app useful. Character and Personality pages are real
  controls. Scenarios S04 to S06 (character and personality), S17 (support preference), S40 (no
  unrequested companion output; full quiet-mode handling is M7). No finished 3D model required.
- **M4a**: speech uses the same agent and operation path; interruption stops the relevant speech without
  cancelling unrelated jobs or committed or durable operations; voice failure leaves text and direct
  actions usable; denied external speech disclosure sends nothing prohibited. Scenarios S03, S05, S06
  (voice portions), S13 (speech disclosure), S27 (voice-initiated actions). One working STT and one TTS
  implementation suffice; no audio-native model.
- **M4b**: a licensed character asset and renderer chosen after a small prototype; rendering driven by
  idle, listening, thinking, speaking and expression state, basic animation and lip sync where
  practical. The renderer is optional and its failure leaves text and direct actions usable; changing
  assets does not affect stored data; resource behavior recorded against the M1 baseline (hidden and
  visible). Scenarios S04 to S06 (character portions). M4a and M4b results are recorded independently;
  combined behavior verified once both exist. An early isolated renderer spike is optional.
- **M5**: plans reflect actual tasks and user-approved changes; timer state shared; deterministic
  shortcuts run without AI, including configured scoped desktop launches; widget actions use the same
  services; responsiveness measured. Scenarios S07 to S15 (task, time and history portions), S23 to S25;
  conflicts and recovery tested. Manual plan editing is reliable before AI planning. Automation
  assignments are linked once M7 rules exist; triggered resumption S34 belongs to M7.
- **M6**: each feature slice manual first, then agent access and cross-domain use. Data can be recorded
  and corrected; dated context is not treated as current; wellbeing can influence a proposed plan
  without changing it; aspirations are not silently tasks; memory uses selective retrieval; privacy
  settings constrain collection, retention, retrieval and disclosure; forgetting survives reprocessing.
  Scenarios S09 (wellbeing-aware replanning), S13 to S22, S25 (habit widget where implemented). Source
  and retention decided, and backup and restore extended for new records and assets before personal
  use, including restored exclusions and absent newer records. No wearable or screen-archive
  integration required. Scheduled S35 to S39 belong to M7.
- **M7**: extend the existing scheduler and events into configurable rules; Automations page; full
  Notifications & Reminders and Background Operations panels. Start with a few useful triggers; no
  universal workflow engine. Direct scheduled operations work offline; eligibility, optional generation
  and delivery are separate; recurrence, duplicate prevention, policy precedence, quiet hours, missed
  events, failure and cancellation verified; a foreground request, background review, due reminder and
  speech interruption run concurrently with independent results. Restored schedules and execution
  records exercised before enabling rules in a restored profile. Scenarios S26 (as applicable), S27 to
  S42.
- **M8**: complete missing pages and module configuration; add approved integrations one at a time;
  improve cross-domain reviews and follow-ups as evidence permits; label unsupported features. No email,
  no audio-native AI. Gate: S43 plus regressions of all earlier scenarios and coverage of R01 to R18;
  every deferred or partial branch revisited with an explicit result. A milestone with an approved
  deferred scope is never labeled full-scope acceptance.
- **M9**: keep a working release in regular use; classify issues as blocking (incorrect behavior, data or
  security), important (meaningful usability or repeated friction) or refinement; fix blockers now and
  schedule the rest. Measure before large rewrites; preserve data through tested backups and migrations;
  use Git tags or worktrees for experiments; change the design where lived experience contradicts it.

### Personal-use readiness gate
Not a milestone. Before relying on a build with real personal data (normally at M3, earlier if
desired): a normal launchable build without a development server, isolated personal, dev and test
data, backup and restore verified in isolation, correct tray, quit and restart behavior, and a safe
update and recovery procedure. Keep a known working release and a compatible data backup; older
binaries may not read migrated schemas. Record the evidence in the current milestone's history record.
Repeat the affected checks when adding persistent data, changing migrations, packaging or background
behavior, and test migrations on representative data in an isolated profile before applying them to
personal data.

## Current milestone: M0
Executed in Codex with OpenPencil; no application code. `needs` lists task ids that must finish first.
- [ ] T1 Define visual direction, tokens and the reusable component vocabulary - needs: -; done when:
  tokens and components exist in the editable design; verify: user inspection
- [ ] T2 High-fidelity frames for the shell, P01, P03, P04, P05, P12 to P14, U3 to U6 with the state
  variants - needs: T1; done when: frames cover the variants listed in DESIGN.md; verify: user inspection
- [ ] T3 Lower-fidelity frames for the remaining pages and panels with real representative content -
  needs: T1; done when: no blank placeholder pages; verify: user inspection
- [ ] T4 Walk flows F1 to F9 through the frames - needs: T2, T3; done when: each flow is navigable or
  its gap is recorded; verify: flow checklist in DESIGN.md
- [ ] T5 Fill the DESIGN.md handoff and export references the implementation agent can open - needs:
  T4; done when: no handoff item is pending for the first workflow; verify: open each reference from
  the repository

## Checkpoints
- C1 after T5: the M0 gate holds. Commit the DESIGN.md handoff and references, refresh
  [HANDOFF.md](HANDOFF.md), and write the M1 plan in `plans/m1-foundation.md` (bootstrap per the
  official Tauri documentation, then fill the Commands in AGENTS.md and the README quick start).
- At every later milestone: record meaningful commands and actual results, manual checks still
  needed, limitations, architecture or design deviations and the next slice in the handoff and history.
  Keep the README accurate about launch, build, configuration and supported features.

## Parallel work and ownership
Sequential. M4a and M4b, and slices of M5 and M6, are candidates for parallel work once their
dependencies exist; plan that in their milestone plans.

## Open questions
- M0 and M1 were written to be driven by `prompts/01-DESIGN.md` and `prompts/02-BOOTSTRAP.md`, which are
  not in the repository (see SPEC.md Open questions).
