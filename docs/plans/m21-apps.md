---
status: active
milestone: M21
updated: 2026-12-22
---

# M21 and M22: the owner's other applications, and model presets

R19, R20, AC16, AC17. Cross-application design: `C:\Dev\Agentic\Reports\agent-backbone.md`. Shared
code: `C:\Dev\Agentic\Libraries\agent-kit` (contract in its `docs/INTERFACES.md`, sections 2 and 4).

## Context
As found before the work started; F1 and F2 changed the second and third point.
- Tools are static `OpDef`s offered through `tool_definitions_for`; every call passes
  `run_tool_call` (schema, gate, approval, log). `ext/endroll.rs` is the pattern for an adapter.
- One global provider setting serves chat, learning and automations; there is no web lookup.
- `tokio` has no `process` or `net` feature yet; `settings.set` is not a tool.

## Settled decisions
- `ext/apps.rs` is the one place that knows the connection. Per application (first `engram`) it
  registers fixed operations `<app>.read`, `.workflow`, `.request`, `.progress`, `.open`,
  `.settings`, `.history`, `.action`, `.describe`, each forwarding to the same-named function.
- Risk classes here: `describe`, `read`, `progress` without an answer, `open`: read. Everything else
  is an ordinary change (done, undoable in the other application). Nothing here asks the owner:
  destructive approvals are shown by the other application itself.
- `user_words` is filled by this program from the owner's last message of the turn, never from the
  model's arguments. `review: "skip"` is passed only when the model asks for it AND the owner's own
  message contains skip wording; otherwise it is dropped.
- Settings keys `apps.<name>.location` (null means the registered location) and
  `apps.<name>.enabled`. Neither is reachable from any tool, the prompt or a tool result; errors
  the model sees never say "turned off", only that the application is not available.
- The dev and test profiles talk to `<name>.dev` registrations in their own shared folder.

## Tasks
- [x] F1 Applications - needs: agent-kit connect; owns: `src-tauri/src/ext/apps.rs`, `src-tauri/src/ext/apps_tests.rs`, `src-tauri/crates/agent-kit/**` (copied), `src/config/AppsSection.tsx`; done when: AC16; verify: `pnpm rust:test`, `pnpm verify`
- [x] F2 Model presets - needs: agent-kit 0.1.0, F1 merged; done when: AC17 and chat, learning and automations resolve their model through presets; the Models page is in Studio; verify: `pnpm verify`
- [ ] F3 Look something up - needs: F2; done when: a separate agent with web search answers a question it alone receives, and every question sent is shown in the conversation
- [x] F4 Live walk with Engram - needs: F1, Engram M4; done when: Engram AC23 observed (walked on 2026-12-22, see Dispatches; that she started a closed Engram during the walk is not in the record of it, only in the tests)

## Open questions and risks
- With the Claude provider, the conversation needs the character's tools served to Claude Code
  (the library does this). Earlier record: Claude for conversation was rejected by the owner
  (`directions/claude-engine.md`); presets now let the owner choose it. Not reconfirmed.
- Changes to the character's own memory, plans and to-dos are not yet in a history with undo
  (the shared journal); planned after M22.

## Dispatches
- Dispatch 1 (2026-12-22): F1, base `f1b13e4`, branch `worktree-agent-a78f370c121c72793`, merged
  fast-forward as `b43e6dd`. Afterwards the library copy was replaced by `agent-kit` 0.1.0 through
  project-sync (the worker had copied a working folder); `pnpm rust:clippy` and `pnpm rust:test`
  passed (211 tests).
- Open risks from F1, not accepted by the owner: skip wording can misfire; only `progress` answers
  are guarded, so an application action that applies a review could be called by the model;
  `request.files` lets the model name any local file; any program running as this Windows user can
  write a registration and so choose which program is started.
- Dispatch 2 (2026-12-22): F2, base `fe8ec52`, branch `worktree-agent-a71d9360ac1aecbe6`, merged
  fast-forward as `4fe45d6`. Afterwards the coordinator took `agent-kit` 0.1.2 and changed the
  remaining "Open AI Providers" texts to "Open Models". `pnpm verify` passed on main (214 Rust
  tests, 69 UI tests). Live on Claude with the smallest model: first setup, Try it, a reply that
  used a tool. Not run live: OpenRouter, Ollama, Stop and an approval on a live model.
- F4 (2026-12-22): live walk on main, not a worker dispatch. Dev builds of Franziska and Engram,
  Chat on Claude's smallest model, driven with `scripts/say.mjs` and `scripts/devtools.mjs`.
  Observed: she reads notes; uses a direct action when one fits and hands everything else to
  Engram's own AI with `request`, then `progress`; tells the owner when a review waits and can
  open it; an approval is answered only in Engram's window (her attempt is refused and she opens
  the request there); with Engram's own switch off she has no tools for it and Studio shows it as
  not found. Two faults in the tool wording were fixed during the walk, `c70f19d` and `be4e7de`
  ([record](../history/records/2026-12-22-live-walk-with-engram.md)). No `pnpm verify` run is
  recorded after these two commits.

## Verification
- AC16: the `ext::apps` tests (`src-tauri/src/ext/apps_tests.rs`), on a stand-in application in a
  temporary shared folder. Reported passed in dispatches 1 and 2. Live: the walk above.
- AC17: the tests in `src-tauri/src/agent/models.rs`. Reported passed in dispatch 2. Live: first
  setup, "Try it" and a reply with a tool, on Claude.
- Not tested: OpenRouter and Ollama; a real key in Credential Manager; Stop and an approval on a
  live model inside Franziska; a file path handed over instead of pasted text; the release
  executables driven end to end.

## What remains
- F3, looking something up.
- A `pnpm verify` run on the current `main`, and `pnpm app:build` with the two shortcuts refreshed.
- The checks listed as not tested.
- The owner's word on the open risks: those from F1 above, and from the walk: what she reads from
  an application goes to her own model; skip wording is matched in the whole message, pasted text
  included; she tends to send `review: "ask"` unasked and to explain it wrongly; with memory on she
  learns from chats held for testing; `open` takes the foreground. None is accepted by the owner.
- Done 2026-12-22: Envoy and Endroll are rows in `ext/apps.rs`
  ([record](../history/records/2026-12-22-endroll-over-the-shared-connection.md)).
