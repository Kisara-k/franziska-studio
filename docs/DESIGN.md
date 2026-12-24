# Interface specification

The application's interface architecture and expected user experience: which windows, workspaces and
surfaces exist, what each is responsible for, what information and functions it offers, how they
relate and how they behave. Required behavior is in [SPEC.md](SPEC.md) (cited by id), the technical
design in [ARCHITECTURE.md](ARCHITECTURE.md).

This document specifies function, not appearance. Layout, color, typography, component library and
visual identity are open: they are decided while implementing, may be experimented with and refined
later, and are bound only by the consistency and usability requirements below. Navigation labels and
grouping may be refined as long as every responsibility listed here stays represented and reachable.

## Surfaces
All surfaces belong to one application and share its state, services and agent (R18, N10). There
are two full windows, each started, used and closed without the other: **Franziska**, the agent
window (below: the primary window), and **Franziska Studio**, the Studio window (below: the
configuration window). The other surfaces are lightweight and independent of them. There is no widget-hosting dashboard and no further full window per logical function.
Dialogs and contextual panels are used only where a task benefits (editing an item, confirming an
action). Both full windows draw their own title bar in the application theme (move, double-click to
maximize, minimize, maximize or restore, close) instead of the system one.

| Id | Surface | Form | Purpose and interaction | Requirements |
|---|---|---|---|---|
| U1 | Primary window (Franziska) | One normal window | Hosts the main workspace (below) and the shared panels U6 and U7: conversation, everyday interaction and the application's functions. Started by `franziska.exe` or from the tray; usable with Studio closed. | R18 |
| U1a | Configuration window (Franziska Studio) | One normal, non-modal window of its own | Hosts the configuration workspace: configuring the agent, managing what it can do and looking into how it works. Started by `franziska-studio.exe`, which opens it without the primary window, or opened from links, the tray, Ctrl+, or a shortcut, at the requested section; closing it hides it with unapplied changes kept. On the taskbar it is an entry of its own. | R18 |
| U2 | Desktop character | Independent, small character surface | Optional visible presence, expression and interaction. Hide and show without affecting the agent or services; opens conversation or quick controls. A 3D character can be shown in full body; its window takes the pointer only where the character, the orb, the controls or the bubble are, and passes clicks elsewhere to what is behind. The orb, when on, sits above the character or stands in its place and shows idle, listening, thinking, speaking, an action starting and an action failing. | R12 |
| U3 | Quick interaction | Lightweight summonable surface | Short text or voice commands and responses without the primary window; same agent, conversation and services. Dismissing it loses no unrelated work. | R10, R14 |
| U4 | Shortcut wheel | Transient gesture or shortcut surface | Direct configurable actions or agent entry points; dismisses cleanly. A denied or unavailable action says why and offers a path to its configuration. Not a management surface. | R14 |
| U5 | Widgets | Small optional persistent or floating surfaces | Timer, next task or plan, habit progress and other glanceable controls, each shown or hidden individually; shared state and links to the owning destination. | R14 |
| U6 | Notifications and reminders | Shared panel in the primary window, plus OS or lightweight delivery | Create, edit and cancel reminders; attention, pending, due and completion states; snooze and dismiss; history. Never a new full window for ordinary notification management. | R15 |
| U7 | Background operations | Shared panel in the primary window | Status, actionable errors, cancellation and details of background jobs; linked from the initiating feature. | R18 |
| U8 | System tray | OS surface | Show or hide the primary window, open Franziska Studio, core quick controls, status and quit; makes the background lifecycle clear. With "keep running" off, the application ends when the last of the two full windows is closed. | R18 |

## Primary window

### Two workspaces
The application presents two workspaces, the main workspace in the primary window and the
configuration workspace in the configuration window. They are two interfaces of one application,
not two applications: they share the same state, services, agent and interface vocabulary, and
neither needs the other to be open.

- **Main workspace**: being with and talking to the character, and, through the extensions, managing
  personal activities and records and using the application's functional capabilities (destinations
  P01 to P12).
- **Configuration workspace**: configuring the application, agent, character, desktop utilities and
  underlying systems (sections C01 to C14).

