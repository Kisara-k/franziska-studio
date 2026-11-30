# Implementation plan — milestones and gates

Build a usable version, keep it working, then add functionality. The scope in `REQUIREMENTS.md` is the long-term product. This plan is an initial ordering, not a promise that all features must be built in one session. Use scenario IDs from `SCENARIOS.md`. Do not mark a gate passed without the specified verification; report environmental blockers separately. Design-only work is not implementation.

## Dependencies and stopping rules

- M0 supplies the design handoff for M1; M1 establishes reliable direct operations; M2 depends on M1; M3 depends on M2. M4a and M4b can be implemented separately after M3. M4 is not a prerequisite for unrelated productivity work.
- M5 and M6 may be interleaved after M2, provided each slice has its required services and context permissions. M6 wellbeing-aware replanning depends on the relevant M5 planner slice; habit-widget checks depend on the widget foundation. Individual M7 rules may be built once their services exist, but full M6/M7 gates require all their relevant dependent slices; mark unavailable branches deferred, not passed. M7 depends on the M1 scheduling baseline and each capability used by an enabled rule. Implement rules only after their target operations exist. M8 integrates the required slices, including M4; M9 can begin whenever a usable baseline exists.
- A gate is evaluated against the selected slice, not future features. Mark each result passed, failed, blocked or deferred; do not infer passing live or device-specific tests from stubs or compilation. A blocker does not justify silently expanding scope or marking a milestone complete.
- M1 supplies simple notification and status access; M7 expands these into full shared management panels. Do not defer visibility of a real M1/M2 error until M7.
- Design for agentic entry from M0/M1; keep M1 deliberately small and proceed to M2 as the next milestone after the first reliable direct workflow. Do not build a mock agent or expand conventional productivity features before testing the agentic experience.

## M0 — Interface design (Codex / OpenPencil)

Use `prompts/01-DESIGN.md`. Deliver editable design, reusable UI vocabulary, representative frames for all pages/surfaces at appropriate fidelity, flow checks, references and updated `DESIGN.md`. Gate: user can inspect the actual design and the implementation agent has usable visual references for the first workflow, including component/layout/styling details; the first workflow (including reminder management) and later independent settings/interaction surfaces are clear; agent entry and actual-result presentation are designed. No application code yet. Open secondary design decisions may remain.

## M1 — Working desktop foundation and first slice (Claude)

Use `prompts/02-BOOTSTRAP.md`. Initialize/reuse Tauri/React/TypeScript/Vite/Rust and SQLite, actual shell/navigation, tray/lifecycle where needed, persisted preferences and versioned migrations. Implement tasks (basic CRUD and status), a usable focus timer associated with optional task, and a basic persisted reminder CRUD, due/completion notifications, snooze/dismiss and notification history appropriate to the slice. Implement basic history of completed sessions and state across views. Other nav items may be explicitly marked planned, not fake working features. Reserve the designed agent entry point without mock functionality. Isolate dev/test data and notifications from personal data; enforce one scheduler owner per profile. Provide a basic documented consistent backup/restore operation covering the data and settings introduced in M1. Keep foundation proportional to this slice.

Gate: app runs locally; manual task CRUD, focus start/pause/resume/stop/complete and reminder flow work; UI state agrees across visible surfaces; data persists after restart; test sleep/restart/missed due times and notification duplication where feasible; no model needed. Run relevant S10–S12 (manual only), S28 (local operations), S29 (window/tray lifecycle), S31–S32, S42. Validate manual conflicts from S30 if multiple entry paths exist. Verify same-profile duplicate launch cannot dispatch twice, isolated dev/test cannot access or reset personal data, and development notifications are disabled or clearly distinguished. Verify backup and restore of representative M1 data in isolation, including safe review of restored pending work. Record how to launch, build, test and locate each data profile; measure idle CPU/memory baseline with conditions. This is the first usable baseline; preserve a reviewed commit when authorized.

## M2 — Text agent and shared operations (Claude)

Connect one chosen/configurable model provider; use an actual test provider/account if available (no hardcoded secret). Add conversation input/history, streaming if supported, tool calls for existing task/timer/reminder operations, selected relevant context with explicit external disclosure policy, direct structured operation results independent of model commentary, bounded execution, confirmations when necessary, cancellation and clear errors. A test stub is acceptable for automated integration tests only; do not present it as a connected model. Add quick interaction entry point if straightforward, otherwise M5.

