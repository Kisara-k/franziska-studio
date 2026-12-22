---
id: 2026-12-22-models-through-the-shared-library
title: Models come from the shared library, a preset per task; the provider adapter is removed
date: 2026-12-22
kind: decision
summary: M22 as built: chat and learning are two agent-kit tasks on presets the owner chooses; the single provider setting, its key and the adapter are removed.
tags: [models, agent, provider, architecture, security]
decided-by: agent
related: [2026-11-30-operation-registry-and-provider, 2026-12-22-other-applications]
commits: [fe8ec52, c3accc4, 4fe45d6, b39729b]
---

# Models come from the shared library, a preset per task; the provider adapter is removed

## Context
Until now one setting named an OpenAI-compatible address and a model for everything
([2026-11-30-operation-registry-and-provider](2026-11-30-operation-registry-and-provider.md)), with
its key in this application's own credential service. R20 and AC17 (in SPEC.md since `f1b13e4`)
require presets shared with the owner's other applications and a preset per task. No words of the
owner about how to build it are on record here, so the choices below are the agent's.

## Decision
- `src-tauri/src/agent/model.rs` is the one boundary to a model and names no provider. It
  registers two tasks with the shared library `agent-kit`: `franziska.chat` (replies, prompted
  replies, rules that speak, the persona preview; starts on the preset Standard) and
  `franziska.remember` (background learning; starts on Quick).
- The library runs the tool loop, for Claude inside the Claude Code program. Tool execution stays
  here: `agent/host.rs` is the tool host the library calls back into, and every call still passes
  `run_tool_call` (schema check, gate, approval, operation log). Reason: one execution path
  whichever provider asked.
- The old path is removed, not kept beside the new one: the setting `provider`,
  `agent/provider.rs`, `secrets.rs` and this application's own credential service. Reason: the
  application is for personal use and builds no compatibility
  ([2026-12-01-no-compatibility-before-distribution](2026-12-01-no-compatibility-before-distribution.md)).
- A task whose preset has no model fails with the reason; nothing falls back to another preset.
- Studio's Models section is the library's own page, on the single operation `models.ui`, which
  is not offered to the character.
- Dev and test builds set the shared folder to `%APPDATA%\Agentic.dev`, so they never write the
  personal presets. Keys are under the library's one Credential Manager service and are therefore
  the same for every build.

## Alternatives considered
- Keeping the OpenAI-compatible adapter beside the library: not kept, for the reason given above.
  No other alternative is recorded in the plan or the commits.

## Evidence
- Reported (commit `c3accc4` and the plan's dispatch record): `pnpm verify` passed on main after
  `b39729b` (214 Rust tests and 3 launcher tests, 2 ignored; 69 UI tests). The AC17 tests are in
  `src-tauri/src/agent/models.rs`.
- Reported (the plan's dispatch record): live on Claude with the smallest model: first setup, "Try
  it", and a reply that used a tool.
- Not run: OpenRouter, Ollama, a real key in Credential Manager, Stop and an approval on a live
  model.

## Consequences
- This replaces the provider part of D5 (ARCHITECTURE.md, now D15).
- Earlier live results in ACCEPTANCE.md were observed through the removed adapter.
- An earlier direction note says the owner rejected Claude for conversation
  ([directions/claude-engine.md](../../directions/claude-engine.md)); presets now let the owner
  choose it for any task. Not reconfirmed with the owner.
- The library calls give no call ids; `agent/host.rs` treats the same change asked for again with
  no other change in between as the same execution.
