---
updated: 2026-12-25
branch: main
history: [2026-12-25-profile-written-again, 2026-12-24-shared-values-as-the-library-has-them, 2026-12-24-appearance-through-theme-kit, 2026-12-24-hidden-windows-kept-drawing, 2026-12-22-live-walk-with-endroll-and-envoy, 2026-12-22-endroll-over-the-shared-connection, 2026-12-22-live-walk-with-engram, 2026-12-22-models-through-the-shared-library, 2026-12-22-applications-over-the-shared-connection, 2026-12-22-other-applications, 2026-12-15-endroll-integration-asked-for, 2026-12-11-mood-tracking-removed, 2026-12-11-memory-history-by-triggers, 2026-12-10-franziska-and-studio-start-separately, 2026-12-10-personal-use-open-workings, 2026-12-10-history-of-memory, 2026-12-07-conventional-commit-history, 2026-12-02-built-in-character-from-a-sprite-sheet, 2026-12-02-character-behavior-apart-from-rendering, 2026-12-02-who-set-an-idea-aside, 2026-12-02-reference-comparison, 2026-12-02-memory-section-and-rule-operations]
plan: docs/PLAN.md
---

# Handoff

Current development state, written so that work can continue from the repository alone. Overwrite it
at each handoff (git keeps earlier versions). Durable decisions go to `docs/history/`, not here.

## Goal
Deliver what [SPEC.md](SPEC.md) specifies. Milestone status is in the table in
[PLAN.md](PLAN.md): M1 to M8 built, M11 to M13 and M15 done; M16 (adoptions from the reference
projects) has its first group built; the others wait for the owner. M17 (a character that moves
well) is built; Live2D waits for the owner. M18 (a history of memory, and the application's workings
visible in the Studio window) is built, at the owner's word of 2026-12-11. M19 (Franziska and Franziska Studio start separately) is built and merged
into `main` at the owner's word on 2026-12-10. M20 (the character works with Endroll, the owner's
time tracker) is built on 2026-12-15 at the owner's request. M21 (the character reads, uses and
hands work to the owner's other applications, Engram, Endroll and Envoy) and M22 (models from presets of
the shared library `agent-kit`) are built on 2026-12-22; looking something up on the web (F3 of
their plan) is not.
Acceptance testing (formerly M9) and evolving through use (formerly M10) are standing practices
outside the milestones: [ACCEPTANCE.md](ACCEPTANCE.md) and [ISSUES.md](ISSUES.md). M14 (profiles)
was built and set aside; see [DEFERRED.md](DEFERRED.md).

## Constraints
- Requirements and criteria are in [SPEC.md](SPEC.md); design in [ARCHITECTURE.md](ARCHITECTURE.md)
  ("As built" describes the code) and [DESIGN.md](DESIGN.md); scenarios in [SCENARIOS.md](SCENARIOS.md).
- Every state change goes through an operation in the registry (`src-tauri/src/ops.rs`); the
  frontend never touches the database. `src/config/` imports nothing from `src/main/`.
- The dev and test data profiles are the only ones checks may touch. How to test as a user
  without touching personal data: [DEVELOPMENT.md](DEVELOPMENT.md), "This project".
- Memory is written by two paths only, both through `memory::add`; anything that reads across
  chats filters `mode = 'normal'` and never indexes a private chat. The journal is a source of the
  second path, not a third path.
- The character changes a task's planned day or time only through `plan.propose`.
- `src-tauri/src/agent/model.rs` is the only boundary to a model and names no provider;
  `src-tauri/src/ext/apps.rs` is the only code that knows the connection to other applications.
  The location and the switch of an application (setting `apps`) must stay out of every tool,
  prompt and tool result.
- `src-tauri/crates/agent-kit` and `src/agent-kit` are a copy of the shared library at the version
  in `.libraries.json`. Do not edit them here: change the library and copy it again.

- `src-tauri/crates/theme-kit` and `src/theme-kit` are the same kind of copy. Draw with its tokens and
  controls, inside `@layer app`; a new value of this application goes to `src/design/tokens.css`.
  Set no `--ui-*` or `--t-*` value for the whole application and restyle no kit class.
  Errors, warnings, success and information always have `--ui-danger`, `--ui-warning`, `--ui-success`
  and `--ui-info`.