Gate: ordinary text chat works with no unrelated tool use; manual and agent paths share state; create/complete task, start timer, set reminder with real result; clarification, failure, cancellation and offline deterministic paths behave correctly; direct results remain accessible even if the model fails; verify denied disclosure never reaches the provider on initial or subsequent calls, including sensitive tool results; verify approval scope and revalidation. S01–S02, S07 (task decomposition only), S10–S12, S13 (outbound-disclosure checks using available synthetic context and tool results; activity history itself is M6), S27–S30. Exercise basic configured-provider availability from S26; full module management is later. Explicitly identify any live-provider tests blocked by missing credentials.

## M3 — Personality and companion prototype

Add configurable personality/support style independent of character and app rules. Add basic Companion continuity on shared conversations; temporary character surface (static or simple animation), show/hide and basic presentation state. Character and Personality pages must be real controls for implemented behavior. Keep ordinary functionality and direct response mode available. Start using the app for everyday work once the personal-use readiness gate below passes.

Gate: switching personality changes style without changing validated action effects; character can be hidden/replaced; same conversation/history, no second agent; no unnecessary interruptions; avatar failure leaves app useful. S04–S06 (character and personality only), S17 (support preference), S40 (no unrequested companion output; full rule/quiet-mode handling is M7). Do not require a finished 3D model.

## M4 — Voice and 3D character (split if useful)

M4a: add configurable STT and TTS engines/providers (one working implementation of each is sufficient initially), device/voice configuration as supported, activation and natural interruption/cancellation, visible states/errors; text-only fallback. No audio-native model. M4b: select an appropriately licensed character asset and renderer after a small prototype. A narrowly scoped earlier feasibility spike is optional for transparency, input handling and resource use; do not delay other milestones for a final model. Connect rendering to idle/listening/thinking/speaking/expression state, basic animation and lip sync where practical; record idle/active resource behavior against M1 baseline, including hidden/visible modes where applicable. Model, rig and animations can change. Separate voice, personality, character settings.

M4a gate: speech uses the same agent and operation path; interruptions stop relevant speech without cancelling unrelated jobs or committed/durable operations; voice failure leaves text/direct actions usable; denied external speech disclosure sends no prohibited payload. S03, S05–S06 (voice portions), S13 (speech disclosure), S27 (where voice initiates actions). M4b gate: renderer is optional and failure leaves text/direct actions usable; changing assets does not affect stored productivity data; verify expression/presentation and resource behavior. S04–S06 (character portions). Verify combined behavior once both exist. Record M4a and M4b results independently. An isolated worktree is optional for the renderer spike; integrate only if justified.

## M5 — Planning, shortcuts, widgets and everyday workflow

Implement Planner (day/week, time allocation, plan changes), next-action assistance, richer Tasks & Projects, work session history; direct shortcut wheel/gesture and quick interaction, compact timer/next-task widgets, configuration. Support configured scoped desktop launches/locations as well as internal shortcuts and agent entry; link automation assignments when their rules exist in M7. Add app links/shared updates and measure responsiveness. Work in smaller slices; each has UI/service/storage/agent binding when applicable and test.

Gate: plans reflect actual tasks, user-approved changes, timer state shared; shortcuts execute without AI where deterministic; widget actions affect same underlying service. S07–S15 (task/time/history portions; wellbeing and opt-in activity context follow in M6), S23–S25. Triggered resumption S34 belongs to M7. Test conflicts and recovery. No need for AI planning until manual plan editing is reliable.

## M6 — Personal management, wellbeing and personal context

Introduce Habits & Routines (including habit widget controls where appropriate); Journal & Wellbeing; Goals & Aspirations; basic reviews; selective Personal Memory and opt-in Activity History/context in separate feature slices. Implement manual workflows first for each, then agent access and cross-domain use. Preserve provenance/freshness, corrections, pause/deletion and exclusion from personalization across maintenance/reindexing. Separate collection, retention, retrieval and external disclosure permissions. Do not require wearable or screen-archive integrations.

