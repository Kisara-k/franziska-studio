---
updated: 2026-12-22
---

# Plan

The order in which the application is built, what each milestone depends on and the gate it must
pass. Requirements are in [SPEC.md](SPEC.md), design in [ARCHITECTURE.md](ARCHITECTURE.md) and
[DESIGN.md](DESIGN.md), scenarios in [SCENARIOS.md](SCENARIOS.md). A milestone gets a detailed plan
in [plans/](plans/README.md) when it is about to start. This document holds sequencing, criteria and
one status per milestone, changed only at a milestone boundary; work in progress and day-to-day
state are in [HANDOFF.md](HANDOFF.md). Topics that are set aside and belong to no milestone are in
[DEFERRED.md](DEFERRED.md); nothing there is scheduled or checked by a gate.

The character and its interactions are built first (M1 to M4); the productivity, personal-management
and automation capabilities are extensions added on that core (M5 onward). Implementation starts at
M1 directly from the specification: interface decisions are made while implementing, within
DESIGN.md, and no design artifact is a prerequisite.

## Milestones
A milestone id is a permanent name, not a position: if the order changes, rows move and ids stay; a
new milestone takes the next unused number.

| Id | Goal | Covers | Needs | Status | Detailed plan |
|---|---|---|---|---|---|
| M1 | Character core: desktop foundation, text conversation, personality, desktop presence with a temporary visual | R10 (conversation), R11 (conversation, support preferences), R12 (personality, character), R17 (provider), R18 (part), N1, N6, N7, N9, AC13 | none | built ([evidence](handoffs/archive/2026-11-30-m1-to-m7.md)) | [m1-character-core](plans/archive/m1-character-core.md) |
| M2 | Voice: speech in and out with interruption | R12 (voice) | M1 | built ([evidence](handoffs/archive/2026-11-30-m1-to-m7.md)) | |
| M3 | Rendered character, after a prototype | R12 (character), N9 | M1 | built ([evidence](handoffs/archive/2026-11-30-m1-to-m7.md)) | |
| M4 | Continuity and personal memory | R11 (topics, continuity), R13 | M1 | built ([evidence](handoffs/archive/2026-11-30-m1-to-m7.md)) | |
| M5 | First extension: tasks, focus timer and reminders, directly and through the character | R01 (part), R02 (timer), R03 (basic), R10 (task execution), R15, N2, N5, N10 | M1 | built ([evidence](handoffs/archive/2026-11-30-m1-to-m7.md)) | |
| M6 | Planning, shortcuts, widgets, quick interaction | R01, R02, R03, R14 | M5 | built ([evidence](handoffs/archive/2026-11-30-m1-to-m7.md)) | |
| M7 | Personal management, wellbeing and activity context | R04 to R09 | M5; M6 for replanning and widgets | built ([evidence](handoffs/archive/2026-11-30-m1-to-m7.md)) | |
| M8 | Automations and proactive interaction | R11 (follow-ups, initiative), R15, R16, N4, N5 | M5; M4 for follow-ups | built ([evidence](history/records/2026-12-01-automation-rules.md)) | [m8-automations](plans/archive/m8-automations.md) |
| M9 | Integrated alpha. Its building part is complete; what remained was running the scenarios, which is now the standing [acceptance record](ACCEPTANCE.md), not a milestone. The id stays reserved. | none | | moved out | |
| M10 | Evolve through use. A standing practice, not a milestone: see "Outside the milestones". The id stays reserved. | none | | moved out | |
| M11 | Modular interface: a disabled module leaves the interface, the tools and the schedule | R17 | M1 to M7 | done ([evidence](handoffs/archive/2026-12-01-m11-to-m13.md)) | [m11-modules-memory-character](plans/archive/m11-modules-memory-character.md) |
| M12 | Chat memory modes and layered long-term memory | R13 | M4; M11 for the memory switch | done ([evidence](handoffs/archive/2026-12-01-m11-to-m13.md), [live checks](history/records/2026-12-01-live-memory-checks-and-orb-backing.md)) | same plan |
| M13 | Full-body character and the orb | R12, N9 | M3 | done ([evidence](handoffs/archive/2026-12-01-m11-to-m13.md)) | same plan |
| M14 | Profiles (separate chats and memory): built on `feat/m14-profiles`, not merged. The id stays reserved. | none | | set aside ([DEFERRED.md](DEFERRED.md)) | |
| M15 | Help from what the character already knows: journal memory, dated follow-ups, lighter plans, answers about a period | R06, R11, R13 | M7, M8, M12 | done ([evidence](history/records/2026-12-01-journal-memory.md), [gate](ACCEPTANCE.md)) | [m15-journal-memory](plans/archive/m15-journal-memory.md) |
| M16 | Adoptions from the reference projects: a turn that fails less, initiative that backs off, a budgeted prompt, a cheaper character at rest | R10, R11, R12; changes to R11 and R18 need the owner's agreement | M1 to M8 | in progress: group A (a turn that fails less) built and tested on 2026-12-02; the other groups wait for the owner | [m16-reference-adoptions](plans/m16-reference-adoptions.md) |
| M17 | A character that moves well: behavior apart from rendering, eased motion, moods with a body, carrying and sitting on windows, a full-body built-in 2D character | R12, N9 | M3, M13 | built on 2026-12-02 ([evidence](history/records/2026-12-02-character-behavior-apart-from-rendering.md), [2D character](history/records/2026-12-02-built-in-character-from-a-sprite-sheet.md)); Live2D waits for the owner | [m17-avatar-behavior](plans/m17-avatar-behavior.md) |
| M18 | Open workings: a history of what the character remembers and writes, and the application's workings visible and manageable in the Studio window | R13 (history), R18 (internal workings) | M8, M12; M19 for what is shown in Studio | built on 2026-12-11 ([evidence](history/records/2026-12-11-memory-history-by-triggers.md)) | [m18-open-workings](plans/m18-open-workings.md) |
| M19 | Franziska and Franziska Studio as two windows that start separately, in one process | R18 (two windows), AC14 | M1 | built on 2026-12-10 ([evidence](history/records/2026-12-10-franziska-and-studio-start-separately.md)) | |
| M20 | Endroll: the character reads the owner's time record and timers in Endroll and starts and stops their timer and a countdown | R17 (Endroll), AC15 (retired) | M11 | built on 2026-12-15 ([evidence](history/records/2026-12-15-endroll-through-its-cli.md)); replaced on 2026-12-22 by the shared connection ([record](history/records/2026-12-22-endroll-over-the-shared-connection.md)) | [m20-endroll](plans/m20-endroll.md) |
| M21 | The owner's other applications: the character reads, uses and hands work to Engram, Endroll and Envoy through the shared connection, with a location and a switch per application | R19, AC16 | M11; the `agent-kit` library | built on 2026-12-22 for Engram, Endroll and Envoy added the same day ([evidence](history/records/2026-12-22-applications-over-the-shared-connection.md), [live walk](history/records/2026-12-22-live-walk-with-engram.md)); looking something up (F3 of the plan) is not built | [m21-apps](plans/m21-apps.md) |
| M22 | Model presets: Claude, OpenRouter and Ollama through the shared library, presets per task, the Models page | R20, AC17 | M21; `agent-kit` 0.1.0 | built on 2026-12-22 ([evidence](history/records/2026-12-22-models-through-the-shared-library.md)); live on Claude only, OpenRouter and Ollama not run | [m21-apps](plans/m21-apps.md) |

