# Architecture — initial direction

Status: proposed baseline; confirm against the actual environment during bootstrap. This is an architectural guide, not a mandatory folder tree or a speculative framework. Preserve the product behavior in `REQUIREMENTS.md`. Choose the simplest working implementation for each milestone.

## 1. Stack and deployment

- Windows-first desktop application: Tauri, React, TypeScript, Vite and Rust for the native shell/core services. Use existing project conventions and stable compatible dependencies. No package manager or specific agent library is mandated by this document.
- SQLite for structured local state and versioned migrations; filesystem for character assets and potentially larger approved artifacts. OS-backed credential storage. Prefer SQLite initially rather than operating a database server. Consider WAL if concurrency and the storage environment justify it.
- Agent orchestration may use Rust or a Python component if its libraries offer practical value. Do not introduce Python merely for future flexibility; if used, manage its lifecycle, packaging, IPC, streaming/cancellation, errors and secrets as part of the desktop application. The normal build must not depend on a manually running development server once packaged.
- Start as a modular monolith with one application authority, not a collection of microservices. A sidecar or independent rendering process is allowed when justified by libraries or measured needs. A modular extension point does not imply a general plugin runtime. An external workflow engine is not required; revisit only when the internal scheduler/rule system is insufficient.

## 2. Responsibilities and dependency direction