Each workspace has its own navigation structure in its own window, and each title bar names its
workspace. A link to the other workspace brings that window forward at the linked place. The
indication of running activity (an active timer, pending notifications, running operations) and
the panels U6 and U7 are reachable from both windows.

### Ownership between the workspaces
Personal records, tasks, habits, goals, memories and automation definitions live in the main
workspace. The system policies and configuration that govern them live in the configuration
workspace. A function has one owner; the other workspace links to it instead of repeating it. A
quick operational control (for example pausing activity capture) may sit beside the records it
affects, while the policy behind it has a single home in configuration.

| Main workspace owns | Configuration workspace owns |
|---|---|
| Conversations, the character's ongoing topics and follow-ups (P02, P03) | Communication style, support and initiative (C03), character appearance and presence (C02), voice (C04), model connection (C05) |
| Reminders and notification history (U6) | Notification preferences, quiet mode and interruption policy (C06) |
| Activity records, pausing capture, deleting records (P10) | Whether activity is observed at all (C09) || Automation rules: triggers, conditions, actions, enablement, results (P12) | Shortcut assignments that invoke a rule (C07), delivery policy (C06), capability availability and scoped permissions (C09) |
| Timer, next task and habit state shown by widgets (P04 to P06) | Which widgets exist and how they behave (C08) |

### Moving between the workspaces
- The main workspace always offers a clear way into configuration, and configuration always offers
  a clear way back. Neither is hidden inside a destination.
- Entering configuration without a target opens the section last used, or General. A link to a
  specific section opens that section directly, at the relevant setting where one is named.
- Returning restores the main workspace as it was left: the same destination and its relevant
  state (open item, selection, scroll position, filters, subview, the open conversation thread and
  unsent input). A link from configuration to a specific main destination (for example from a
  shortcut assignment to its automation rule) opens that destination instead.
- Switching interrupts nothing: running timers, an agent response in progress, speech, background
  operations, reminders and schedules continue, and their status stays visible in the window.
- A changed setting either takes effect when changed or is clearly shown as not yet applied; leaving
  configuration never silently discards or silently applies a pending change.
- Direct links into configuration exist wherever a main-workspace interface or desktop surface
  depends on a setting. At least:

| From | Opens |
|---|---|
| Agent unavailable or no model chosen (P03, U3) | C05 Models |
| Voice input or output unavailable (P03, U3) | C04 Voice |
| Character and conversation behavior (P02, P03); character surface controls (U2) | C03 Personality; C02 Character Setup |
| Notification and reminder panel (U6) | C06 Notifications |
| Activity History (P10) | C09 Modules |
| Automations (P12): a rule's shortcut, delivery or capability dependency | C07, C06 or C09 |
| Wheel action denied, unassigned or in conflict (U4) | C07 Shortcuts |
| Widget controls (U5) | C08 Widgets |
| A tool or capability unavailable or lacking permission (P03, P12, U7) | C09 Modules |
| Operation failure that needs system detail (U7) | C12 Diagnostics |
| Restore review pending (window status) | C11 Data |

## Main workspace
Character (P02) and Conversations (P03) are the core of the workspace and are always present. The
other destinations belong to extensions and appear as those are delivered; the workspace must read
as complete with only the core. Destinations may be grouped in navigation; a long flat list is not
required. Keep distinct
destinations where their management tasks genuinely differ. Combining two requires that all
capabilities of both stay accessible. U3 to U5 and U8 are alternative entry paths to these
destinations, not management interfaces of their own.

