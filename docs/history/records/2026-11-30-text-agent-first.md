---
id: 2026-11-30-text-agent-first
title: Text agent first, voice layered on, Python only if justified
date: 2026-11-30
kind: decision
summary: Text agent first with STT and TTS as optional layers; audio-native models deferred; Python only if its libraries justify it.
tags: [agent, voice, python]
decided-by: agent
---

# Text agent first, voice layered on, Python only if justified

## Context
Agentic interaction is a core purpose (SPEC R10), voice and character are optional presentation layers
(R12), and deterministic functions must work without them (N1). From the original requirements and
architecture (commit `ae3cd4b`).
The owner called those documents a suggestion: "Treat things in the current documentation especially scenarios and vision as a suggestion" (2026-11-30).

## Decision
Build a text agent first (M2). Voice is STT to text agent to TTS (M4a), each optional with a text
fallback. Audio-native models are a later extension. Agent orchestration runs in Rust unless a Python
component's libraries offer practical value; if Python is used, its lifecycle, packaging, IPC,
streaming, cancellation, errors and secrets are part of the application, and authoritative data and
permissions stay in the Rust core.

## Alternatives considered
- Audio-native models from the start: deferred; they would tie the agent path to one modality before
  the text path and its safety boundaries are proven.
- Python by default for future flexibility: rejected; it adds packaging and IPC cost without a
  demonstrated need.

## Evidence
- Reported: the original decision log. The 2026-11-30 design review suggested a Rust-only agent loop
  against one OpenAI-compatible HTTP API to keep Python off M2's critical path (not decided).

## Consequences
- Provider calls are isolated behind one adapter per provider, which also enforces disclosure (N3).
- Decide at M2 which provider is targeted and whether a local model counts as external.
