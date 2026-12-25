# Architecture

How the system is, or is planned to be, built. States the current outcome only: reasoning and rejected
alternatives belong in [history/](history/README.md), required behavior in [SPEC.md](SPEC.md), the
interface specification in [DESIGN.md](DESIGN.md), upcoming work in [PLAN.md](PLAN.md).

Status: partly implemented <!-- proposed | implemented | partly implemented --> (what exists is under "As built"; milestone status is in [PLAN.md](PLAN.md))

This is an architectural guide, not a mandatory folder tree or a speculative framework. Confirm it
against the actual environment at the M1 bootstrap and choose the simplest working implementation for
each milestone.

## Context and scope
Inside: one Windows desktop application (a primary window hosting the main workspace, a
configuration window hosting the configuration workspace, desktop character surface, quick interaction, shortcut wheel, widgets, tray) with its domain services, scheduler, agent orchestration, policy and
local storage, for one user and one data profile at a time.

Outside, reached only through narrow boundaries:
- **The user**, through the application's surfaces, global shortcuts and speech.
- **Windows**: notifications, tray, global hotkeys, window and activity information (opt-in), the
  OS credential store, launching configured applications and locations.
- **Models**: Claude (through the Claude Code program), OpenRouter and Ollama, reached only through
  the shared `agent-kit` library on presets the owner defines (R20). Speech recognition and speech
  output run locally (M2).
- **The owner's other applications** that serve the shared local connection: Engram, Endroll and
  Envoy (R19).
- **Optional later integrations**: further tools (R17). Email is out of scope.

## Overview
A Windows-first Tauri application: React, TypeScript and Vite for the surfaces, Rust for the native
shell and the core services, SQLite for structured local state with versioned migrations, the file
system for character assets and larger approved artifacts, and OS-backed credential storage. It is a
modular monolith with one application authority; a sidecar or separate rendering process is allowed
only when a library or a measured need justifies it. Agent orchestration may use Rust or a Python
component if its libraries offer practical value; Python is not added for future flexibility, and if
used its lifecycle, packaging, IPC, streaming, cancellation, errors and secrets are part of the
application. A packaged build never depends on a manually running development server.

The character core is built first: interaction controller, agent orchestration, personality,
presentation and the desktop character surface, on the foundation of profiles, persistence and the
capability interface. Domain services (tasks, timers, reminders and the rest) are extensions: each
adds its own state and registers operations with the capability interface, which makes them
available to direct controls and to the character alike without changing the core.

Every capability has three execution paths that end in the same validated operations:

1. **Direct**: widget, button, wheel or tray, then validated operation, service, commit, state-change
   event, then UI or notification. No model required.
2. **Agent**: user input, interaction controller, selected context and relevant tool descriptions,
   model proposes an action, permission and confirmation, validated execution, real structured result,
   then direct UI and status update plus optional conversational response. Multi-step actions expose
   partial results and stop or clarify on deviation; steps and time are bounded. Ordinary conversation
   takes this path without executing tools or loading unrelated context.
3. **Trigger**: event or due schedule, rule eligibility and action authorization, validated
   deterministic operation and/or optional agent interaction, delivery policy evaluated before
   expensive generation where possible and rechecked before presenting unsolicited output, then
   deliver, defer or suppress. A due timer is finalized regardless of delivery policy. Considering an
   interaction, executing, generating and delivering are separate steps.

Agents and automation get no arbitrary shell, file or OS access. User-configured desktop shortcuts are
scoped, validated operations, distinguished as internal actions, explicit external launches or
locations, agent invocation and authorized automation sequences. Model output, screen text and
external tool results are untrusted content, never permission-granting instructions.

## Components
Responsibilities, not required processes or classes. Locations follow the standard Tauri layout and
are fixed at the M1 bootstrap.

| Component | Responsibility (what it owns, and what it does not) | Location |
|---|---|---|
| UI and surfaces | Render, collect input, subscribe to state, invoke validated operations. Owns no authoritative timer or task state and never writes the database directly. | `src/` |
| Input and interaction controller | Identifies modality and intent path; routes deterministic shortcuts directly, conversation to the agent and triggered interactions through policy; owns interaction state and cancellation. | `src-tauri/src/` |
| Agent orchestration | Bounded tool selection, model requests, clarification, multi-step execution and synthesis of actual results. Never a source of application state. | `src-tauri/src/agent/` (Rust; no Python) |
| Capability interface | Narrow typed operations and queries with input, output and error schemas, permissions and availability. Manual UI and agent tool bindings reuse the same domain operations. | `src-tauri/src/` |
| Domain services | Tasks and planning, timers, reminders, habits, outcomes, goals, journal, memory and others as they are built. Own invariants and authoritative state. | `src-tauri/src/` |
| Context and memory | Selects relevant current state, approved activity, personal facts and conversation history, tracking recency, provenance, inferences and explicit corrections. | `src-tauri/src/` |
| Events, scheduler and jobs | Dispatches due actions, holds durable schedule and job state, reports status, handles cancellation and recovery. No LLM in the deterministic timer and reminder path. | `src-tauri/src/` |
| Policy | Enforces action permissions and confirmations and evaluates interruption delivery. Persona preferences may inform it but never override it. | `src-tauri/src/` |
| Presentation | Renders actual response and action state as text, optional voice and optional character, with independent preferences and no duplicate execution. | `src/avatar/`: what the character does is worked out in `behavior/` (pure modules: blink, gaze, face, mouth, posture, held, composed by `performer.ts`; no three.js, no DOM), and the three.js VRM renderer only draws it (`VrmAvatar.tsx` with `vrm/rig.ts`). The built-in 2D character is a sheet of drawn frames (`sprite/furina.ts`): `sprite/director.ts` picks the frame, reusing the blink, gaze and mouth modules, and `SpriteAvatar.tsx` draws it. Also image folders and the orb in `orb.ts`. Sitting on other windows is `src-tauri/src/perch.rs` |
| Persistence | Versioned schema, transactions, module-scoped queries, local files, backups and recovery. | `src-tauri/src/` |

