---
id: 2026-11-30-operation-registry-and-provider
title: One operation registry behind one command, and an OpenAI-compatible provider
date: 2026-11-30
kind: decision
summary: All surfaces and the agent run named operations from one Rust registry via one command; any OpenAI-compatible endpoint is the provider.
tags: [architecture, agent, provider, operations]
decided-by: agent
---

# One operation registry behind one command, and an OpenAI-compatible provider

## Context
SPEC N10 requires manual controls, the agent, shortcuts and widgets to use the same validated
operations, and N2 requires agent proposals to be gated. The M1 plan proposed typed Tauri commands
with generated TypeScript bindings, the Anthropic Messages API as first provider and Tauri channels
for streaming. The owner then asked for any OpenAI-compatible API to be configurable and supplied a
local endpoint for testing.

## Decision
- One Tauri command, `op(name, input)`, executes a named operation from a registry in the Rust core.
  An operation has a risk class (read, write, confirm), an optional JSON schema that offers it to
  the agent as a tool, and an optional target snapshot that approvals bind to. The tray, key
  combinations, shortcuts and the scheduler call the same registry.
- The provider adapter speaks the OpenAI chat-completions protocol with streaming and tool calls.
  Address and model are settings; the key is in the Windows credential store under a service name
  that includes the data profile.
- Replies stream to the windows as events, and the core keeps the text of a reply in progress.
- TypeScript types for operation results are written by hand next to the hooks that use them.

## Alternatives considered
- One typed Tauri command per operation with generated bindings (tauri-specta or ts-rs): rejected
  for now. It would have given compile-time types across the bridge, but every operation would
  exist twice (command and agent tool) and the generator's support for the installed Tauri version
  was unverified.
- Tauri channels for streaming: rejected because the primary window, the desktop character and
  quick interaction show the same reply, and a view opened mid-reply must be able to join it.
- The Anthropic Messages API as the only provider: superseded by the owner's request.

## Evidence
- Verified: `cargo test` covers the registry, the permission gate, approvals (single use, expiry,
  target changed) and the operation log; live exchanges with tool calls ran against the owner's
  local endpoint with the model `gpt-6-luna`.

## Consequences
- A wrong field name in the frontend is found at run time, not at compile time. Revisit generated
  bindings if that causes defects.
- Adding an operation is one entry in one list, and it is available to every surface at once.
- A provider that does not speak the chat-completions protocol needs a second adapter behind the
  existing `ChatProvider` trait.