## State
- [verified by test and in the demo build, 2026-12-25] A dropped profile is written again
  ([record](history/records/2026-12-25-profile-written-again.md)). [not verified] with a live model.
- [verified, 2026-12-24] **Appearance** ([record](history/records/2026-12-24-appearance-through-theme-kit.md)):
  Studio, Appearance (C17) sets the look of every window. Seen in the test build in dark, light and
  at the ends of the ranges.
- [not verified] The appearance with Windows transparency effects on (they are off on this
  computer), at other display scales, and the wheel, widgets and character over a real desktop in
  light mode.
- [verified, 2026-12-01] **M15** ([record](history/records/2026-12-01-journal-memory.md),
  [archived plan](plans/archive/m15-journal-memory.md)): typed journal entries are learned in the
  background, a memory can carry the day it is about and is raised around it, the character reads
  the journal of a period (`journal.read`), offers what helped before and a lighter day, and cannot
  move a plan without an approved proposal. `pnpm verify` passed (20 Vitest, 148 Rust tests, 2
  ignored). The gate rows S06, S09, S18, S45, S46, S48 and S49 passed live in the dev build
  ([ACCEPTANCE.md](ACCEPTANCE.md), "M15 gate").
- [verified, live] Two faults found by that run were fixed in it: one journal entry replaced the
  profile, and a remembered strategy had no date.
- [not verified] M15 with quiet mode on or initiative off in the running app (tests only); the
  ten-minute wait before an entry is read unasked; correcting a journal memory in the interface;
  whether journal memory is useful over weeks (ISSUES I28).
- [verified, earlier; not checked again] The state before M15 (two modules, M8 automations, the
  M12 and M13 live checks, the motion fixes) is in the previous version of this file
  (`git log -p -- docs/HANDOFF.md`) and the records it linked. Idle use was not measured again
  after the orb's backing sprite was added.
- [not verified] Dragging and resizing the character with a real mouse; the quality of motion
  watched live; recognition of a real voice; a real sleep and wake; the installer; keyboard-only
  operation and narrow window sizes.
- [deferred, not built] Reconciliation of newer exclusions and execution records when an older
  backup is restored (a branch of S42). S43 stays deferred until it is run end to end.