**Frontend and workspaces.** One frontend codebase serves the primary window and every lightweight
surface, with one shared design system: components, styling, layout primitives and interaction
patterns are reused across the main workspace, the configuration workspace and the surfaces.
- The two workspaces ([DESIGN.md](DESIGN.md)) run in two windows (labels `main`, titled
  Franziska, and `config`, titled Franziska Studio) of
  the same frontend; the window label selects the root. Both read and change state only through
  the same capability operations and event subscriptions, against the same core services,
  persistence and agent runtime; neither keeps its own copy of application state or its own
  backend path. Core events are broadcast to every window, so no further synchronization exists.
- Each window keeps only its own navigation state (`app/nav.ts`). A link to the other workspace
  runs the `shell.open` operation: the shell brings the target window forward (creating the
  configuration window on first use, with the request passed in an initialization script) and the
  target window's store applies the request from the broadcast `shell.open` event. The main
  workspace's navigation state is never touched by configuration.
- **Two ways in, one process.** The primary window is Franziska and the configuration window is
  Franziska Studio; each is started on its own. The core must stay single (one database
  connection, one scheduler owner, the profile lock), so there is one host executable,
  `franziska.exe`, and a second executable, `franziska-studio.exe`, that holds no application
  code: it starts the host beside it with `--studio` and ends (`studio_launcher.rs`). `launch.rs`
  reads the request, at startup from the host's own arguments and later from the arguments the
  single-instance plugin forwards from a second launch. Started for Studio, the host shows only
  Studio; a later launch brings its window forward (`shell::open`). `franziska.exe --quit` ends
  the running application as the tray's Quit does; with none running it ends at once, before the
  profile is touched. Both executables come from one
  crate, so nothing is built or styled twice.
- **A hidden window does not draw.** Every show and hide goes through `shell::set_shown`, which
  switches the web view with its window; the page is then `document.hidden`, gets no frames and has
  its timers slowed, but still receives events. Speech, notifications and the scheduler are in the
  core and do not depend on a page
  ([record](history/records/2026-12-24-hidden-windows-kept-drawing.md)).
- On the Windows taskbar the Studio window carries its own application id and relaunch command
  (`taskbar.rs`), so it is an entry apart from Franziska and pinning it pins the launcher.
- The small windows (character, quick interaction, wheel, widgets) are on neither the taskbar nor
  Alt+Tab: each is made in code with one never-shown window as its owner (`taskbar.rs`), which is
  why the character is not in `tauri.conf.json`. Skipping the taskbar alone leaves them in Alt+Tab.
- Closing either full window hides it; Studio's sections stay mounted with unapplied changes.
  With "keep running" off, the application ends when the second of the two is closed. Timers,
  schedules, jobs and in-flight agent interactions are owned by the core, so no window change can
  stop them.
- The configuration workspace is self-contained: its only inputs are the section to open and
  callbacks, and it depends on the shared design system and the capability interface, not on
  main-workspace modules.
- Both windows are undecorated (`decorations: false`) and draw their title bar (`app/TitleBar.tsx`)
  with `data-tauri-drag-region` and the window API; the `default` capability grants dragging,
  minimize, toggle-maximize and close to `main` and `config`.

## As built
What exists after M1 to M8, M11 to M13, M15, group A of M16 and M17 to M22. Verified by `pnpm verify` and by running the application; where a
statement comes from documentation only, the plan or record it came from says so.

**Stack.** Tauri 2.13, React 19, TypeScript 6, Vite 8; Rust core with `rusqlite` (bundled SQLite),
`reqwest` (downloads), `tokio`; the shared library `agent-kit` 0.2.0 for models and for the connection
to other applications, copied into the repository (below); `sherpa-onnx` 2.0 and `cpal` for
local speech; three.js with `@pixiv/three-vrm` for the rendered character. The whole application
links the C runtime statically (`src-tauri/.cargo/config.toml`) because the prebuilt speech library
does.

**One operation path.** Every window calls one Tauri command, `op(name, input)`. It runs a named
operation from the registry in `src-tauri/src/ops.rs`: name, description, risk class (read, write,
confirm), an optional JSON schema that offers it to the character as a tool, an optional target
snapshot that approvals bind to, and the handler. The tray, global key combinations, shortcuts and
the scheduler call the same operations. Operation inputs and results are JSON; the TypeScript types
beside the hooks in `src/core/` are written by hand, not generated.

**Appearance.** `theme.rs` opens one store per profile. Every window is built with the current
stylesheet as a script that runs before the page, so nothing is drawn in another look; the six
see-through windows also get `data-see-through`, which leaves the page without a background. The
library watches its files, and each change, from the panel, another application or by hand, becomes
the event `theme.changed`, on which every page loads the new stylesheet and the shell sets the
background of the two full windows.

