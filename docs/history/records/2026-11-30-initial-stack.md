---
id: 2026-11-30-initial-stack
title: Initial stack: Tauri with Rust core and SQLite
date: 2026-11-30
kind: decision
summary: Tauri, React, TypeScript, Vite and Rust for the desktop app; SQLite with versioned migrations for local state.
tags: [stack, tauri, sqlite]
decided-by: agent
related: [2026-11-30-modular-monolith]
---

# Initial stack: Tauri with Rust core and SQLite

## Context
A Windows-first, local-first, single-user desktop app with a main window plus several lightweight
surfaces (character, quick interaction, wheel, widgets, tray) that must share one state (SPEC R18, N10).
The choice was made in the original architecture document (commit `ae3cd4b`) as an initial
recommendation, not a measured result.
The owner called those documents a suggestion: "Treat things in the current documentation especially scenarios and vision as a suggestion" (2026-11-30).

## Decision
Tauri with React, TypeScript and Vite for the surfaces and Rust for the native shell and core services.
SQLite with versioned migrations for structured state, the file system for assets and larger approved
artifacts, OS-backed credential storage. WAL only if concurrency and the storage environment justify it.

## Alternatives considered
- A database server (for example PostgreSQL): rejected for now; a local single-user app gains nothing
  from operating a server. Migration stays manageable through versioned migrations, module-local
  queries and stable ids (ARCHITECTURE.md "Changeability").
- Other desktop frameworks: not evaluated in detail; Tauri gives a Windows desktop app with familiar web
  tooling and a Rust core.

## Evidence
- Reported: the original architecture's decision log. No code or measurement exists yet.

## Consequences
- The M1 bootstrap follows the current official Tauri documentation and fixes the layout and commands.
- Revisit SQLite for real network or concurrency needs; revisit Tauri for measured platform constraints.
