# History index

One line per record in `records/`, oldest first. Format and rules: [README.md](README.md).
Read this first, then open only the records you need.

<!-- history-index:start -->
- 2026-11-30 | decision | [Adopt the extended-project template for the documents](records/2026-11-30-adopt-extended-template.md) - Restructure the original product documents into the extended-project template; originals only in Git, VISION and SCENARIOS kept as is. [tags: docs, template]
- 2026-11-30 | decision | [Initial stack: Tauri with Rust core and SQLite](records/2026-11-30-initial-stack.md) - Tauri, React, TypeScript, Vite and Rust for the desktop app; SQLite with versioned migrations for local state. [tags: stack, tauri, sqlite]
- 2026-11-30 | decision | [Modular monolith with in-process events](records/2026-11-30-modular-monolith.md) - One application authority with in-process typed events and one scheduler owner per profile; no broker, microservices or workflow engine. [tags: architecture, scheduler, events]
- 2026-11-30 | decision | [Text agent first, voice layered on, Python only if justified](records/2026-11-30-text-agent-first.md) - Text agent first with STT and TTS as optional layers; audio-native models deferred; Python only if its libraries justify it. [tags: agent, voice, python]
<!-- history-index:end -->