**Events.** After a commit the owning module calls `core.emit(topic, payload)`. The shell forwards
every event to all windows on one channel and performs the native part of a few (showing windows,
system notifications, opening a launch target, registering key combinations). Views re-read through
query operations when a topic they subscribed to fires (`useQuery` in `src/core/api.ts`). Replies
stream as `agent.delta` events, not over a Tauri channel, because several windows show the same
reply and a reopened view must be able to join it: the core keeps the text of a reply in progress.

| Module (`src-tauri/src/`) | Owns |
|---|---|
| `profile`, `store` | Profile identity, directory and exclusive lock; SQLite, ordered migrations (`migrations/`), backup with `VACUUM INTO`, staged restore applied before the database opens |
| `ops`, `capability`, `approval` | The registry; the module catalogue and switches (Personal and Activity history; everything else is always on. A module that is off is not offered to the character, is skipped by the scheduler and refuses changes from the character; the user may still change its records) and the permission gate; approvals bound to operation, input and target, single use, expiring, revalidated before execution |
| `agent`, `persona`, `context` | One bounded reply per message (at most six model turns), run by the shared library on the preset chosen for the task: `agent/model.rs` is the one boundary to a model and names no provider, and `agent/host.rs` is the tool host the library calls back into, so every tool call still passes the gate, approval and operation log here whichever provider asked; personality as instructions, selected context; the operation log that makes a repeated execution return the first result. Within one reply: a tool call's arguments are checked against its schema and plain scalars converted before anything runs (`agent/args.rs`); the same call failing twice is marked to the model and a third time ends tool use for the reply; a request that could not be completed before any text was shown is tried once more |
| `conversation`, `memory` | Threads and items, each chat's memory mode (normal or private, and its memory switch); remembered items with source and certainty, exclusions, ongoing topics, the profile, and the guard that refuses saving from a chat that may not update memory |
| `recall`, `embed`, `learn` | Reading only: ranking memory and finding earlier normal chats by keyword (FTS5) and meaning (vectors), fused by rank. The one boundary to the local embedding model. Background learning (the second way memory is written): one bounded job per quiet chat, reading eligible user messages after that chat's watermark |
| `presentation`, `character`, `voice` | The one presentation state; character packs and sample downloads; the speech worker thread (capture, recognition, sentence-by-sentence speech, levels for lip movement) |
| `jobs` | Background jobs with status, progress and cancellation |
| `ext/` | Extensions: `tasks`, `focus`, `reminders`, `notifications`, `planner`, `shortcuts`, `personal` (habits, journal, goals, outcomes), `review`, `activity`, `automations` (rules and their runs), `apps` (the owner's other applications over the shared connection, below), and `scheduler` |
| `crates/agent-kit/` (beside `src/`) | A copy of the shared library, unmodified, at the version `.libraries.json` names: `models` (providers, presets, tasks, keys), `connect` (the local connection between applications, server and client), `history` (a change journal with undo, not used by this application yet), `tools` and `paths`. Changed in the library and copied again, never edited here |
| `theme` | The look: settings and presets through `theme-kit`, the stylesheet put on every page before it is drawn, the background of the two full windows, and the operation `theme.ui` behind the Appearance panel. No tool of the character |
| `crates/theme-kit/` (beside `src/`) | A copy of the shared library, unmodified, at the version `.libraries.json` names. The application's first look is `theme-kit.json` in the project root |
| `shell` | Windows, tray, lifecycle, key combinations. Holds no application state |

| Folder (`src/`) | Holds |
|---|---|
| `core/` | The bridge (`op`, events, `useQuery`), typed readers of core state, and the map from modules to what the interface shows (`modules.ts`) |
| `theme-kit/` | The web part of the shared library `theme-kit`: the settings client, the design tokens and controls (`ui/`) and the Appearance panel. A copy, not edited here |
| `design/` | The style layers (`index.css`), the few values only this application uses (`tokens.css`, `--app-...`; every shared color, size, corner and duration is the kit's `--t-...` or `--ui-...`) and shared components. All of the application's CSS lies in `@layer app` |
| `app/` | The primary and configuration windows: title bar, per-window navigation store, shared panels (notifications and reminders, background operations) |
| `main/`, `config/` | The two workspaces. `config/` imports nothing from `main/`; an ESLint rule enforces it |
| `agent-kit/models/` | The web part of the shared library: the Models page, shown by `config/ModelsSection.tsx` through the one operation `models.ui`. A copy, not edited here |
| `avatar/`, `character/`, `surfaces/` | The character visual and its desktop window; quick interaction, the wheel and widgets |

**Scheduling.** One loop per process, owned by the holder of the profile lock. It keeps no timers:
each tick reads what is due from the database (focus deadlines, reminders, habit reminders), so a
normal deadline, a wake from sleep and a start after downtime are one code path, and each occurrence
is finalized once in the transaction that records its notification. It wakes at the next deadline
and at least every 30 seconds; that wake-up also takes the activity sample when the user opted in.
Nothing is dispatched while a restored backup awaits review.

**Automations.** Rules are rows (`rules`), evaluated on the same tick after focus and reminders:
each rule answers which occurrences are due since its cursor (a time of day, the day's start, a
completed session or task read from its durable record, a stretch of recorded activity, a quiet
topic). An occurrence is claimed in `rule_runs` under a unique id before anything executes, and the
claim re-checks that the rule is still enabled and unchanged. The order of checks is the policy
precedence: restore review, module, rule enabled, the unattended-action permission, conditions; then
the deterministic action; then delivery policy on its notification; then, only for a rule that lets
the character speak, initiative, quiet mode and a configured model. An operation action names one of
a fixed list of reversible operations with its exact input; no rule operation is offered to the
character, so only the user saves a rule. A successful change wakes the scheduler when an event rule
is enabled (one atomic read otherwise). Memory maintenance is not a rule: the learning loop has an
optional time window.

**Profiles.** `pnpm app:dev` and the test overlay change the application identifier, which selects
the data directory (`%APPDATA%\studio.franziska.desktop[.dev|.test]`), the single-instance scope
and the Studio window's taskbar id. Notifications from a dev or test profile are marked. A dev or
test build also sets the folder shared with the owner's other applications to `%APPDATA%\Agentic.dev`
instead of `%APPDATA%\Agentic` (unless `AGENTIC_SHARED_DIR` is already set), so it has its own model
presets and finds only the dev builds of other applications. Provider keys are not per profile:
the library keeps them under one Credential Manager service for every build.

**Memory.** Written by two paths that share `memory::add` and its exclusion, removal and
duplicate checks: the character saving during a chat, and background learning afterwards. A
private chat, or a normal chat with its memory switch off, is closed to both: the first by
`memory::guard`, the second because its messages are stored as not eligible. Search across chats
never sees a private chat, because its messages are never indexed and every query filters on the
mode as well. Meaning vectors need the embedding model, which is downloaded on request and runs in
ONNX Runtime loaded from a DLL in the profile (the speech library links its own static copy);
without it search is keyword only. Background learning has two sources: quiet chats, and journal
entries the user typed (read once, and again when the body changes; never an entry saved from a
chat, and nothing new while Personal is off). An item records its source, a chat (`source_thread`)
or an entry (`source_journal`), and deleting the source removes every item learned from it. An item
about one particular day carries that day (`concerns_on`): it is in the prompt from two days before
to two days after, and the follow-up rule raises it once (`raised_at`). The profile is written from
chats, never from a journal entry. Correcting, removing or excluding a memory drops the one the
application wrote; once memory has been left alone for as long as a chat, a run writes it again from
the confirmed items alone (`learn::write_profile`). The character reads the journal of a period through `journal.read`, bounded and under
the same reading guard as memory search. Decisions:
[chat memory modes](history/records/2026-12-01-chat-memory-modes.md),
[layered memory](history/records/2026-12-01-layered-memory.md),
[journal memory](history/records/2026-12-01-journal-memory.md).

**Models.** No model is built in and this application names no provider. `agent/model.rs` registers
two tasks with the shared library at start, `franziska.chat` (replies, prompted replies, rules that
speak and the persona preview; needs tools; starts on the preset Standard) and `franziska.remember`
(background learning; needs a fixed answer form; starts on Quick), and asks the library to run a task;
the library resolves the preset the owner chose for it (provider, model, reasoning) and talks to
Claude through the Claude Code program, to OpenRouter or to Ollama. A preset with no provider and
model chosen fails the task with a plain reason ("No model is chosen for Chat."); nothing switches
by itself. For a reply the library runs the tool loop and calls back into `agent/host.rs`, which
executes each call through `run_tool_call` as before (schema check, permission gate, approval,
operation log, the repeated-failure notes), one call at a time. Presets, provider settings and the
task list are in `<shared>\models\models.json`, written by every application that uses the library;
keys are in Windows Credential Manager under the library's service `agentic-models` and never reach
the interface, a log or a prompt. Studio's Models section is the library's own page on the operation
`models.ui`, which is not offered to the character; `provider.status` reports whether Chat has a
model. The former single provider setting, its key in this application's own credential service and
the OpenAI-compatible adapter (`agent/provider.rs`, `secrets.rs`) are removed. Automated tests use
`agent/scripted.rs`, or the library on a folder inside the test profile with keys held in memory.
Decision: [models through the shared library](history/records/2026-12-22-models-through-the-shared-library.md).

**Other applications.** `ext/apps.rs` is the only code that knows the connection to the owner's other
applications (the library's `connect`: MCP over HTTP on `127.0.0.1`, a random port and a token that
is new at each start, both read from the application's registration file in `<shared>\apps\`). One
row per application (`engram`, `endroll`, `envoy`: a name, a title and one line about it) builds nine operations, `<app>.describe`, `.read`,
`.workflow`, `.request`, `.progress`, `.open`, `.settings`, `.history` and `.action`, each forwarding
to the function of the same name that every application serves; the character sees them as tools
(`engram_request` and so on) with the library's argument schemas minus `user_words`. `describe`,
`read`, `progress` and `open` are reads; the others are ordinary changes. An application is
accessible when a program file (`.exe`) is found, at the location the owner set or else the
registered one, and the owner's switch is not off; both are in the setting `apps`, which no tool,
prompt line or tool result exposes. An application that is not accessible is not offered, not
mentioned in the prompt and never called, and the error the character would see says only that it
is not available. A closed application is started in the background (`<exe> --background`, up to 20
seconds) before a call; one call may take 60 seconds and is never sent twice, so a lost connection
after sending is reported as "unknown whether carried out". The owner's own message of the turn,
read from the stored conversation, is attached to `request` and `workflow` as `user_words`; the
model cannot supply it, and a reply nobody asked for carries none. `review: "skip"` is passed on
only when the owner's message itself contains skip wording that is not negated; `"ask"` is passed
whenever the model sends it. `progress` may answer only a factual question it has just shown: a
choice, a confirmation or an approval is refused with a pointer to `open`, and answering or
cancelling follows the permission policy for a change. Results over 60,000 characters are cut with a
note to page; text of an error from the application is cut at 2,000. A dev or test profile uses
the registration `<name>.dev`. The prompt gets one line per accessible application. Studio's
Applications section (`config/AppsSection.tsx`, operation `apps.status`, not a tool) shows where each
was found, whether it runs, the location field and the switch. Decisions:
[the owner's other applications](history/records/2026-12-22-other-applications.md),
[how the connection is used](history/records/2026-12-22-applications-over-the-shared-connection.md),
[Endroll moved to the connection](history/records/2026-12-22-endroll-over-the-shared-connection.md).
What she can read in each application and where it goes: [security.md](security.md).

**Not built yet.** Looking something up on the web through a separate agent (M21 F3), a history with undo for the character's own records (the library's
`history` is not wired in). Reconciliation of newer execution records on restore beyond suspending dispatch
until review, rules that chain into other rules, a shortcut that invokes a rule, and generated
bindings.

## Dependencies
Allowed direction (a responsibility diagram, not a process layout):

```mermaid
flowchart TD
    UI[Primary window / widgets / tray / quick actions] --> CMD[Validated application operations]
    INPUT[Text / STT / contextual input] --> IC[Interaction controller]
    IC --> AG[Agent orchestration]
    AG --> CTX[Selective context and memory]
    AG --> CMD
    EV[Events / durable schedules] --> RULE[Trigger and rule evaluation]
    RULE --> CMD
    RULE --> IC
    CMD --> SVC[Domain services]
    SVC --> STORE[Persistence and assets]
    SVC --> EV
    EV --> UI
    SVC --> RESULT[Authoritative results / progress / errors]
    RESULT --> UI
    RESULT --> AG
    SVC --> NOTICE[Notification intent]
    AG --> OUT[Optional conversational output]
    NOTICE --> DELIVERY[Delivery policy for unsolicited output]
    OUT --> DELIVERY
    DELIVERY --> PRESENT[Presentation; direct replies bypass interruption checks]
    PRESENT --> UI
    PRESENT --> AV[Optional character / TTS]
```

- Every caller (UI, agent, rules, shortcuts) reaches state only through validated operations (CMD);
  agent suggestions never bypass it.
- Delivery policy applies only to unsolicited output; direct request results and requested status stay
  accessible.
- Personality may shape conversational reasoning and phrasing, never the authority of a request or the
  correctness of a result. No separate LLM call for personality when one response pass suffices.
- External systems are touched only through their boundary: models through `agent/model.rs` and
  the shared library behind it; speech through `voice`; Windows features through the native shell;
  the owner's other applications through `ext/apps.rs`.
- The copied library (`crates/agent-kit`, `src/agent-kit`) depends on nothing in this application.
  The application gives it a tool host (`agent/host.rs`) and a task list; the library never reaches
  the database, the operation registry or a window by itself.

## Interfaces
| Interface | Provider | Consumers | Contract (where defined) | Stability |
|---|---|---|---|---|
| Capability operations and queries | Capability interface over domain services | UI, interaction controller, agent tool bindings, rules, shortcuts | Typed Tauri commands and agent tool schemas, defined at M1 and extended by each extension from M5 | draft |
| Domain events | Owning domain service, after commit | UI subscriptions, rule evaluation, scheduler | Event table below | draft |
| Presentation state | Interaction controller and presentation | Character renderer, TTS, UI | Small state contract (idle, listening, thinking, speaking, expression), defined at M1, extended for speech at M2 | draft |
| Models (`agent_kit::models`) | The shared library, copied | `agent/model.rs` (chat, learning, preview), Studio's Models page through `models.ui` | The library's `docs/INTERFACES.md`, section 2: tasks, presets, `answer`, `run`, `ui`; a `ToolHost` supplied by this application | external, as of `agent-kit` 0.1.2 |
| Application connection (`agent_kit::connect`) | Each of the owner's other applications (Engram, Endroll, Envoy) | `ext/apps.rs` | The library's `docs/INTERFACES.md`, section 4: registration file, nine functions with frozen names and arguments, request states | external, as of `agent-kit` 0.1.2 |
| Speech engines | `voice` | Local recognition and speech output | One worker thread maps requests and results to application semantics | draft |
| Sidecar IPC (only if Python is used) | Python component | Rust core | Language-neutral requests and results with streaming and cancellation; data and permissions stay in the core | not yet needed |

**Approval binding.** For actions needing confirmation, approval binds to the proposed operation,
target, material parameters and applicable state preconditions, not to the conversation. Current state
and authority are revalidated immediately before execution; changed scope or consequences need fresh
approval. A declined, expired, revoked or consumed approval authorizes nothing. Compound requests
approve the agreed actions only, stop or clarify on material deviation and report partial effects.

**Domain events.** Ordinary typed events and targeted UI subscriptions inside the application: no
external broker, event sourcing, generic workflow runtime or durable log of every UI event. Names
describe semantics, not code names.

| Event or input | Owner / producer | Consumer and expected effect |
|---|---|---|
| Task or plan changed | Owning task/planning service after commit | Refresh Today, Planner, Tasks and relevant widgets; evaluate only subscribed rules. |
| Focus session started, paused, resumed or stopped | Timer service after commit | Refresh views; schedule, replace or cancel the completion deadline. |
| Focus completion due | Scheduler or startup reconciliation | Timer service finalizes the still-current session; obsolete or duplicate occurrences are ignored. |
| Focus completed | Timer service after commit | Refresh history and widgets; create one completion notification intent; optional commentary only after policy checks. |
| Reminder due | Scheduler / reconciliation | Validate the enabled, uncancelled occurrence; persist due state and create a notification intent. Snooze creates a replacement deadline; dismissal does not delete the underlying task. |
| Habit or review due | Scheduler | Check recurrence, pause, completion, eligibility and enabled behavior; produce a notification or offer reflection. |
| Context changed / prolonged activity | Opt-in context service | Publish only relevant observations; evaluate enabled rules with freshness, cooldown and relevance. Not every observation causes an agent call. |
| Personal follow-up eligible | Scheduler or relevant domain event | Verify current topic, consent and relevance; optionally offer a check-in without a separate conversation identity. |
| Memory maintenance due | Scheduler / bounded job | Process permitted source records, respecting provenance, deletion, correction and exclusion, also when reprocessing retained sources; no notification by default. |
| Preferences, permissions or availability changed | Owning configuration service | Update capabilities, renderer, subscriptions and applicable pending work; permissions are rechecked at action time. |
| Quiet mode changed | Interruption policy owner | Re-evaluate pending delivery by freshness and settings; expired suggestions are not replayed. |
| Job status changed | Job owner | Update Background Operations and the initiating interface with actual pending, running, completed, failed, partial or cancelled status. |
| Application started / resumed | Application lifecycle | Reconcile durable deadlines, jobs and state before normal dispatch. |

**Identity and dispatch.** Recoverable occurrences carry a stable occurrence id, due time and the
associated record and revision; consequential event-driven work keeps a correlation or idempotency key
where needed. Stale events are revalidated, duplicates prevented, rule chains and agent steps bounded.
A failed or suppressed delivery is not a failed domain action. External effects with uncertain outcome
are reconciled, not blindly retried. Start with an in-process dispatcher and normal timers. Exactly one
scheduler and background executor owns each data profile, across launches and sidecars: secondary
instances forward to or defer to the owner, and ownership is acquired before dispatch or reconciliation
and released safely on shutdown or crash.

## Data and state
- Each feature owns its durable state in SQLite: stable record ids, explicit timestamp and timezone
  semantics (absolute instants, or local recurring-time rules), data independent of UI and provider
  objects. Chat messages are never the source for reconstructing a timer or schedule.
- Timers persist start, end and pause semantics and derive remaining time instead of saving ticks.
  Sleep, shutdown, resume, clock change and missed deadlines have defined behavior. Closing a window
  does not stop background work while the app runs; nothing fires while no process runs, and the
  application does not claim otherwise.
- **Durable versus transient.** Persist what scheduling, recovery, notification history and meaningful
  job status need; UI refresh, speech progress and avatar animation may be transient. Reopened surfaces
  reload authoritative state. Events are published only after a successful commit; a completion or
  notification record that must survive a crash is written atomically with its source transition or is
  recoverable from durable state.
- Durable reminders and automations use recoverable execution records with stable occurrence identity
  and duplicate prevention across restarts. No exactly-once claim for external side effects.
- **Memory lifecycle.** Removing a derived item, excluding information from personalization and deleting
  source records are distinct. Correction and exclusion decisions are stored minimally and durably;
  affected summaries and indexes are invalidated; extraction, maintenance, reindexing and recovery never
  resurrect excluded or superseded information. Retained sources, backups and provider limits are
  explained; deletion from an external provider or backup is never promised unless supported. The
  mechanism stays proportional to the memory system actually built.
- **Where data is.** The profile folder `%APPDATA%\studio.franziska.desktop[.dev|.test]` holds the
  database, characters, backups and downloaded models. The folder shared with the owner's other
  applications, `%APPDATA%\Agentic` (`Agentic.dev` for dev and test builds), holds
  `models\models.json` with its change history and `apps\<name>.json`, one registration per running
  application with its program path, port and token. Provider keys are in Windows Credential
  Manager, service `agentic-models`. The settings `apps` (location and switch per application) are
  in this application's own database. The look is `appearance.toml` in the profile folder and part of a
  backup; the appearance presets are in the shared folder (`presets`). The shared folder and the keys
  are not part of a backup.
- **Profiles.** Development and test data directories, databases, configuration, scheduler ownership and
  notification behavior are separate from the personal profile from M1. Tests, destructive resets and
  migration experiments use synthetic data in isolated profiles; development notifications are
  suppressed or clearly marked. No second user-account system. Launch and profile selection and their
  paths are documented at M1.
- **Backup and restore.** A documented and tested backup and restore path exists from M1 and grows with
  each new persistent record or asset: consistent SQLite backups plus necessary files and settings,
  credentials excluded or re-entered securely. Recovery is validated in an isolated profile. During a
  restore, background execution is suspended until reconciliation and user review; newer memory
  exclusions, permissions and execution records are preserved where available; where they are not,
  the limitation is shown and uncertain pending consequential actions need review instead of replay. A restored backup is not evidence that newer
  deletions survived.

## Cross-cutting concerns
- **Errors and results.** Structured status, errors, partial results and committed outcomes are
  available in the UI and job history even if the model, persona, TTS or renderer fails. Generated text
  may explain a result but never replaces, contradicts or delays it.
- **Policy precedence** for optional and proactive interactions: hard permissions and user authority,
  then global interruption restrictions on delivery, then enabled rules and eligibility, then character
  initiative, then personality shaping the allowed output. Initiative cannot revive a disabled rule or
  a denied permission. A rule authorizing unattended action bounds its targets, parameters and effects;
  material expansion needs authorization. Disabling or revoking a rule stops new dispatches, including
  queued uncommitted actions, and committed effects are reported, not implied undone. A delivery
  restriction is not an execution veto for separately authorized deterministic operations.
- **Default delivery.** Requested reminders and timer completion are deterministic and visible per
  notification settings; nonessential suggestions may be disabled, deferred or discarded with defined
  retention and expiry. Quiet mode affects unsolicited delivery, not state transitions. Notification
  intent is recorded separately from job status; an OS notification request is not proof the user saw
  it. Startup reconciliation applies the documented missed-occurrence policy.
- **Secrets and observation.** Secrets never go in Git, prompt content, screenshots or normal logs.
  Activity observation is opt-in and selectively retained; no continuous capture unless later
  justified and approved. Control over what is disclosed to providers is not designed for; it is set
  aside in [DEFERRED.md](DEFERRED.md).
- **Interaction lifecycle.** Foreground requests, background or proactive jobs, speech playback and
  durable operations are identified independently. An interruption stops the targeted speech or
  request only; it does not cancel unrelated work or undo committed effects. Background results stay
  attributed to their own job or thread and never overwrite the foreground conversation or block direct
  actions. Conflicting state changes are serialized through the owning service. Cancellation never
  undoes committed effects; undo exists only where implemented.
- **Logging.** Enough to diagnose decisions, and no more content than that needs.
- **Background cost.** Prefer event-driven signaling; where polling or retries are used, disclose the
  interval and CPU, memory and disk cost, and bound concurrency and buffering.

## Quality strategy
- **N1, N2, N5, N10**: deterministic validation and focused tests around critical operations, migration,
  schedule recovery, duplicate prevention, permission rejection and shared manual and agent paths,
  with a simulated clock for triggered cases.
- **Agent behavior**: a stub model is allowed for deterministic routing and operation contracts in
  automated tests and is never presented as a connected model; live provider quality is validated
  separately and reported as blocked when credentials are missing. No rigid assertions on exact prose.
- **N6, N7**: backup, restore and profile-isolation checks run in isolated profiles as part of the
  milestone gates.
- **N9**: idle CPU and memory baseline for the M1 foundation, repeated with the M3 renderer in hidden
  and visible modes, environment recorded; optimize only when warranted. No invented benchmark values.
- **Subjective presentation** (personality, character, voice): representative manual tests.
- UI automation mechanism and the Verify command are chosen from the official Tauri documentation at
  the M1 bootstrap and recorded here.

## Runtime and deployment
- A normal launchable packaged build, independent of a development server, is required before
  personal use (personal-use readiness gate in [PLAN.md](PLAN.md)).
- Before updating a personal build whose schema changed: create a backup, then convert the data in
  place. An older binary is not assumed to read a newer schema; to go back, restore the backup.
- Keep a known working release and use Git tags or worktrees for experiments.

## Significant design decisions
Current outcome only; reasoning, alternatives and revisit triggers are in the linked records. These are
initial recommendations, not measured results.

| Id | Decision | Status | History record |
|---|---|---|---|
| D1 | Tauri, React, TypeScript, Vite and Rust for a Windows-first desktop app | accepted | 2026-11-30-initial-stack |
| D2 | SQLite with versioned migrations for local state; no database server | accepted | 2026-11-30-initial-stack |
| D3 | Modular monolith with one application authority, in-process events and one scheduler owner per profile | accepted | 2026-11-30-modular-monolith |
| D4 | Text agent first, STT and TTS as optional layers; audio-native models deferred; Python only if its libraries justify it | accepted | 2026-11-30-text-agent-first |
| D5 | One operation registry behind one command; any OpenAI-compatible endpoint as the model provider; agent loop in Rust (the provider part and the loop are superseded by D15; the registry stands) | accepted | 2026-11-30-operation-registry-and-provider |
| D6 | Local speech in the core: sherpa-onnx (Moonshine, Kitten TTS) with cpal, models downloaded on request | accepted | 2026-11-30-local-speech-in-core |
| D7 | Rendered character as a VRM model in three.js with motion generated in code; sample models downloaded, not shipped | accepted | 2026-11-30-vrm-character-renderer |
| D8 | Two optional modules (Personal and Activity history; an Endroll module from 2026-12-15 to 2026-12-22); off leaves the interface, the tools and the schedule; the user may still change their records | accepted | 2026-12-01-two-modules, 2026-12-11-mood-tracking-removed, 2026-12-22-endroll-over-the-shared-connection |
| D9 | Chat memory modes enforced in the core; memory layered in SQLite with hybrid search, local embeddings and background learning | accepted | 2026-12-01-chat-memory-modes, 2026-12-01-layered-memory |
| D10 | Full-body character in a click-through window, and the orb as a code-drawn state effect without a bloom pass | accepted | 2026-12-01-full-body-and-orb |
| D11 | Automation rules as rows evaluated on the scheduler tick, with a closed set of triggers and actions and one run record per occurrence; no event bus or workflow engine | accepted | 2026-12-01-automation-rules |
| D12 | Module boundaries kept as they are: leaks fixed at the point of use, no extension descriptors, file splits or renderer contract until a second renderer or a blocked change calls for them (the renderer part is superseded by D13) | accepted | 2026-12-01-modularity-assessed |
| D14 | The owner's other applications are reached through the shared local connection in one adapter, `ext/apps.rs`: nine fixed operations per application, a location and a switch per application that the character cannot see, work handed to the application's own AI with the owner's own words | accepted | 2026-12-22-other-applications, 2026-12-22-applications-over-the-shared-connection |
| D15 | Models come from the shared library `agent-kit`: presets shared with the owner's other applications, a preset per task, Claude, OpenRouter and Ollama; the library runs the tool loop and this application executes the tools | accepted | 2026-12-22-models-through-the-shared-library |
| D16 | The look comes from the shared library `theme-kit`: its settings, panel, tokens and controls, unmodified; this application adds only its first look and the values nothing else needs | accepted | 2026-12-24-appearance-through-theme-kit |
| D13 | The character's behavior is computed apart from its rendering and its blink, gaze and mouth shared by the 3D character and the built-in 2D one, a sheet of drawn frames; it sits or stands on other windows through one poll of that window's edges, with no walking | accepted | 2026-12-02-character-behavior-apart-from-rendering, 2026-12-02-built-in-character-from-a-sprite-sheet |
### Changeability without overengineering
Prefer direct functions and concrete implementations until a real boundary justifies an interface.
A replacement should be localized where practical, not costless.

Modularity and coupling are judged between parts with different purposes (the conversation, the
character, planning, personal records, automation). Closely related features that serve one purpose
belong in one module and may share files, tables and pages; splitting them adds boundaries without
making anything easier to change on its own.

| Potential change | Make it manageable now | Do not build now |
|---|---|---|
| SQLite to PostgreSQL or another DB | Versioned migrations, module-local queries, stable logical ids, data export and backup, documented DB-specific behavior, tests of operations. | Dual-database support, universal query abstractions. |
| Python to Rust | If Python is used, focused language-neutral requests and results with streaming and cancellation; data and permissions in the core. | Two implementations of every module, a premature network service. |
| LLM, STT or TTS provider | Isolate provider calls, credentials and result mapping; keep application result semantics. | Several vendors purely for hypothetical portability. |
| Agent orchestration or memory | Keep actions and authoritative state independent; preserve user data, source, date and corrections; separate derived indexes from sources. | A universal agent framework or knowledge graph before demonstrated need. |
| Character, 3D engine, animations | Renderer consumes presentation state through the small contract; assets stored separately; renderer failure does not break the app. | Final rig or asset selection, a complex animation engine before a visible prototype. |
| Personality and proactivity | Independent style, support and initiative settings; global policy controls execution and interruptions; no-avatar and plain modes use the same services. | Hardwiring one character into prompts, tool permissions or services. |
| UI or desktop framework | Shared components and state access; native integrations scoped. | Pretending a full framework swap is trivial. |

## Risks and open questions
- Python for agent orchestration: not used; the Rust loop sufficed (D5).
- Renderer resource cost: measured figures are in HANDOFF.md; the frame rate is a setting and the
  renderer stops while the character is hidden.
- Single scheduler owner across launches and sidecars: the per-profile lock is chosen and
  tested at M1, scheduler dispatch at M5.
- Contracts to settle in the plan of the milestone that needs them (F1, F4, F5 and F8 proposed
  for M1 in [plans/archive/m1-character-core.md](plans/archive/m1-character-core.md); F3, F6 and F7 belong to M5; F2
  is set aside with its topic in [DEFERRED.md](DEFERRED.md)), from the design review
  [reviews/2026-11-30-architecture-critic.md](reviews/2026-11-30-architecture-critic.md): operation risk
  classes and the approval record (F1), an operation log for idempotent tool calls (F3), per-profile app identity and lock
  for single-instance versus isolation (F4), M1 backup and restore scope (F5), sleep and missed-time
  mechanism with a default missed-reminder policy (F6), timer invariants (F7), and generated bindings
  and schemas (F8).
- Open, none accepted by the owner (M21, M22; the plan and the
  [walk record](history/records/2026-12-22-live-walk-with-engram.md) hold the detail): any program
  running as this Windows user can read an application's registration file with its connection
  token, and can write one and so choose which program is started; what the character reads from
  another application goes to her own model; skip wording is matched anywhere in the owner's
  message, pasted text included; the character tends to send `review: "ask"` unasked and to explain
  it wrongly; `request.files` lets the model name any local file; `open` brings the other
  application to the foreground without asking; with memory on she learns from chats held for
  testing.
- External workflow engine: not used; revisit only if the internal scheduler and rules prove
  insufficient.
- History of memory and documents (R13): built as table `history`, filled by triggers (migration
  008) and read only by `history.rs`; what recent replies were given is kept in memory by
  `trace.rs`. See the [record](history/records/2026-12-11-memory-history-by-triggers.md).
- At each milestone, update the actual stack, commands, key service boundaries and data and recovery
  decisions here if they changed, with measured evidence where claimed.
