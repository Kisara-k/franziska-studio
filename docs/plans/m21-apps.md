---
status: active
milestone: M21
updated: 2026-12-22
---

# M21 and M22: the owner's other applications, and model presets

R19, R20, AC16, AC17. Cross-application design: `C:\Dev\Agentic\Reports\agent-backbone.md`. Shared
code: `C:\Dev\Agentic\Libraries\agent-kit` (contract in its `docs/INTERFACES.md`, sections 2 and 4).

## Context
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
- [ ] F1 Applications - needs: agent-kit connect; owns: `src-tauri/src/ext/apps.rs`, `src-tauri/src/ext/apps_tests.rs`, `src-tauri/crates/agent-kit/**` (copied), `src/config/AppsSection.tsx`; done when: AC16; verify: `pnpm rust:test`, `pnpm verify`
- [ ] F2 Model presets - needs: agent-kit 0.1.0, F1 merged; done when: AC17 and chat, learning and automations resolve their model through presets; the Models page is in Studio; verify: `pnpm verify`
- [ ] F3 Look something up - needs: F2; done when: a separate agent with web search answers a question it alone receives, and every question sent is shown in the conversation
- [ ] F4 Live walk with Engram - needs: F1, Engram M4; done when: Engram AC23 observed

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
