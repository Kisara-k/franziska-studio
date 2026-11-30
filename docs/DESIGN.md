---
status: draft
updated: 2026-11-30
---

# Interface design

The interface brief and design handoff: which windows, surfaces and pages exist, what each is for,
what to design first and which flows the design must prove. It describes functional boundaries, not a
visual style. Required behavior is in [SPEC.md](SPEC.md) (cited by id), the technical design in
[ARCHITECTURE.md](ARCHITECTURE.md), the milestone that produces the design (M0) in [PLAN.md](PLAN.md).

Status: initial inventory, awaiting the editable OpenPencil design. The 17 proposed pages cover the 18
requirement domains; logical features need not be top-level navigation entries. Aim for a coherent,
uncluttered desktop app, not a dashboard for every domain. Design decisions are recorded in this file
as they are made (section "Design handoff"); lasting choices with real alternatives also get a history
record.

## Windows and surfaces
All surfaces belong to the same application and share its services (R18, N10). No widget-hosting
dashboard; dialogs or contextual panels only when a task benefits (editing an item, confirming an
action); no separate full window per logical function.

| Id | Surface | Form | Purpose and interaction | Requirements |
|---|---|---|---|---|
| U1 | Main application | One normal window | All persistent management and agent interaction; shared navigation and search or quick actions as useful. | R18 |
| U2 | Desktop character | Independent, small character surface | Optional visible presence, expression and interaction. Hide and show without affecting agent or services; opens conversation or quick controls. Rendering approach decided later. | R12 |
| U3 | Quick interaction | Lightweight summonable surface | Short text or voice commands and responses without the full management UI; same agent and session model as the main window. | R10, R14 |
| U4 | Shortcut wheel | Transient gesture or shortcut surface | Direct configurable actions or agent entry points; dismisses cleanly. Not a management window. | R14 |
| U5 | Widgets | Small optional persistent or floating surfaces | Timer, next task or plan, habit progress and other glanceable controls; shared state and deep links to the owning page. | R14 |
| U6 | Notifications and reminders | Shared main-window panel plus OS or lightweight delivery | Create, edit, cancel reminders; attention, pending, due and completion states, snooze and dismiss, history. Never a new full window for ordinary notification management. | R15 |
| U7 | Background operations | Shared main-window panel | Status, actionable errors, cancellation, details; linked from the initiating feature. | R18 |
| U8 | System tray | OS surface | Show or hide, core quick controls, status, quit; the background lifecycle made clear. | R18 |

## Main-window pages
Suggested navigation groups (may be refined): Home and interaction, Productivity, Personal, System. Do
not build a 17-item flat sidebar if grouping solves the problem. Keep distinct destinations where their
management tasks genuinely differ; combining pages requires explaining the fit and keeping access to
all capabilities. U6 and U7 are reachable from relevant pages and the shell; U3 to U5 and U8 are
alternative entry paths, not management pages. Exact labels and grouping may change after visual
validation.

| Id | Page | Content and primary interactions | Relationship / why distinct | Requirements |
|---|---|---|---|---|
| P01 | Today | Day overview, priorities, schedule, active timer, next task, reminders, quick check-in and quick agent input. Start or resume, inspect details. | Daily action hub, not a second planner or separate task store. | R01 |
| P02 | Companion | Ongoing topics, follow-ups, shared activities, optional quiet presence, recent personally relevant interactions; enter a conversation. | Continuity and presence, not another chat or settings page. Can be compact. | R11 |
| P03 | Conversations | Text and voice entry, history, thread, tool results and status, cancellation, context indicators. | General agent workspace; Companion links here and shares history and memory. | R10 |
| P04 | Planner | Schedule, planning and replanning, day and week views, work sessions and timers with controls, available time. | Time allocation and execution; tasks stay owned by P05. Today and widgets may start a timer without opening Planner. | R02 |
| P05 | Tasks & Projects | Browsing, creation and editing, priorities, status, decomposition, links to plans and goals. | Authoritative task management, not a duplicate calendar. | R03 |
| P06 | Habits & Routines | Definitions, schedules, completion, intentional pause, routine history. | Repeated behavior is distinct from one-off task completion. | R04 |
| P07 | Journal & Wellbeing | Journal and reflections and wellbeing check-ins and history as clear subviews, optional helpful activities and outcomes. | Both are personal experience records with different browsing and entry needs. If tabs do not fit coherently, document and propose a split, not a gratuitous window. | R05, R06 |
| P08 | Goals & Aspirations | Goals and aspirations, milestones, progress, links to plans, tasks and reflections. | Long-horizon intent, not just projects. | R07 |
| P09 | Reviews & Insights | Periodic reviews, trends, evidence and cross-domain observations; drill into records. | Derived interpretation, not raw activity logging. | R08 |
| P10 | Activity History | Chronological activity and work sessions, filters, resumption links, optional capture and privacy controls. | Factual history separate from derived reviews; no full screen archive. | R09 |
| P11 | Personal Memory | Inspect facts, preferences, temporary context and interpretations with sources and freshness; correct or remove derived memories, exclude from personalization or delete sources where supported; explain scope. | Personal understanding is not raw conversation history or task state. | R13 |
| P12 | Character | Model selection, preview, appearance, expression and animation, desktop presence and placement. | Dedicated avatar management, not a settings subsection. | R12 |
| P13 | Personality & Behaviour | Communication style, optional character association, support preferences, companion initiative and follow-ups, preview, listening vs advising, presence behavior. | Social and presentation behavior; global interruption and permission policy stays in P17. | R11, R12 |
| P14 | Voice | Input and output engine and device selection, voice selection, speech parameters and preview, activation and interruption controls. | Dedicated speech experience, independent of character and personality. | R12 |
| P15 | Automations | Trigger, condition and action editing, enable and pause, recent results and links to jobs; links to shortcut assignments in P17 without duplicating rule editing. | Durable rules, not companion initiative; shared operations. | R16 |
| P16 | Modules & Tools | Enabled capabilities, integration and provider configuration relevant to tools, health and status, scoped permissions. | Capability management; no speculative marketplace. | R17 |
| P17 | Application Settings | Lifecycle; shortcut creation, editing, assignment and disabling (internal, desktop, agent and automation actions); wheel and widgets; notifications and interruption policies; privacy and context (collection, retention, retrieval, disclosure); data and backup; global provider settings. Links to P12 to P14 instead of duplicating them. | Operational settings, distinct from the user's relationship with the agent. | R14, R18 |

