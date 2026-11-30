# Interface design — initial brief and design handoff

Status: initial inventory, awaiting editable OpenPencil design. This file describes functional boundaries, not a predetermined visual style. Read `REQUIREMENTS.md` first. The 17 proposed pages cover the 18 requirement domains; logical features need not be top-level navigation entries. Aim for a coherent, uncluttered desktop app, not a dashboard for every domain.

## 1. Actual windows and surfaces

| Surface | Form | Purpose and interaction |
|---|---|---|
| Main application | One normal window in a single Tauri application | All persistent management and agent interaction; shared navigation and search/quick actions as useful. |
| Desktop character | Independent, small character surface | Optional visible presence, expression and interaction. Hide/show without affecting agent or services; opens conversation/quick controls. Its technical rendering approach can be decided later. |
| Quick interaction | Lightweight summonable surface | Short text/voice commands and responses without opening full management UI. Same agent/session model as main window. |
| Shortcut wheel | Transient gesture/shortcut surface | Direct configurable actions or agent entry points; dismisses cleanly. Not a full management window. |
| Widgets | Small optional persistent/floating surfaces | Timer, next task/plan, habit progress and other selected glanceable controls; shared state and deep links to the owning page. |
| Notifications and reminders | Shared main-window panel plus OS/lightweight notification delivery | Create/edit/cancel reminders, attention, pending reminders, due/completion states, snooze/dismiss and history; never a new full window for ordinary notification management. |
| Background operations | Shared main-window panel | Status, actionable errors, cancellation, relevant details; link from the initiating feature. |
| System tray | OS surface | Show/hide, core quick controls, status, quit; background lifecycle made clear. |

All desktop surfaces belong to the same application and share its services. Do not create a widget-hosting dashboard. Use dialogs or contextual panels only when a task benefits from them (e.g. editing an item or confirming an action). Do not design separate full windows for every logical function.

## 2. Main-window pages and responsibility

Suggested grouping for the navigation (may be refined): Home and interaction, Productivity, Personal, System. Do not create a 17-item flat sidebar if grouping solves the problem. Retain distinct destinations where their management tasks genuinely differ. Combining pages requires explaining the fit and retaining access to all capabilities.

| Page | Content and primary interactions | Relationship / why distinct |
|---|---|---|
| 01 Today | Day overview, priorities, schedule, active timer, next task, reminders, quick check-in and quick agent input. Start/resume, inspect details. | Daily action hub, not a second planner or separate task store. |
| 02 Companion | Ongoing topics, follow-ups, shared activities, optional quiet presence, recent personally relevant interactions; enter a conversation. | Continuity/presence, not another independent chat or settings page. Can be visually compact. |
| 03 Conversations | Text and voice entry, history, conversation thread, tool results/status, cancellation, context indicators as relevant. | General agent workspace; Companion links here and shares history/memory. |
| 04 Planner | Schedule, planning/replanning, daily/weekly views, work sessions/timers and associated controls, available time. | Time allocation and execution; tasks remain owned by Tasks & Projects. Today/widgets may start a timer without opening Planner. |
| 05 Tasks & Projects | Task/project browsing, creation/editing, priorities, status, decomposition, links to plans/goals. | Authoritative task management, not a duplicate calendar. |
| 06 Habits & Routines | Habit definitions, schedules, completion, intentional pause, routine history. | Repeated behavior is distinct from one-off task completion. |
| 07 Journal & Wellbeing | Journal/reflections and wellbeing check-ins/history as clear subviews, optional helpful activities and outcomes. | Both are personal experience records but have different browsing/entry needs. If the design cannot fit them coherently as tabs, document and propose a split, not a gratuitous extra window. |
| 08 Goals & Aspirations | Goals/aspirations, milestones, progress, links to relevant plans/tasks/reflections. | Long-horizon intent, not just projects. |
| 09 Reviews & Insights | Periodic reviews, trends, evidence and cross-domain observations; drill into relevant records. | Derived interpretation, not raw activity logging. |
| 10 Activity History | Chronological activity and work sessions, filters, resumption links, optional capture/privacy controls. | Factual history separate from derived reviews; does not require full screen archive. |
| 11 Personal Memory | Inspect facts/preferences/temporary context/interpretations, sources and freshness, correct/remove derived memories, exclude from personalization or delete sources where supported; explain scope. | Personal understanding is not raw conversation history or task state. |
| 12 Character | Model selection, preview, appearance, expression/animation and desktop presence/placement. | Dedicated avatar management; not a generic application settings subsection. |
| 13 Personality & Behaviour | Communication style, character association optional, support preferences, companion initiative/follow-ups, preview, listening vs advising, presence behavior. | Social/presentation behavior; global interruption/permissions policies remain in Settings. |
| 14 Voice | Input/output engine and device selection where supported, voice selection, speech parameters and preview, activation/interruption controls. | Dedicated speech experience; independent of character and personality. |
| 15 Automations | Trigger/action/condition editing, enable/pause, recent results and links to jobs; link to shortcut assignments in Settings; do not duplicate rule editing there. | Durable rules, not companion initiative; shared operations. |
| 16 Modules & Tools | Enabled capabilities, integrations/provider configuration relevant to tools, health/status and permissions where scoped. | Capability management; avoid speculative marketplace. |
| 17 Application Settings | General lifecycle, shortcut creation/editing/assignment/disablement (internal, desktop, agent and automation actions), wheel/widgets, notifications/interruption policies, privacy/context (collection, retention, retrieval and disclosure controls), data/backup, global provider settings as appropriate; link to character/personality/voice instead of duplicating them. | Operational settings, distinct from the user's relationship with the agent. |

