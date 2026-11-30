# History index

One line per record in `records/`, oldest first. Format and rules: [README.md](README.md).
Read this first, then open only the records you need.

<!-- history-index:start -->
- 2026-11-30 | decision | [Adopt the extended-project template for the documents](records/2026-11-30-adopt-extended-template.md) - Restructure the original product documents into the extended-project template; originals only in Git, VISION and SCENARIOS kept as is. [tags: docs, template]
- 2026-11-30 | decision | [Initial stack: Tauri with Rust core and SQLite](records/2026-11-30-initial-stack.md) - Tauri, React, TypeScript, Vite and Rust for the desktop app; SQLite with versioned migrations for local state. [tags: stack, tauri, sqlite]
- 2026-11-30 | decision | [Local speech in the Rust core with sherpa-onnx](records/2026-11-30-local-speech-in-core.md) - Speech in and out runs locally in the core via sherpa-onnx (Moonshine tiny, Kitten TTS nano) with cpal; models download on request. [tags: voice, stt, tts, dependencies]
- 2026-11-30 | decision | [Modular monolith with in-process events](records/2026-11-30-modular-monolith.md) - One application authority with in-process typed events and one scheduler owner per profile; no broker, microservices or workflow engine. [tags: architecture, scheduler, events]
- 2026-11-30 | decision | [One operation registry behind one command, and an OpenAI-compatible provider](records/2026-11-30-operation-registry-and-provider.md) - All surfaces and the agent run named operations from one Rust registry via one command; any OpenAI-compatible endpoint is the provider. [tags: architecture, agent, provider, operations]
- 2026-11-30 | decision | [Text agent first, voice layered on, Python only if justified](records/2026-11-30-text-agent-first.md) - Text agent first with STT and TTS as optional layers; audio-native models deferred; Python only if its libraries justify it. [tags: agent, voice, python]
- 2026-11-30 | decision | [Rendered character as a VRM model in three.js with generated motion](records/2026-11-30-vrm-character-renderer.md) - The 3D character is a VRM model in three.js with motion generated in code; sample models are downloaded, not shipped. [tags: character, renderer, vrm, assets, licensing]
- 2026-12-01 | decision | [Interface text keeps working hints, legal-style statements go to Diagnostics](records/2026-12-01-interface-text-policy.md) - Pages keep hints that say how things work; subtitles, reassurances and legal-style statements are removed, the latter kept once in the Notes block in Diagnostics. [tags: ui, copy, design]
- 2026-12-01 | decision | [Configuration in its own window, and custom title bars](records/2026-12-01-config-window-and-titlebar.md) - The configuration workspace moves to its own non-modal window; both full windows drop the system title bar for one drawn in the theme. [tags: ui, windows, navigation, tauri]
- 2026-12-01 | decision | [Destinations and sections take one name, not "A & B" pairs](records/2026-12-01-single-word-destination-names.md) - Paired navigation names such as "Tasks & Projects" and "Permissions & Context" become single names chosen from what each page actually holds; ids stay the same. [tags: ui, copy, navigation, design]
<!-- history-index:end -->
