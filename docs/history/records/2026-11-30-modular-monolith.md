---
id: 2026-11-30-modular-monolith
title: Modular monolith with in-process events
date: 2026-11-30
kind: decision
summary: One application authority with in-process typed events and one scheduler owner per profile; no broker, microservices or workflow engine.
tags: [architecture, scheduler, events]
decided-by: agent
related: [2026-11-30-initial-stack]
---

# Modular monolith with in-process events

## Context
Manual controls, agent requests, shortcuts, widgets and automations must act on the same validated
operations and state (SPEC N10), and durable timers and reminders must fire once across restarts
(N5). From the original architecture document (commit `ae3cd4b`).
The owner called those documents a suggestion: "Treat things in the current documentation especially scenarios and vision as a suggestion" (2026-11-30).

## Decision
One application authority as a modular monolith. Ordinary typed domain events published after commit
and targeted UI subscriptions; an in-process dispatcher and normal timers. Exactly one scheduler and
background executor per data profile, across launches and sidecars. A sidecar or separate renderer
process only when a library or a measured need justifies it.

## Alternatives considered
- Microservices: rejected to avoid operational complexity for a single-user local app.
- An external broker, event sourcing or a durable log of every UI event: rejected as unnecessary.
- An external workflow engine: rejected for now; revisit only if the internal scheduler and rule system
  prove insufficient.

## Evidence
- Reported: the original architecture's decision log and event contract.
- Reported: the 2026-11-30 design review (`docs/reviews/2026-11-30-architecture-critic.md`) found the
  layering sound and flagged single-instance versus profile isolation (F4) as a mechanism to settle at M1.

## Consequences
- The single-scheduler-owner mechanism must be chosen and tested in M1 (S42 second launch).
- Complexity is added only when a real failure mode warrants it.