Notifications & Reminders and Background Operations are shared panels reachable from relevant pages and the shell. The shortcut wheel, widgets and tray provide alternative entry paths, not management pages. Exact menu labels and grouping may change after visual validation.

## 3. What to design first

**High fidelity:** shell/navigation, Today, Planner including timer, Tasks & Projects (list and edit), Conversations (normal response and tool progress/error), Character, Personality & Behaviour, Voice, shared compact surfaces and the initial Notifications & Reminders panel (create/edit/cancel, due, snooze/dismiss, history). Use a small reusable component vocabulary, common spacing/typography/color tokens, fields, lists, panels, statuses, focus states and clear destructive/confirmation treatments. Establish a credible visual identity without assuming an asset selection.

**Sufficient lower fidelity:** Companion, Habits & Routines, Journal & Wellbeing, Goals, Reviews, Activity, Memory, Automations, Modules, Settings and shared panels where not already high fidelity. Each needs a clear purpose, actual representative contents and entry/exit paths. Do not use blank page placeholders as design coverage. They can be refined when their milestone approaches.

Design important state variants: empty, populated, editing, running/paused/completed timer, agent streaming/tool executing/success/failure, no model, permission required, character hidden, voice unavailable, notification and operations status. Represent typical desktop resizing and keyboard access. Do not draw every theoretical permutation. Reserve a natural agent entry point in the initial shell (clearly unavailable until M2); present actual operation status separately from generated text, and distinguish foreground progress, background jobs and speech interruption.

## 4. Cross-interface flows to validate in the design

| Flow | Navigation / shared-state proof |
|---|---|
| Create task then focus | Tasks → select/start focus in Planner/Today/widget → timer notification → history. |
| Manage reminder | Shared panel → create/edit/cancel → due notification → snooze/dismiss → history and linked item. |
| Configure shortcut | Settings → select scoped internal/desktop/agent/automation action → assign or disable → invoke via wheel/hotkey; show permission or conflict feedback. |
| Agent plans day | Conversations/quick surface → proposed plan → user approves → Planner and Today reflect actual saved changes. |
| Companion follow-up | Companion topic → Conversations → optionally save a journal/wellbeing record or memory → inspect/edit in the owning page. |
| Adjust personality | Personality preview → same conversation and operations with new style; avatar and voice independently unchanged. |
| Change character or voice | Dedicated page → preview/apply → desktop surface or speech changes without changing task state. |
| Automated reminder | Automation rule → execution status in background panel → notification → relevant task/habit. |
| Privacy correction | Activity/Memory/Settings → pause, correct, exclude or delete with clear scope → agent uses only revised permitted context; local use does not imply external disclosure. |

## 5. Required OpenPencil handoff (fill during design)

- Native editable design location: **pending**.
- Implementation-accessible visual references for the first workflow: **pending**; place references under `design/` or record an inspection method available to the implementation agent. Use the editable design, exported frames, screenshots or another supported method; verify the references can actually be opened. Include enough component, layout and styling details to implement without guessing the visual direction.
- Visual tokens and reusable components: **pending**.
- Frame/page names or IDs and mapping to the page/surface inventory: **pending**.
- UX decisions (grouping, navigation, content hierarchy, typical sizes): **pending**.
- First-milestone frames and interaction states: **pending**.
- Deviations from this brief, reasons, unresolved details, and whether blocking: **pending**.

This file is updated with design decisions rather than replaced by screenshots. A design is a reference; implementation may adjust for real constraints while retaining functionality. Claude may propose localized changes when real interaction or rendering constraints emerge; document the reason and update the affected OpenPencil frames/references in the next design iteration. Do not force impractical pixel fidelity or silently redesign unrelated flows. No arbitrary pixel perfection gate for secondary pages.