Status: `planned`; `next` (the milestone to start next); `active`; `built` (implemented and checked
by tests and live smoke checks, but the gate's scenarios were not recorded one by one as
[SCENARIOS.md](SCENARIOS.md) requires; the [acceptance record](ACCEPTANCE.md) holds them); `done`
(gate run and its results recorded where the link points); `set aside`; `moved out` (no longer a
milestone; the row says where it went). Each milestone leaves the repository working and demonstrable.

## Sequencing rules
- M1 to M4 together are the character; no extension is a prerequisite for any of them. M2, M3 and
  M4 are independent of one another.
- M1 begins with the Tauri bootstrap following the current official Tauri documentation; the
  resulting commands are recorded under Commands in [../AGENTS.md](../AGENTS.md) and in the README
  quick start. The window shell, both workspaces' navigation and the shared design system come
  next, so every later destination and configuration section is added to an existing structure.
  A configuration section arrives with the milestone that delivers what it configures.
- From M1 the agent runs through the one validated operation path, even while it has few
  operations to call, so an extension adds operations and tools without changing how the character
  converses, is presented or is authorized. No mock agent and no mock extension.
- M5 sets the pattern for every extension: domain service and direct controls first, then the same
  operations exposed to the character with permission and confirmation. It also introduces the
  scheduler. It may start as soon as M1 passes.
- A gate that depends on a slice from another milestone marks the missing branch deferred, not
  passed.
- Open contracts listed under "Risks and open questions" in ARCHITECTURE.md are settled in the
  detailed plan of the milestone that needs them.

## Milestone gates
A gate is judged against the milestone's own slice, using the recording rules in SCENARIOS.md. A
pass is never inferred from a stub or from compilation, and an environmental blocker is reported as
blocked; it justifies neither wider scope nor calling the milestone complete. M1 is specified in
full; later gates are refined in their detailed plan when the milestone starts.

### M1: character core
- **Conversation.** One configurable model provider, credentials in the OS credential store; a stub
  only in automated tests. Text conversation with streaming and cancellation; ordinary chat changes
  nothing; history survives a restart. With no reachable model, a clear unavailable state and no
  false success.
- **Character.** Present on the desktop through a temporary visual driven by the presentation
  state; can be shown, hidden and replaced; its failure leaves the application usable. No finished
  character model required.
- **Personality.** Changing personality or support preference changes style and nothing else. One
  conversation and history, no second agent, no unrequested output.
- **Window.** Main and configuration workspaces, each with its own navigation; AC13 by manual steps
  (open a conversation, send a message, open configuration directly and through a link while the
  reply streams, change a setting, return). Character Setup, Personality and AI
  Providers are real; anything not built is shown as planned, never faked.