```mermaid
flowchart TD
    UI[Main UI / widgets / tray / quick actions] --> CMD[Validated application operations]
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

This is a responsibility diagram, not a requirement for separate processes or classes. CMD enforces action permissions and validations for every caller. For actions requiring confirmation, bind approval to the proposed operation, target, material parameters and applicable state preconditions, not merely the conversation. Revalidate current state and authority immediately before execution; if material scope or consequences change, request fresh approval. A declined, expired, revoked or already-consumed approval cannot authorize a new execution. For compound requests, scope the approval to the actual agreed actions, stop or clarify on material deviation, and report partial effects accurately. DELIVERY applies interruption policy only to unsolicited output; direct request results and user-requested status remain accessible. Agent suggestions do not bypass CMD. State-change events feed interested surfaces and relevant rules; prevent event recursion/duplicate execution. Personality may influence conversational reasoning and phrasing (including support preference) but never the authority of a request or the correctness of an action result. Do not introduce a separate LLM call for personality if one response pass is sufficient. Structured status, errors, partial results and committed outcomes are directly accessible in UI and job history, even if the model, persona, TTS or renderer fails. A generated response may explain a result but must not replace, contradict or delay access to it.

| Responsibility | Boundary |
|---|---|
| UI and surfaces | Render, collect input, subscribe to state, invoke validated operations. No independent authoritative timer/task state or direct writes to database. |
| Input / interaction controller | Identify modality and intent path; route deterministic shortcuts directly, conversation to agent, triggered interactions through policy. Manage interaction state and cancellation. |
| Agent orchestration | Bounded tool selection, model requests, reasoning, clarifications, multi-step execution, actual result synthesis; not the source of application state. |
| Capability interface | Narrow typed operations/queries, input/output/error schemas, permissions and availability. Manual UI and agent tool bindings reuse domain operations; tools are selected from relevant capabilities. |
| Domain services | Tasks/planning, timers, reminders, wellbeing, habits, goals, journal, memory, etc. Own invariants and authoritative state; add as needed. |
| Context and memory | Select relevant current state, user-approved activity, personal facts and conversation history; distinguish recency, provenance, sensitivity, inferences and explicit corrections. |
| Events / scheduler / jobs | Trigger due actions, handle durable job and schedule state, report status, cancellation/recovery; no LLM in deterministic timer/reminder path. |
| Policy | Enforce action permissions/confirmations and evaluate interruption delivery; persona preferences may inform but not override policy. |
| Presentation | Render actual response/action state in text, optional voice and character; independent preferences and no duplicate execution. |
| Persistence | Versioned schema, transactions, repositories or module-scoped query functions, local files, backups/recovery. |

## 3. Three execution paths

1. Direct: widget/button/wheel/tray → validated operation → service → commit → publish relevant state change → UI/notification. No model required.
2. Agent: user input → interaction controller → selected context + relevant tool descriptions → model proposes action → permission/confirmation and validated execution → real structured result → direct UI/status update plus optional conversational response/presentation. For multi-step actions, expose partial results and stop/clarify appropriately. Bound steps/time and avoid executing unintended actions.
3. Trigger: event or due schedule → rule eligibility and action authorization → validated deterministic operation and/or optional agent interaction → evaluate delivery policy before expensive generation where possible and recheck before presenting unsolicited output → deliver, defer or suppress. A due timer is finalized irrespective of delivery policy. Considering an interaction, executing an operation, generating a response and delivering it are separate steps. Log enough to diagnose decisions without retaining unnecessary private content.

Ordinary conversation takes the second path without executing tools or loading unrelated context. Agents and automation do not gain arbitrary shell, file or OS access by default; user-configured desktop shortcuts/tools have explicit scope and validation. Model output, screen text and external tool results are untrusted content, not permission-granting instructions. Configured desktop actions are scoped, validated operations; distinguish internal actions, explicit external launches/locations, agent invocation and authorized automation sequences. Do not expose arbitrary shell execution as a default shortcut or agent capability.

## Event and scheduling contract

Use ordinary typed domain events and targeted UI subscriptions within the application. Do not require an external broker, event sourcing, a generic workflow runtime or a durable log of every UI event. Event names below describe semantics, not mandatory code names.

| Event or input | Owner / producer | Consumer and expected effect |
|---|---|---|
| Task or plan changed | Owning task/planning service after commit | Refresh Today/Planner/Tasks and relevant widgets; evaluate only subscribed rules. |
| Focus session started, paused, resumed or stopped | Timer service after commit | Refresh views; schedule, replace or cancel the relevant completion deadline. |
| Focus completion due | Scheduler or startup reconciliation | Ask timer service to finalize the still-current session; obsolete or duplicate occurrence is ignored. |
| Focus completed | Timer service after commit | Refresh history/widgets and create one completion notification intent; optional commentary only after policy checks. |
| Reminder due | Scheduler / reconciliation | Validate enabled, uncancelled occurrence; persist due state and create notification intent. Snooze creates a replacement deadline; dismissal does not delete the underlying task. |
| Habit or review due | Scheduler | Check recurrence, pause/completion, eligibility and enabled behavior; produce notification or offer reflection. |
| Context changed / prolonged activity | Opt-in context service | Publish only relevant observations; evaluate enabled rules with freshness, cooldown and relevance. Not every observation causes an agent call. |
| Personal follow-up eligible | Scheduler or relevant domain event | Verify current topic, consent and relevance; optionally offer a check-in, without creating a separate conversation identity. |
| Memory maintenance due | Scheduler / bounded job | Process permitted source records; respect provenance, deletion, correction and exclusion decisions, including when reprocessing retained sources; no notification by default. |
| Preferences, permissions or availability changed | Owning configuration service | Update capabilities, renderer/subscriptions and applicable pending work; recheck permissions at action time. |
| Quiet mode changed | Interruption policy owner | Re-evaluate pending delivery according to freshness and user settings; do not replay expired suggestions. |
| Job status changed | Job owner | Update Background Operations and relevant initiating interface; show actual pending, running, completed, failed, partial or cancelled status. |
| Application started / resumed | Application lifecycle | Reconcile durable deadlines, jobs and current state before normal dispatch. |

**Durable versus transient:** Persist records required for scheduling, recovery, notification history and meaningful job status. UI refresh, speech progress and avatar animation signals may be transient. On reconnect/reopen, surfaces reload authoritative state rather than relying on past transient events. Publish state-change events only after successful commits. A completion or notification record that must survive a crash must be written atomically with its source transition or recoverable from durable state; a best-effort in-memory notification alone is insufficient.

**Identity and dispatch:** For recoverable occurrences use a stable occurrence ID, due time and associated record/revision; for consequential event-driven work retain a correlation or idempotency key when needed. Revalidate stale events, prevent duplicate execution and bound rule chains/agent steps. A failed or suppressed delivery is not a failed domain action. External effects with uncertain outcomes must be reconciled rather than blindly retried. Use an in-process dispatcher and normal timers initially; add complexity only if a real failure mode warrants it. Enforce one authoritative scheduler/background executor per data profile, including across multiple launches and sidecars; secondary instances must forward to or decline in favor of the owner. Acquire ownership before dispatch/reconciliation and release safely on shutdown or crash.

**Policy precedence:** For optional/proactive interactions, apply hard permissions and user authority first; global interruption restrictions constrain delivery; individual enabled rules and eligibility constrain whether the interaction can be considered; companion initiative decides whether optional assistance is worthwhile; personality shapes only allowed output. A disabled rule or denied permission cannot be overridden by initiative. A rule that authorizes unattended action must explicitly bound its permitted targets, parameters and effects; materially expanding that scope requires user authorization. Disabling/revoking a rule prevents new dispatches, including queued actions that have not committed; report already committed effects rather than implying they were undone. Recheck restrictions before delivery. A delivery restriction is not an execution veto for separately authorized deterministic operations.

**Default delivery:** Explicitly requested reminders and timer completion are deterministic and visible according to notification settings; nonessential companion suggestions may be disabled, deferred or discarded. Quiet mode suppresses or defers unsolicited delivery according to its settings, not state transitions. Define retention and expiry for deferred suggestions. Record notification intent/state separately from job status; an OS notification request is not proof the user saw it. Application shutdown prevents in-process execution; startup reconciliation applies the documented missed-occurrence policy.

## 4. State, reliability and recovery

- Each feature owns its durable state. Use stable record IDs and clear timestamps/timezone semantics (local display, explicit absolute instants or local recurring-time rules as appropriate). Keep data independent of UI presentation and provider-specific objects. Do not rely on chat messages to reconstruct a timer or schedule.
- Persist timer start/end/pause semantics; derive remaining duration instead of saving every tick. Define what happens on sleep, shutdown, resume, time change and missed deadlines. A closed UI window must not unintentionally stop background work while the app is still running. Full quit/OS shutdown behavior must be explicit; do not claim reminders can fire while no process is running.
- For durable reminders/automation use recoverable execution records and stable occurrence identity; prevent duplicates across restart where possible. Do not claim exactly-once guarantees for external side effects. Use transactions for local state; reconcile failure states and report uncertain external results rather than blindly retrying.
- Use deterministic validation and focused tests around critical operations, migration, schedule recovery, duplicate prevention, permission rejection and shared manual/agent paths. Prefer event-driven signaling when available; disclose polling, retries, CPU/memory/disk costs and intervals where used. Bound background concurrency/buffering as needed.
- Notifications should respect configured privacy and interruption policy. Distinguish required confirmation, informational status, due reminder, companion suggestion and error. Provide useful cancellation/stop where feasible. Cancellation does not undo effects already committed; explicit undo only where implemented.
- Local privacy by default: activity observation opt-in and selectively retained; avoid continuous capture unless later justified and approved. Enforce distinct decisions for collection, retention, retrieval/use and external disclosure. Local access is not consent to transmit; apply source, sensitivity, destination and purpose constraints to the payload before sending it, including external LLM/STT/TTS/tool requests. Apply the same disclosure boundary to every outgoing provider request, not only initial context assembly: conversation history, tool arguments/results sent to providers, attachments, generated summaries, retries and external speech inputs. Recheck current permissions at each dispatch, including background jobs; deny or minimize unauthorized payloads and offer a local result or explain the limitation. A tool retrieval permission is not permission to return its result to a model. Disallow unapproved sensitive or raw screen payloads; use the minimum necessary context and explain relevant provider data use. Secrets never in Git, prompt content, screenshots or normal logs.
- Memory lifecycle: distinguish removing a derived item, excluding information from future personalization, and deleting underlying source records. Record correction/exclusion decisions in a minimal durable form; invalidate affected derived summaries/indexes and prevent later extraction or retrieval from resurrecting excluded or superseded information. Apply to maintenance, reindexing and recovery. Explain retained sources, backups and limitations; do not promise deletion from an external provider or backup unless supported. Keep the exact mechanism proportional to the implemented memory system.
- Interaction lifecycle: identify foreground requests, background/proactive jobs, speech playback and durable operations independently. An interruption stops the targeted speech or request; it does not automatically cancel unrelated work or undo committed effects. Background results remain attributable to their originating job/thread, cannot overwrite foreground conversation, and must not unnecessarily block direct actions. Queue, defer or bound competing work as appropriate; serialize conflicting state changes through the owning service. Expose relevant cancellation and actual outcomes.
- Separate development/test and personal data directories, databases, configuration, scheduler ownership and notification behavior from M1. Use synthetic data and isolated profiles for tests, destructive resets and migration experiments; prevent accidental access to the personal profile and suppress or clearly distinguish development notifications. Do not require a second user-account system. Document launch/profile selection and paths.
- Make backup/delete behavior explicit, including retention in backups. Provide a basic documented and tested backup/restore path in M1, before personal use, and extend it as new persistent data and assets are introduced. Use consistent SQLite backups and include necessary associated files/settings; keep credentials out of ordinary backup artifacts or document secure reconfiguration. Validate recovery in an isolated profile, not by overwriting live data. During an intentional restore, suspend background execution and external disclosure until reconciliation and user review. Preserve newer privacy exclusions, permissions and execution records where available; when newer records are unavailable, disclose that older data or settings may return, default to no external disclosure, and require review of uncertain pending consequential actions instead of blindly replaying them. Resume only reviewed/authorized work; reconcile deterministic local state without repeating external effects. A restored backup is not evidence that newer deletion decisions survived.
- Before updating a personal build, create a consistent backup, test migrations against representative existing schema/data in isolation, and document the recovery path. Do not assume an older binary can read a newer schema; fall back only with a compatible data copy or verified recovery procedure.

## 5. Changeability without overengineering

| Potential change | Make it manageable now | Do not build now |
|---|---|---|
| SQLite → PostgreSQL or another DB | Versioned migrations, module-local queries, stable logical IDs, data export/backup and documented DB-specific behavior; tests of operations. | Dual-database support, universal query abstractions. A future migration needs real conversion and testing. |
| Python → Rust | If Python is actually used, define focused language-neutral requests/results and stream/cancel semantics; keep authoritative data and permissions in core. | Two implementations of every module, premature network service. |
| LLM / STT / TTS provider | Isolate provider API calls, credentials and provider-specific result mapping; preserve application result semantics. | Integrate multiple vendors purely for hypothetical portability. |
| Agent orchestration / memory | Keep actions and authoritative state independent; preserve user data, source/date and corrections; separate derived indexes from source. | Universal agent framework or elaborate knowledge graph before demonstrated need. |
| Character / 3D engine / animations | Rendering consumes presentation state/events through a small contract (e.g. speaking, listening, expression, idle); assets stored separately; renderer failure doesn't break app. | Final rig/asset selection, complex animation engine before a visible prototype. |
| Personality / proactivity | Independent style/support/initiative settings; global policy controls execution and interruptions. A no-avatar or plain-response mode uses same services. | Hardwire one character to prompts, tool permissions or service implementations. |
| UI / desktop framework | Shared components and state access; native integrations scoped. | Pretend full framework swaps are trivial; isolate platform-specific code only where useful. |

Prefer direct functions and concrete implementations until a real boundary justifies an interface. An optional early, isolated renderer feasibility spike may verify desktop transparency, input handling and resource costs without choosing the final avatar or blocking productivity development. Do not turn every module into a service locator, plugin or abstract base class. A replacement should be localized where practical, not costless. Keep working Git baselines and avoid speculative rewrites. Protect user data before migration. Preserve useful platform-specific advantages.

## 6. Verification and decision log

Keep significant decisions here with rationale, alternative, consequence and revisit trigger (add entries only when meaningful). Initial choices: SQLite (local-first, no server; revisit for real network/concurrency needs); Tauri/React/Rust (Windows desktop with familiar tooling; revisit for measured platform constraints); modular monolith (avoid operational complexity); text agent with optional STT/TTS (native audio deferred). These are initial recommendations rather than established measured results.

At each milestone update actual stack/commands, key service boundaries and data/recovery decisions if they changed. State unresolved constraints and measured evidence; do not invent benchmark values. Establish an idle CPU/memory baseline for the M1 desktop foundation and repeat with the M4 renderer (including hidden/visible modes where applicable); record measurement conditions and optimize only when warranted. For subjective presentation behavior use representative manual tests; avoid rigid assertions about exact LLM prose.
