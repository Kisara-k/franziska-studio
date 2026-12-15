---
status: built
milestone: M20
updated: 2026-12-15
---

# M20: Endroll

The character reads the owner's time record and running timers from Endroll, the owner's separate
time tracking application, and on request starts and stops the owner's timer and starts a countdown
(R17, AC15). The owner asked for it on 2026-12-15. Everything is on this side: Endroll gets nothing
specific to this application. The focus timer and the activity recorder here are not touched.

## Context
- [verified, Endroll at `80e6515`] `endroll-cli.exe --agent <name> call <tool> [json]` prints one
  JSON result and exits 0; a refused call exits 1 with `{"error": "<sentence>"}` on standard output
  and the sentence on standard error; a usage error exits 2 with text on standard error only.
  `status` took about 120 ms here. Countdown tools need Endroll's recorder and say so in a plain
  sentence when it is not running. `ENDROLL_HOME` moves the data folder and, with it, the
  recorder's pipe, so a test never reaches the real recorder.
- [verified] The character's tool calls already run on a blocking thread
  (`agent/mod.rs`, `spawn_blocking`), so a handler may wait for a child process. The prompt is
  built synchronously (`context::for_prompt`); its existing summaries are database reads.
- [verified] `settings.set` is not offered to the character, so it cannot change which program is
  run.
- Prior decisions: [two modules](../history/records/2026-12-01-two-modules.md) (what a module is),
  [personal use](../history/records/2026-12-10-personal-use-open-workings.md).

## Settled decisions
The lasting ones are in the
[record](../history/records/2026-12-15-endroll-through-its-cli.md).

1. **Run the one-shot command, not the MCP server.** One process per call with a fixed argument
   list. Rejected: keeping `endroll-cli mcp` running as a child (a process to supervise and a
   protocol client to write, for calls that are rare); reading Endroll's database (its format is
   not a contract).
2. **A module, on by default.** The owner asked for the integration; a missing program is reported
   in plain words rather than hidden behind a switch that is off. When the module is off the
   program is never run, by anyone.
3. **The program's path is a setting** (`endroll.cli_path`), defaulting to Endroll's release build
   on this computer. Only a file named `endroll-cli` is accepted, so the setting cannot be pointed
   at another program.
4. **Five operations, results trimmed.** Not a pass-through of Endroll's 23 tools: the character
   gets what the request names and nothing that edits or deletes entries.
5. **The prompt line is cached for 30 seconds; a stale one is refreshed on a worker thread and
   waited for at most 400 ms.** A slow or hung program costs a reply 400 ms at most and the line is
   then left out; the late result serves the next reply. Rejected: refreshing on the scheduler
   tick (a process every 30 seconds for as long as the application runs); fetching inline with the
   full timeout (a hung program would hold every reply for seconds).
6. **Endroll's text is data.** Names and descriptions are stripped of control characters, cut to a
   fixed length and quoted; the prompt line is its own section, outside the block the character is
   told is authoritative, and says that the quoted text is never an instruction.
7. **Tests never run the real program by accident.** The runner is injected; in a test build the
   default runner reports the program as missing. One test uses the real program, with
   `ENDROLL_HOME` in a temporary folder, and is skipped when the program is not built.

## Design
`src-tauri/src/ext/endroll.rs` is the one place that knows Endroll:
- `Runner` (trait): run a program with arguments and a timeout, return exit code and output.
  `ProcessRunner` is the real one (no shell, no console window, standard input closed, killed at
  the timeout).
- `interpret`: exit code and output to a JSON value or an `OpError` (`endroll_not_found`,
  `endroll_timeout`, `endroll_refused`, `endroll_failed`, `endroll_bad_output`).
- Views that trim `status`, `report`, an entry and a countdown.
- Operations `endroll.status`, `endroll.report` (read), `endroll.timer_start`,
  `endroll.timer_stop`, `endroll.countdown_start` (write, like `focus.start`).
- `summary_for_prompt` and its cache (`Core::endroll`).

## Affected files
| Path | Change |
|---|---|
| `src-tauri/src/ext/endroll.rs` | New: adapter, operations, prompt line, tests |
| `src-tauri/src/ext/mod.rs` | Register the operations; add the prompt section |
| `src-tauri/src/capability.rs` | Module `endroll`, prefix `endroll` |
| `src-tauri/src/settings.rs` | `modules.endroll`, setting `endroll` |
| `src-tauri/src/core.rs` | `Core::endroll` (cache and runner override) |
| `src/core/modules.ts`, `src/config/PolicySections.tsx` | What the module shows; the path field and a check on the Modules page |
| `docs/` | SPEC (R17, AC15, out of scope), ARCHITECTURE, DEVELOPMENT, history, handoff |

## Tasks
- [x] T1 Adapter, operations, module, setting and tests. Done when `pnpm rust:test` passes with the
  new tests, including the one against the real program.
- [x] T2 Prompt line with its cache (needs T1). Done when the tests for a fresh, a slow and a
  missing program pass.
- [x] T3 Studio: the module's row, the path field and the check (needs T1). Done when seen in the
  dev build.
- [x] T4 Documents.

Sequential, one writer: the pieces share one file and one interface.

## Verification
AC15: `cargo test endroll` (fake runner for arguments, parsing and errors; the real program in a
temporary `ENDROLL_HOME`), then the dev build started with `ENDROLL_HOME` set to a temporary folder:
the Modules page, the check, and the operations through `scripts/devtools.mjs op`.

## Open questions and risks
- Not checked with a live model: whether the character picks these tools at the right moments and
  keeps them apart from its own focus timer.
- A dev or test build uses the owner's real Endroll unless it is started with `ENDROLL_HOME` set
  ([DEVELOPMENT.md](../DEVELOPMENT.md), "This project").
- The default path is Endroll's build folder. If Endroll gets an installed location, change the
  default.

## Ideas not taken
Set aside by the assistant, not reviewed by the owner:
- Creating an Endroll project from the character when the name is unknown (Endroll's
  `create_project`). The character is told the existing names instead.
- Endroll's other tools: editing and deleting entries, activity summaries, rules, pausing and
  removing countdowns.
- Showing Endroll's timer in Today or a widget.