- **Foundation.** A second launch in the same profile focuses the running instance; a dev or test
  profile cannot read or reset personal data; backup and restore verified in an isolated profile;
  launch, build, test and data locations documented; idle CPU and memory baseline recorded with the
  character hidden and visible.
- **Scenarios.** S01, S04 to S06 (character and personality), S17, S26 (provider availability), S28
  (unavailable agent), S29, S40 (no unrequested output), S42 (second launch, profile isolation,
  restore). Live-provider checks blocked by missing credentials are named.

### M2: voice
Speech uses the same agent and operation path. Interrupting stops that speech and nothing else;
voice failure leaves text usable. One speech-to-text and one text-to-speech implementation suffice;
no audio-native model. Scenarios: S03 and the voice parts of S05 and S06.

### M3: rendered character
A licensed asset and a renderer chosen after a small prototype, driven by the same presentation
state, with basic animation and lip sync where practical. The renderer stays optional; changing
assets affects no stored data; resource use is recorded against the M1 baseline. Scenarios: the
character parts of S04 to S06, and combined behavior with M2 once both exist.

### M4: continuity and memory
The Character destination shows real ongoing topics. Memory is retrieved selectively with source
and date; the user can inspect, correct, exclude and remove it with the scope made clear; an
inference never silently becomes a fact. Backup and restore cover the new records. Scenarios: S19,
S20, and S18 as far as conversation records allow. Scheduled maintenance (S38) and triggered
follow-ups (S39) wait for M8.

### M5: tasks, focus timer and reminders
Directly, with no model: task create, edit, complete and delete; focus start, pause, resume, stop
and complete; the reminder flow. Then the same through the character, with real results, shared
state, clarification, confirmation with scope and revalidation, and correct behavior on failure,
cancellation and offline. Timers and reminders survive restart and sleep without duplicates, and a
second launch dispatches nothing. Backup and restore cover the new records. AC13 repeated with a
running timer. Scenarios: S02, S07 (decomposition), S10 to S12, S27 to S32, S42.

### M6 to M8: later extensions
| Id | Gate in brief | Scenarios |
|---|---|---|
| M6 | Plans reflect real tasks and approved changes; manual plan editing is reliable before the character plans; deterministic shortcuts run without a model; widgets and quick interaction use the same services. | S07 to S15 (task, time and history parts), S23 to S25 |
| M7 | Each slice works directly first, then through the character. Dated context is not treated as current; wellbeing may influence a proposed plan but never changes it; aspirations do not silently become tasks; activity observation is opt-in. | S09, S13 to S18, S21, S22, S25 (habit widget) |
| M8 | The scheduler and events grow into configurable rules, with the Automations destination and the full notification and background-operation panels. Eligibility, optional generation and delivery are separate; policy precedence, quiet hours, missed events and failures are verified; forgetting survives scheduled reprocessing. | S26 (as applicable), S27 to S42 |

### M11 to M13: modules, memory modes, full-body character
Requested on 2026-12-01 ahead of M8. Gates: S44 (M11), S45 and S46 (M12), S47 with a repeated idle
measurement (M13). M12 delivers the memory maintenance job of S38 as a bounded job; M8 adds only
its scheduling policy.

### M15: help from what the character already knows
Journal entries become a memory source, topics can be followed up on their day, a bad day gets a
proposed lighter plan and questions about a period are answered from records. Scenarios: S06, S09,
S18, S45, S46, S48, S49.

### M18: open workings
Scenarios: S20 (with its history), S38 (forgetting still holds) and S50.

### M19: two windows that start separately
AC14 by manual steps in a dev or test build: start Studio with nothing running (Studio alone
opens), start Franziska (it joins the same process), start each again (its window comes forward, no
second process stays), close each with the other open, and with "keep running" off close both (the
application ends with the second). AC13 still holds. The release build has both executables.

### M21 and M22: other applications and model presets
AC16 and AC17 by their tests (`pnpm rust:test`: `ext::apps`, and the `models` tests in
`src-tauri/src/agent/models.rs`), then a live walk with Engram in dev builds of both. What was
observed, what was not run and the open risks are in the [plan](plans/m21-apps.md).

## Outside the milestones
Work that verifies or tends what is built instead of building it. None of it has a gate or an end
state, and none of it blocks a milestone from starting.

### Acceptance record
Formerly M9. [ACCEPTANCE.md](ACCEPTANCE.md) holds the latest observed result of every scenario,
S43 included, and is brought up to date after changes. A milestone marked `built` becomes `done`
when the scenarios of its gate are all passed there.

### Evolve through use
Formerly M10. Keep a working release in regular use and note what is observed in
[ISSUES.md](ISSUES.md). Classify issues as blocking (wrong behavior, data or security), important
(repeated friction) or refinement; fix blockers at once. Measure before large rewrites and change
the design where use contradicts it.

### Personal-use readiness
Before relying on a build with real personal data (normally right after M1): a
launchable build that needs no development server, isolated personal, dev and test data, backup and
restore verified in isolation, and correct tray, quit and restart behavior. Keep a known working
release and a backup it can read. Repeat the affected checks whenever persistent data, packaging or
background behavior change.