| Id | Destination | Content and primary interactions | Relationship / why distinct | Requirements |
|---|---|---|---|---|
| P01 | Today | Day overview, priorities, schedule, active timer, next task, reminders, the day's habits and quick agent input. Start or resume, inspect details. | Daily action hub, not a second planner or separate task store. | R01 |
| P02 | Character | The character's home: its current state and presence, ongoing topics, follow-ups, shared activities, optional quiet presence, recent personally relevant interactions; enter a conversation; show or hide the desktop character. | Continuity and presence, not another chat or a settings interface; appearance is configured in C02. The destination the window opens on until Today exists. | R11, R12 |
| P03 | Conversations | Text and voice entry, history, thread, tool results and status, cancellation, context indicators. Starting a normal or a private chat; one memory switch in the chat's header (normal: whether the chat updates memory; private: whether it uses memory and other chats); a private chat is marked in the list and by a banner. | General agent workspace; Character links here and shares history and memory. The memory switch never changes what other chats can refer to; only the chat's mode does, and the mode is fixed when the chat starts. | R10, R13 |
| P04 | Planner | Schedule, planning and replanning, day and week views, work sessions and timers with controls, available time. | Time allocation and execution; tasks stay owned by P05. Today and widgets may start a timer without opening Planner. | R02 |
| P05 | Tasks | Browsing, creation and editing, priorities, status, decomposition, links to plans and goals. | Authoritative task management, not a duplicate calendar. | R03 |
| P06 | Habits | Definitions, schedules, completion, intentional pause, routine history. | Repeated behavior is distinct from one-off task completion. | R04 |
| P07 | Reflection | Journal and reflections, and what helped (things tried and how they went), as clear subviews. | Both are personal experience records with different browsing and entry needs. If they do not fit one destination coherently, split them into two destinations, not a separate window. | R05, R06 |
| P08 | Goals | Goals and aspirations, milestones, progress, links to plans, tasks and reflections. | Long-horizon intent, not just projects. | R07 |
| P09 | Reviews | Periodic reviews, trends, evidence and cross-domain observations; drill into records. | Derived interpretation, not raw activity logging. | R08 |
| P10 | Activity History | Chronological activity and work sessions, filters, resumption links; capture status with pause and resume; deletion of records. | Factual history separate from derived reviews; no full screen archive. The opt-in for observing activity is in C10. | R09 |
| P11 | Personal Memory | Inspect facts, preferences, temporary context and interpretations with sources and freshness; correct or remove derived memories, exclude from personalization or delete sources where supported; explain the scope of each choice. | Personal understanding is not raw conversation history or task state. Each item says how it came to be remembered (entered by you, saved during the chat, learned from a conversation, learned from your journal), shows the day it is about when it has one, and opens or deletes its source, a conversation or a journal entry (Reflection opens at that entry). The profile can be read and written here, and background learning shows its state, its last result and a way to run or retry it. A history shows what was added, changed or removed in memory and in the documents the character wrote, when, and the earlier wording. | R13 |
| P12 | Automations | Trigger, condition and action editing, enable and pause, authorized scope, recent results and links to their jobs in U7. | Durable rules, not character initiative. Shortcut assignment is in C07 and links here; rule editing is not repeated there. | R16 |

## Configuration workspace
The sections below are functional responsibilities. Closely related ones may share a navigation
destination (for example as subviews) when each stays directly reachable, linkable and separately
understandable. Character Setup, Personality and Voice are always dedicated destinations that
can be configured independently of one another: changing one never changes another.