Gate: data can be recorded and corrected; dated context is not treated as current; wellbeing can influence a proposed plan without automatically changing it; aspirations are not silently tasks; memory uses selective retrieval; privacy settings actually constrain collection, retention, retrieval and external disclosure; forgetting survives reprocessing of retained sources. S13–S22, S09 (wellbeing-aware replanning), S25 (habit-widget shared state where implemented). Validate direct review and memory maintenance behavior where implemented; scheduled S35–S39 belong to M7. Decide source/retention and extend the M1 backup/restore path for new records/assets before collecting them in personal use; check restored exclusions and pending schedules, including absent newer records.

## M7 — Automations and proactive interaction

Extend existing durable scheduler/events into configurable rules, conditions and actions. Add Automation page and expand the Notifications & Reminders and Background Operations panels; relevant triggered suggestions, follow-ups, suppression/quiet conditions and job inspection/cancellation. Start with a small set of actually useful triggers. Do not build a universal workflow engine. Personality initiative is independent of global interruption permission.

Gate: direct scheduled operations work offline; trigger eligibility, optional message generation and delivery separate; recurrence, duplicate prevention, conflicting policy precedence, quiet hours, missed-event recovery, failure and cancellation verified. Exercise foreground request, background review, due reminder and speech interruption (if available) concurrently; verify independent results and no duplicate schedule execution. S26 (rule/tool availability as applicable), S27–S32, S33–S42. Exercise restored schedules and execution records before enabling rules in a restored profile; distinguish authorized catch-up from uncertain prior external effects. Full module-management UI may be completed in M8. Start with explicitly enabled behaviors; expand based on use.

## M8 — Extensions and integrated alpha

Complete gaps in required pages and tool/module configuration; introduce approved integrations individually. Improve cross-domain Reviews & Insights, context and personal follow-ups as evidence permits. Verify a full day, from briefing through work and reflection, plus restart/offline behavior. Ensure planned/unsupported features are labeled clearly. Do not expand scope to email or audio-native AI. Gate: S43 plus all relevant earlier scenario regressions and coverage of R01–R18. Revisit every deferred/partial scenario branch from earlier gates; record explicit results, not inferred passes. A milestone may have an explicitly approved deferred scope, but must not be labeled full-scope acceptance while required workflows are unimplemented or unverified. Document remaining issues and actual supported capabilities. Visual refinements need not block a usable alpha.

## Personal-use readiness gate (not a separate milestone)

Before relying on any build with real personal data (normally M3, or earlier at M1/M2 if desired), verify a normal launchable desktop build without a manually running development server, isolated personal/dev/test data, backup and restore in isolation, correct tray/quit/restart behavior, and a safe update and recovery procedure. Preserve a known working release and compatible data backup; older binaries may not read migrated schemas. Record gate evidence in the current milestone ledger. This gate does not prevent synthetic-data experimentation or require unfinished capabilities. Repeat affected checks when adding persistent data, changing migrations, packaging or background behavior. Test migration of representative existing data in an isolated profile before applying it to personal data; back up before update.

## M9 — Evolve through use

Keep a working release, use it regularly and classify issues as blocking (incorrect behavior/data/security), important (meaningful usability or repeated friction), or refinement (visual/presentation/optional optimization). Address blockers now, record others for appropriate slices. Measure real performance before large rewrites; migrate only when benefits justify remaining effort. Preserve user data via tested backups and migrations; use Git tags/worktrees for experiments. Change the design where lived experience contradicts it.

## Progress ledger (update after each milestone or sub-slice)

| ID | Status | Evidence / gate result | Deferred or blocked |
|---|---|---|---|
| M0 | Not started | — | — |
| M1 | Not started | — | — |
| M2 | Not started | — | — |
| M3 | Not started | — | — |
| M4a | Not started | — | — |
| M4b | Not started | — | — |
| M5 | Not started | — | — |
| M6 | Not started | — | — |
| M7 | Not started | — | — |
| M8 | Not started | — | — |
| M9 | Ongoing after baseline | — | — |

For completed work, record only meaningful commands/tests and actual results, manual checks still needed, intentional limitations, important architecture/design deviations, and next recommended slice. Keep ordinary project README accurate about actual launch/build/configuration and supported features. Generate it on bootstrap or update it when commands change; avoid maintaining duplicate design/architecture specs in the README.