## Design priorities
**High fidelity:** shell and navigation, P01 Today, P04 Planner including the timer, P05 Tasks &
Projects (list and edit), P03 Conversations (normal response, tool progress and error), P12 Character,
P13 Personality & Behaviour, P14 Voice, the shared compact surfaces (U3 to U5) and the initial U6
Notifications & Reminders panel (create, edit, cancel, due, snooze, dismiss, history). Use a small
reusable component vocabulary, common spacing, typography and color tokens, fields, lists, panels,
statuses, focus states and clear destructive and confirmation treatments. Establish a credible visual
identity without assuming a character asset.

**Sufficient lower fidelity:** P02, P06 to P11, P15 to P17 and the shared panels not already high
fidelity. Each needs a clear purpose, real representative contents and entry and exit paths; blank
placeholders do not count as coverage. Refine them when their milestone approaches.

**State variants:** empty, populated, editing, running, paused and completed timer, agent streaming,
tool executing, success and failure, no model, permission required, character hidden, voice
unavailable, notification and operations status. Represent typical desktop resizing and keyboard
access; do not draw every theoretical permutation. Reserve a natural agent entry point in the initial
shell (clearly unavailable until M2); present actual operation status separately from generated text,
and distinguish foreground progress, background jobs and speech interruption (N2).

## Cross-interface flows to validate
| Id | Flow | Navigation and shared-state proof | Requirements |
|---|---|---|---|
| F1 | Create task, then focus | P05, start focus from P04, P01 or a widget, timer notification, history. | R02, R03, R15 |
| F2 | Manage reminder | U6, create, edit or cancel, due notification, snooze or dismiss, history and linked item. | R15 |
| F3 | Configure shortcut | P17, select a scoped internal, desktop, agent or automation action, assign or disable, invoke via wheel or hotkey; permission or conflict feedback. | R14 |
| F4 | Agent plans the day | P03 or U3, proposed plan, user approves, P04 and P01 show the saved changes. | R02, R10 |
| F5 | Companion follow-up | P02 topic, P03, optionally save a journal or wellbeing record or memory, inspect or edit in the owning page. | R06, R11, R13 |
| F6 | Adjust personality | P13 preview, same conversation and operations in the new style; avatar and voice unchanged. | R12 |
| F7 | Change character or voice | P12 or P14, preview and apply, desktop surface or speech changes without changing task state. | R12 |
| F8 | Automated reminder | P15 rule, execution status in U7, notification, relevant task or habit. | R16 |
| F9 | Privacy correction | P10, P11 or P17, pause, correct, exclude or delete with clear scope; the agent uses only the revised permitted context; local use does not imply external disclosure. | R09, R13, N3 |

## Design handoff
Fill during M0. The editable design is the reference; this file records the decisions and is updated
rather than replaced by screenshots.

- Native editable design location: **pending**. Design files (`.fig`, mockup exports, reference
  images) are not committed; record their local location and keep them in the git-ignored `design/`.
  OpenPencil MCP exports only into its own configured root folder; export there, then copy the
  files into `design/`.
- Implementation-accessible visual references for the first workflow: **pending**. Record an
  inspection method the implementation agent can use (for example the design tool's MCP and the
  frame ids) and verify it works. Include enough component, layout and styling detail here to
  implement without guessing the visual direction. Screenshots of the running application, once it
  exists, are committed under `docs/screenshots/`.
- Visual tokens and reusable components: **pending**.
- Frame or page names or ids mapped to U1 to U8 and P01 to P17: **pending**.
- UX decisions (grouping, navigation, content hierarchy, typical sizes): **pending**.
- First-milestone frames and interaction states: **pending**.
- Deviations from this brief, reasons, unresolved details and whether they block: **pending**.

Implementation may adjust the design for real constraints while keeping the functionality. Localized
changes prompted by real interaction or rendering constraints are allowed: record the reason here and
update the affected OpenPencil frames or references in the next design iteration. No forced pixel
fidelity, no silent redesign of unrelated flows, and no pixel-perfection gate for secondary pages.