| Id | Section | Content and primary interactions | Boundaries | Requirements |
|---|---|---|---|---|
| C01 | General | General application behavior and lifecycle: startup, what closing the window does, tray and background behavior, quit. | Operational behavior only; nothing about the user's relationship with the agent. | R18 |
| C17 | Appearance | The panel of the shared library: preset and sync, mode, animations, transparency, contrast, accent and background color, corner rounding, border strength. Changes apply to every window at once. | The look of the windows only; the character's own looks are in C02. | R21 |
| C02 | Character Setup | Model selection, preview, appearance, expression and animation, desktop presence and placement, showing and hiding the character; framing (upper or full body); the orb (off, beside the character, alone), its brightness and its motion (automatic, which follows Animations in C17, lively, gentle, still). | Avatar only. No model is coupled to the application: any VRM in the characters folder can be selected. Independent of personality and voice; the application is fully usable with no character. | R12 |
| C03 | Personality | Communication style, optional character association, support preferences, listening versus advising, character initiative and follow-ups, presence behavior, preview. | Social and presentation behavior. Never grants or changes permissions; interruption policy is in C06 and permission policy in C10. | R11, R12 |
| C04 | Voice | Input and output engine and device selection, voice selection, speech parameters and preview, activation and interruption controls. | Speech experience only, independent of character and personality; text remains available without it. | R12 |
| C05 | Models | The Models page of the shared library: the providers (Claude, OpenRouter, Ollama) with their status, the presets (Quick, Standard, Deep and the owner's own) with provider, model and reasoning, and the preset each of the character's AI tasks runs on. Listed with the character's settings. | Presets are shared with the owner's other applications. Keys are entered here and never shown back. Nothing is chosen until the owner chooses it. | R18, R20 |
| C06 | Notifications | Notification preferences per kind, quiet mode and its schedule, interruption policy for unsolicited output, the policy for reminders missed while the application was not running. | Governs delivery, never whether an authorized operation or state change happens (N4). Reminders themselves are managed in U6. | R15, R18, N4 |
| C07 | Shortcuts | Create, edit, assign and disable shortcuts for internal operations, scoped desktop actions, agent invocation and automation sequences; hotkeys; wheel contents; conflict and permission feedback. | Links to automation rules in P12 instead of editing them. Deterministic shortcuts need no model. | R14 |
| C08 | Widgets | Which widgets are enabled, shown or hidden individually, and their placement and behavior. | Widgets show shared state; they hold no settings of the features they display. | R14 |
| C09 | Modules | One switch each for Personal (Habits, Reflection, Goals, Reviews) and Activity history (off by default; it is the opt-in for observing activity), with what each shows; tool and integration configuration, health and status. | Capability management; no marketplace. Everything else is always on. A module that is off leaves the navigation, Today, widgets, the agent's tools and the schedule; its records are kept and the user can still change or delete them. A link to a hidden destination offers to turn its module on. | R17 |
| C16 | Applications | The owner's other applications the character can read and hand work to: for each, where it was found and whether it is running, a location to set by hand, and the switch "Franziska can use this" (on when the application is found). | The owner's choices alone: the character can neither see nor change this page. | R19 |
| C10 | Permissions | Global permission and confirmation policy for agent and unattended actions. | Records themselves are inspected and corrected in P10 and P11. Privacy and disclosure controls are not part of this section; they are set aside in [DEFERRED.md](DEFERRED.md). | R09, R18, N2 |
| C11 | Data | Data profile and location, creating and verifying backups, restore, the review required after a restore before background execution resumes, data controls. | States plainly what a backup covers and what deletion can and cannot reach. | R18, N6 |
| C14 | Memory | How the character comes to remember: whether new chats update memory, whether conversations and the journal are learned from in the background and between which times, and the download of the model for search by meaning. Listed with the character's other settings, after Personality. | Settings only; the remembered items are inspected and corrected in P11, which links here and is linked from here. C13 is reserved. | R13 |
| C12 | Diagnostics | Application version, active data profile, health of the model connection, speech engines, character renderer, scheduler and modules, access to logs, measured resource use where available. | Inspection and troubleshooting; job status and cancellation stay in U7. | R18, N9 |
| C15 | Workings | Memory history: earlier wording that was replaced or removed, newest first, struck through above what it says now; Open leads to where the item is changed, and an entry or the whole history can be erased. Recent replies: the last 20 since the application started; a reply opens to the operations it ran (each with input and result, and a link to where what it touched is managed), the parts of its prompt and the tools offered. | For looking into what the character did, by someone who knows the application: built from the shared record list, no explanations beyond one line, nothing shown that neither informs nor leads to a control. Nothing here changes what is remembered. | R13, R18 |

## Shared panels and desktop surfaces
- **U6 Notifications and reminders.** Distinguishes items needing attention now, scheduled
  reminders and history. A scheduled reminder is edited or cancelled from its own entry; a due
  occurrence offers snooze or dismiss; dismissing a reminder never deletes the item it refers to.
  Entries link to the related task, habit, session or rule.
- **U7 Background operations.** Shows actual pending, running, completed, failed, partial and
  cancelled status with a separate cancel action per cancellable request or job, and says which
  effects were already committed. Reachable from the window and from the interface that started
  the work.
- **U2 to U5, U8.** Each acts on the same state as the primary window and links to the owning
  destination or configuration section instead of holding a copy. Showing, hiding or closing any
  of them, or the primary window itself, stops no background work while the application runs.
- **Internal workings (R18)** are shown in Franziska Studio (U1a). U2 to U5 show none of them.
  Section C15 holds what has no other home: the history of memory and the look into recent replies.
  Memory stays in P11, rules and their runs in P12, jobs in U7 and system health in C12; an entry
  in C15 links to the one that manages it.

## Interaction behavior and states
- **Authoritative results.** The actual status and result of an operation are shown separately from
  generated text and stay visible if the model, voice or character fails. Foreground progress,
  background jobs and speech are distinguishable and can be stopped separately (N2).
- **Agent entry.** The main workspace offers a natural, consistently placed way to address the
  agent. When no model is reachable it is shown as unavailable, with a link to C05; direct
  functions keep working (N1).
- **States every interface accounts for**, where they apply: empty, populated, editing; timer
  running, paused and completed; agent streaming, tool executing, success, failure and partial
  completion; no model available; permission or confirmation required; character hidden; voice
  unavailable; notification and operation status; planned-but-unavailable capability, shown as
  such and never simulated.
- **Confirmation.** Consequential and destructive actions name the specific operation and target
  and state what cannot be undone. Declining leaves state unchanged.
- **Preview before apply.** Character, personality and voice changes can be previewed, and applying
  one leaves the others, the conversation and all task and timer state unchanged.
- **Correction and deletion state their scope**: what is paused, corrected, excluded or deleted,
  and what remains in the application (sources, linked records). What earlier backups and model
  providers keep is stated once, in the Notes and limits block of Diagnostics (C12), not in each
  dialog.

## Consistency and usability
- One interface vocabulary across both workspaces and all surfaces: the same kind of record,
  control, status and confirmation looks and behaves the same wherever it appears.
- The same item shows the same state on every surface; no surface shows a stale or separate copy
  (N10).
- Usable across typical desktop window sizes and display scaling. Navigation may condense, but
  every destination and section stays reachable, and the active timer and notification entry stay
  visible.
- Fully operable by keyboard with visible focus and a predictable order. Dismissing a transient
  panel, dialog or surface returns focus to what opened it; returning from a link restores focus
  where the user left.
- Status is never conveyed by color alone; shortened or icon-only controls carry complete
  accessible names.
- Motion is never required to understand a state change and follows the Animations setting (C17),
  which starts out as the system's reduced-motion preference.

## Cross-interface flows
Each flow must work end to end with shared state.

| Id | Flow | Navigation and shared-state expectation | Requirements |
|---|---|---|---|
| W01 | Create task, then focus | P05, start focus from P04, P01 or a widget, timer notification, session history. | R02, R03, R15 |
| W02 | Manage reminder | U6: create, edit or cancel, due notification, snooze or dismiss, history and the linked item. | R15 |
| W03 | Configure shortcut | C07: select a scoped internal, desktop, agent or automation action, assign or disable, invoke via wheel or hotkey; permission or conflict feedback. | R14 |
| W04 | Agent plans the day | P03 or U3, proposed plan, user approves, P04 and P01 show the saved changes. | R02, R10 |
| W05 | Character follow-up | P02 topic, P03, optionally save a journal entry, a record of what helped or a memory, inspect or edit it in the owning destination. | R06, R11, R13 |
| W06 | Adjust personality | C03 preview and apply, return to the same conversation; same operations in the new style; character and voice unchanged. | R12 |
| W07 | Change character or voice | C02 or C04, preview and apply; the desktop surface or speech changes without changing task state. | R12 |
| W08 | Automated reminder | P12 rule, execution status in U7, notification, the relevant task or habit. | R16 |
| W09 | Correct personal context | P10 or P11: pause, correct, exclude or delete with clear scope; the agent then uses only the revised context. | R09, R13 |
| W10 | Configure and return | From a main destination with an item open and a timer running, open configuration (directly or through a link to a section), change a setting, return: same destination and item, timer and any agent response or job uninterrupted. | R18 |