## In progress
- [verified by test, reported from the plan's dispatch records, 2026-12-22] **M21 and M22 are
  built** ([plan](plans/m21-apps.md); records:
  [the owner's decision](history/records/2026-12-22-other-applications.md),
  [the adapter](history/records/2026-12-22-applications-over-the-shared-connection.md),
  [models](history/records/2026-12-22-models-through-the-shared-library.md),
  [the walk](history/records/2026-12-22-live-walk-with-engram.md)). The character has nine tools
  for Engram (`engram.describe`, `.read`, `.workflow`, `.request`, `.progress`, `.open`,
  `.settings`, `.history`, `.action`) and starts Engram in the background when it is closed. Studio
  has two new sections: Applications (C16: found or not, running or not, a location, the switch)
  and Models (C05, the shared library's page, in place of AI Providers). Chat and background
  learning are the tasks `franziska.chat` and `franziska.remember`, each on a preset the owner
  chooses; `agent/provider.rs`, `secrets.rs` and the setting `provider` are removed. `pnpm verify`
  passed on `b39729b` (214 Rust tests, 69 UI tests).
- [observed live, reported by the session that ran it, 2026-12-22] The walk with Engram, dev builds
  of both, Chat on Claude's smallest model: she reads notes, uses a direct action when one fits and
  hands everything else to Engram's own AI with `request` then `progress`, in the owner's sense and
  without conditions of her own; she says when a review waits and can open it; an approval is
  answered only in Engram's window (her attempt is refused and she opens the request there); with
  Engram's own switch off she has no tools for it and Studio shows it as not found. Two faults in
  the tool wording were fixed on the way (`c70f19d`, `be4e7de`).
- [not verified] `pnpm verify` after `c70f19d` and `be4e7de` (they change tool descriptions and one
  test line; no run is recorded). OpenRouter and Ollama. A real key in Credential Manager. Stop and
  an approval on a live model inside Franziska. A file path handed over instead of pasted text. The
  release executables driven end to end; whether the release was rebuilt since M21 is not recorded.
- [open, none accepted by the owner] Any program running as this Windows user can read an
  application's registration file with its connection token, and can write one and so choose which
  program is started. What she reads from an application goes to her own model. Wording that skips
  a review ("just add them") is matched in the whole message, pasted text included. She tends to
  send `review: "ask"` unasked and to explain it wrongly. Only `progress` answers are guarded, and
  `request.files` lets the model name any local file. With memory on she learns from chats held
  for testing. `open` takes the foreground.
- [not built] F3 of the plan (a separate agent with web search); a history with undo for the
  character's own records.
- [verified by test, 2026-12-22] **Endroll and Envoy are offered like Engram**
  ([record](history/records/2026-12-22-endroll-over-the-shared-connection.md)): one row each in
  `ext/apps.rs`. The M20 adapter (`ext/endroll.rs`, the Endroll module and its path setting) is
  removed, the agent's choice. `pnpm verify` passed (69 Vitest; 199 Rust tests, 2 ignored).
- [observed live, 2026-12-22] The walk with Endroll and Envoy
  ([record](history/records/2026-12-22-live-walk-with-endroll-and-envoy.md)): read, timer start
  and stop, a feed added and removed (Envoy asked in its window), its history opened, a closed
  Envoy started, a switch turned off.
- [not verified] `review_ready`, Endroll's approval, starting a closed Endroll, a request handed to
  Endroll's or Envoy's own AI.
- [open, none accepted by the owner] With a switch off she still recalls what earlier chats read
  from that application. A switch starts on when the application is found, also for Endroll where
  its old module was off. What she can read and where it goes: [security.md](security.md).
- [verified by test and in the dev build, 2026-12-11] **Mood tracking is removed** at the owner's word
  ([record](history/records/2026-12-11-mood-tracking-removed.md)): no check-ins and no Wellbeing
  switch; the journal, habits and what helped stay. Dev and test databases converted, with
  `franziska.db.before-mood-removal` beside each. [not verified] with a live model; the release
  build is from before this change.
- [verified by test and in the dev build, 2026-12-11] **M18 is built**
  ([plan](plans/m18-open-workings.md),
  [record](history/records/2026-12-11-memory-history-by-triggers.md)): table `history` (migration
  008) is filled by triggers with wording that was replaced or removed, for memories, the profile,
  topics and journal entries (`history.list`, `history.erase`); the core keeps what the last 20
  replies were given and ran, in memory only (`trace.list`, `trace.get`); Studio has the section
  C15 Workings (`src/config/Workings.tsx`). Observed live: three history entries after a correction
  and a removal, two replies with prompt and operation, erasing one entry through its dialog; after the section was
  reduced, a replaced topic, a reply with its operation and its link, and the erase dialog again.
- [decided by the owner, 2026-12-11] M18 gives visibility and changes no behavior: **I45** (a
  removed memory still answered from its kept conversation) is accepted, since "Remove" keeps the
  source by design. Workings is for somewhat expert use: no clutter, nothing showy, weight on what
  leads to a control (DESIGN.md, C15). The one behavior M18 itself would have changed was put
  back: "Delete source" leaves no copy in the history.
- [not verified] Workings at a narrow window size and by keyboard alone; a topic's and a journal
  entry's history live (tests only); the history after background learning replaced a memory
  (test only); S38 over a real maintenance run with the history in place.
- [verified by test and in the test build, 2026-12-10] **M19 is built**
  ([record](history/records/2026-12-10-franziska-and-studio-start-separately.md)): the primary
  window is Franziska, the configuration window is Franziska Studio, and each starts on its own.
  `franziska.exe` is the one host process; `franziska-studio.exe` is a launcher (334 KB in a debug
  build) that starts the host with `--studio`. Observed in the test build through
  `scripts/devtools.mjs`: a cold start with `--studio` shows Studio and leaves Franziska hidden; a
  plain second launch then shows Franziska; `franziska.exe --studio` and the launcher each bring
  Studio forward in the running process, with one process left; closing either leaves the other;
  with "keep running" off the process ends when the second window closes. `pnpm verify` passed
  (57 Vitest, 173 Rust tests and 3 in the launcher, 2 ignored).
- [not verified] M19 on the taskbar: the Studio window's own application id and relaunch command
  are set without error (`taskbar.rs`), but the taskbar entry and pinning it were not looked at.
  Whether Studio takes the focus when the launcher is started by hand (started from a script it
  came forward without focus). The launcher's message box when the host is missing.
- [verified, 2026-12-10] `pnpm app:build` in the worktree produced `franziska.exe` (44.7 MB) and
  `franziska-studio.exe` (0.3 MB) in `target/release`; neither was started. [open] The NSIS
  installer packs only the host, so an installed copy has no Studio launcher and no shortcut for
  it. Left so while nothing is built for distribution; the release folder and the two shortcuts in
  the project root are how the application is started.
- [open, the owner's] Both windows share one icon; a Studio icon needs a drawn asset.
- Otherwise nothing. The issues found by the M15 run and the older open ones were fixed in groups on
  2026-12-01 and are under Closed in [ISSUES.md](ISSUES.md) with their commits: I1, I3, I8, I17 to
  I25, I27. `pnpm verify` passed afterwards (20 Vitest, 151 Rust tests, 2 ignored), and the
  interface changes were looked at in the dev build. On 2026-12-02 the last three were settled
  ([record](history/records/2026-12-02-memory-section-and-rule-operations.md)): Configuration has a
  Memory section (C14), journal memories are dated by their entry and a rule's remark is told the
  time (I26, I28 closed), and rules keep their fixed list of operations (I4 accepted).
- [verified, 2026-12-02] **Usability walk** of the test build on an empty profile, as a new user,
  through `scripts/devtools.mjs`: every main destination, every Configuration section, the
  notifications panel, the widgets and the wheel. Eight faults were fixed in `4b9a372` and are
  under Closed in [ISSUES.md](ISSUES.md) (I29 to I36): dialogs keep focus and save on Enter, a
  refused reminder keeps its text, four kinds of record ask before deleting, key combinations are
  entered by pressing them, conversations and tasks can be filtered. Each fix was observed in the
  running test build; `pnpm verify` passed (24 Vitest, 151 Rust tests, 2 ignored).
- [open] Eight observations from the same walk were not fixed and are under Open in ISSUES (I37
  to I44); the two classed important are the missing first-start guidance (I37) and no way to
  retry a failed reply (I38).
- [in progress] **M16**: fifteen adoptions from the reference projects in
  `C:\Dev\Agentic\References\franziska-studio`, in five groups
  ([plan](plans/m16-reference-adoptions.md),
  [record](history/records/2026-12-02-reference-comparison.md)). The references were read, not run.
- [verified by test, 2026-12-02] **M16 group A is built**: a tool call's arguments are checked
  against its schema and plain scalars converted (`agent/args.rs`), the same failing call is
  marked on its second failure and tool use ends after the third, and a request whose connection
  failed before any text was shown is tried once more (`agent/mod.rs` `drive`). Tests in
  `agent/resilience_tests.rs`; `pnpm verify` passed (24 Vitest, 168 Rust tests, 2 ignored).
  [not verified] against a live model. Two parts are narrower than first proposed, with the
  reasons in the plan: tools stay listed on the last step, and HTTP 429 and 5xx are not retried.
- [verified by test and in the dev build, 2026-12-02] **M17 is built**
  ([plan](plans/m17-avatar-behavior.md),
  [record](history/records/2026-12-02-character-behavior-apart-from-rendering.md)): what the
  3D character does is computed in `src/avatar/behavior/` and put on bones by `vrm/rig.ts`; states
  and moods ease, the eyes lead the head, a mood has a bearing and a reaction, six gestures were
  added; the desktop character hangs while carried, sits on the top edge of a window it is set
  down on (`perch.rs`) and falls when that window goes. The numbers observed live are in the record.
- [verified by test and in the dev build, 2026-12-02] **The built-in 2D character is Furina**, a
  full-body character drawn from the owner's sprite sheet
  ([record](history/records/2026-12-02-built-in-character-from-a-sprite-sheet.md)):
  `sprite/director.ts` picks the frame for each state, mood, gesture, looking direction and carry,
  `SpriteAvatar.tsx` draws it, and it stands on window edges as the 3D character sits on them.
  The drawn vector placeholder is removed (it is in Git at `e03b032`). `pnpm verify` passed
  (57 Vitest, 170 Rust tests, 2 ignored).
- [open, before distribution] The built-in character is a fan drawing of a Genshin Impact
  character, generated by the owner for personal use: replace or clear it before distributing.
- [not verified] M17 and the 2D character with a real mouse drag (the pick-up was started from a
  script); how the motion feels; idle use with the 3D rest rate now 20 per second without the orb
  too; a seat on a second monitor or another display scale; the 2D character's look toward the
  real pointer in all 16 directions and its bob with real speech.
- [open, the owner's] **Live2D** was not built: its runtime and sample models need the owner to
  accept Live2D's license agreements.
- The twelve ideas not taken were **set aside by the assistant, not reviewed by the owner**; the
  plan keeps them apart from an (empty) table of the owner's own decisions
  ([record](history/records/2026-12-02-who-set-an-idea-aside.md)).
- [not verified] In the walk: a conversation with a live model, voice, dragging the character,
  narrow window sizes, keyboard-only use of whole pages, pages holding many records, an
  input-method composition in the composer (the fix was read, not reproduced).
- [not verified] The idle reading behind I1 on a machine left idle; the refusal of an empty
  `journal.write` live (the model did not try it again; a test covers it).

## Working tree
- [2026-12-24] Hidden windows no longer draw (`shell::set_shown`,
  [record](history/records/2026-12-24-hidden-windows-kept-drawing.md)) and `franziska.exe --quit` ends the running application.
  [not verified] Both in the running app: idle use with windows hidden, each window drawing again
  when shown, and `--quit` with and without a running instance. [open] A minimized window is not
  covered.
- M19 is merged into `main`; its worktree and branch are removed.
- [verified, 2026-12-10] The small windows no longer show in Alt+Tab (`taskbar.rs`, an owner
  window). Checked in the test-profile build with `scripts/visible-windows.ps1`: the character,
  quick interaction and the three widgets, shown, all report `alttab=False`, also after the
  character switched click-through; Franziska reports `True`. That is the rule Alt+Tab follows,
  read from each window; Alt+Tab itself was not pressed. The release was rebuilt afterwards
  (`pnpm app:build`, passed) and not started.
- [open] `agent::tests::a_reply_nobody_typed_for_goes_to_the_latest_normal_chat_without_hanging`
  failed once in `pnpm verify` and passed on the next run: it asserts the turn is still listed
  after it was started, which a fast finish can beat. Not fixed.
- [verified, 2026-12-10] The release in the main checkout was rebuilt (`pnpm app:build`):
  `target/release` holds `franziska.exe` (the host) and `franziska-studio.exe` (the launcher), and
  the project root has `Franziska.lnk` and `Franziska Studio.lnk` pointing at them. Neither was
  started.
- Branch `main`, with `feat/m15-journal-memory`, `fix/issues-from-m15-run` and `fix/open-issues`
  merged into it and deleted. Activity is now recorded only while there is input
  ([record](history/records/2026-12-01-activity-needs-input.md)). The
  local branch `feat/m14-profiles` (tip `9c6d54a`) holds profiles; do not merge it without the
  owner (see [DEFERRED.md](DEFERRED.md)). Nothing was pushed.
- **Schema changed in place** (migrations 002 and 005, still seven migrations): `memories` gained
  `source_journal`, `concerns_on` and `raised_at`, `journal` gained `learned_body`. The dev and
  test databases were converted by a one-off script; each profile folder keeps
  `franziska.db.before-m15` (and `.before-modules`), which can be deleted. A database or backup
  from before M15 needs the same four `ALTER TABLE ... ADD COLUMN` statements, or learning stops
  silently (it swallows SQL errors). The profiles branch would need them too.
- [2026-12-11] The M18 check left two removed items about a favourite tea in the dev profile (they
  block a similar memory) and dropped its app-written profile, which learning writes again. Its
  two chats and the history entries were deleted; the dev database is now at schema 8, the test
  database migrates on its next start.
- The dev data is otherwise as before the M15 run: 29 chats, 8 remembered items, one journal entry (saved from a
  chat), three open tasks with none planned, no automation rule. The run's records were removed;
  the follow-up rule's run and its notification remain in the history lists.
- [2026-12-22] No proxy is used any more: live checks run on a preset chosen on the Models page of
  the build under test. The dev and test builds keep their presets and their list of other
  applications in `%APPDATA%\Agentic.dev`. Whether a dev build of Franziska or Engram is still
  running after the walk is not recorded here: check before starting one.
- The test
  profile's database was set aside for the walk of 2026-12-02 and put back afterwards; the records
  the walk made went with its temporary database.
- [as of 2026-12-15, not checked again] There is no personal data folder yet: the release build
  has not been started on this machine.
- The unmerged branch `design/m0-openpencil` predates this structure. Do not merge it.
- [verified, 2026-12-07] **Every commit message was rewritten** to Conventional Commits, so every
  hash changed; hashes in the docs were updated
  ([record](history/records/2026-12-07-conventional-commit-history.md)). `origin/main` still has
  the old history: publishing needs a force push, which waits for the owner. The old history is in
  `refs/backup/pre-conventional/*` and a bundle in `Data/Apps/franziska-studio/Outputs/git-backups/`.
- [verified, 2026-12-14] Two subjects that lacked a scope were reworded on local `main`
  (`feat(modules)!` 1a3e8b1, `docs(dev)` d83c221), which changed the hashes of the last four commits
  before this note. The scope rule itself is in the owner's global agent instructions (Claude and
  Codex), so it applies to every project; scopes are reused from `git log`. The previous `main` is in `refs/backup/pre-scope-reword/main`.

## Next steps
- M21 and M22: run `pnpm verify` on the current `main`; then `pnpm app:build` and refresh the two
  shortcuts, and try the release executables with the installed Engram (the personal profile has
  its own presets in `%APPDATA%\Agentic`, to be chosen once on the Models page). Then the owner's
  word on the open risks above, the checks listed as not verified, and F3.
0. The owner decides on the rest of M16: which groups to build after A (recommended B, D1, then
   C), and whether the two that change SPEC (initiative back-off, "allow for this chat") are
   wanted. An idea the owner accepts or rejects goes into "Decided by the owner" in the plan.
   Then the open issues, I37 and I38 first. One live chat with a small local model would show
   whether group A's note about a repeated call is heeded.
   For M17: drag the character by hand onto a window and off again, watch the motion, and say
   whether Live2D is wanted under its license. Then measure idle use (step 3).
1. Start Franziska and Franziska Studio from their shortcuts and check by hand what a script
   cannot: the two taskbar entries, pinning, and Studio taking focus.
2. Use the packaged build and note what breaks or annoys, especially whether what the journal
   taught the character helps over weeks; watch the character's motion and drag and resize it by hand.
3. Measure idle use once more with the orb shown and moving (`scripts/measure-idle.ps1`).
4. Work down "Open" in [ACCEPTANCE.md](ACCEPTANCE.md): the scenarios that need the owner, a
   restart or a real sleep; the restore branch of S42 is not built.
5. When a milestone finishes, set its status in PLAN.md and copy this handoff to
   `handoffs/archive/` ([record](history/records/2026-12-01-milestone-status-in-plan.md)).

## Blockers and open questions
- None blocking. Open by choice: whether a better model with authored animations should become
  the suggested character; whether to take up a [possible direction](directions/README.md) (a Claude
  engine for demanding actions, an agent that extends the application).

## Relevant files and records
- Plan: [PLAN.md](PLAN.md); finished plans in [plans/archive/](plans/archive/README.md).
- Decisions: [history/INDEX.md](history/INDEX.md).

## Run and verify
Commands are under Commands in [../AGENTS.md](../AGENTS.md); project specifics (data profiles,
testing as a user, the speech and embedding tests, the scripts) are in
[DEVELOPMENT.md](DEVELOPMENT.md), "This project".
How to walk with the other applications and how to set a model for a live check are there too
("Walking with the other applications", "A live model").
Last verification run: 2026-12-22 on `550c764`, `pnpm verify` passed (69 Vitest; 199 Rust tests,
2 ignored; 3 lint warnings in the copied `src/agent-kit`). The commits after it change documents
only.

## Gotchas
- The core's database is one connection behind a mutex that is not re-entrant: read settings
  before taking `core.db()`, never while holding it, and inside a function that holds it call only
  functions that take the connection.
- `tauri dev` rebuilds and restarts the application on every Rust edit: stop it before changing a
  migration, or the new build starts on the old schema.
- A removed memory blocks a similar one from being saved again (0.75 word overlap), also in test
  data: the dev profile holds three removed items (the sea, the dog Brezel, the walnut allergy),
  so a live check that states something similar is refused by design.
- `ort` needs ONNX Runtime 1.24 or newer; the DLL's source is pinned in `embed.rs`. A static
  ONNX Runtime cannot be linked beside the speech library's.
- A VRM 0.x model mirrors bone x and z; set generated rotations through `turn` in
  `src/avatar/vrm/rig.ts`. In a dev build `window.__avatar` in the character window plays a
  gesture (`play`), forces a state, a seat or a carry (`set`, `sit`, `carry`; null gives it back)
  and reports the numbers behind the frame (`state`, `pose`), for checking motion by numbers;
  `window.__carry.lift()` picks the character up as a drag would. The built-in 2D character has
  the same hook with `play`, `set`, `carry`, `state` (the clip, row and column drawn) and `hit`.
- Another application's click-through overlay can lie over the whole screen (one does on this
  machine): `perch.rs` skips such windows, or no edge under it could be sat on.
- The scene registers its callbacks (hit test, seat, gestures) once when the model loads: after a
  hot update of `CharacterWindow.tsx`, reload the character window.
- A shoulder turned up takes the arm with it; `rig.ts` turns the upper arm back by as much. Thighs
  level when seated lift a skirt's spring bones: the seated pose keeps them low on purpose.
- In three.js a group's `renderOrder` applies to all inside it, nested groups included: the orb's
  inner group must share its order or the outlines cover the glow. Call `orb.resize` with the
  view's CSS size.
- A release build for the test profile (`pnpm tauri build --config src-tauri/tauri.test.conf.json
  --no-bundle`) overwrites the personal release executable; run `pnpm app:build` afterwards.
- Vite's watcher sometimes misses a file rewritten by a script followed by Prettier; touch the file
  if a change does not appear in the running dev app. The character window keeps its orb across a
  hot update: reload that window to see a change to `orb.ts`.
- Never create a window from the single-instance callback: it runs on the main thread. A later
  launch asks for Studio through the `shell.open` operation (`shell::open`).
- A new operation prefix must be listed in `capability.rs` (the `ALWAYS` list of its test, or
  `module_of`), or `pnpm verify` fails. A test that removes a memory and then remembers a similar
  one is refused by design (0.75 word overlap).
- A new window label needs a capability file in `src-tauri/capabilities/`, or it cannot receive
  events or call `op`. `main` and `config` share `default.json`.
- A dialog's main button must carry the classes `btn primary` inside its `actions`: Enter in a
  one-line field presses it (`src/design/ui.tsx`, `Dialog`). Do not add a separate Enter handler
  to a field in a dialog, or the action runs twice.
- Identifier scheme: [README.md](README.md). Ids are permanent; N3 and AC4 are retired, and M14
  and C13 are reserved for profiles. R19, which this note once reserved for profiles, is the
  owner's other applications since 2026-12-22. C15 is Workings, C16 Applications, C17 Appearance; C05 is now Models.
- A new application is one row in `applications!` in `ext/apps.rs`; its operations take its name
  as their prefix and are skipped by the module test in `capability.rs` (`apps::owns`).
- An application's tool descriptions in `ext/apps.rs` are what steers the character: both faults
  of the live walk were wording there. `apps_tests.rs` asserts parts of that wording.
- A dev or test build never sees the installed Engram or the personal presets: it uses
  `%APPDATA%\Agentic.dev` and the registrations `<name>.dev`. A model must be chosen there once, or
  every reply fails with "No model is chosen for Chat."
- The library gives tool calls no ids: `agent/host.rs` treats the same change asked for twice in a
  row as one execution and returns the first result.
