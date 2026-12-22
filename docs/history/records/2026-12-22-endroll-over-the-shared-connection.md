---
id: 2026-12-22-endroll-over-the-shared-connection
title: Endroll and Envoy are offered like Engram, and the Endroll program adapter is removed
date: 2026-12-22
kind: decision
summary: Endroll and Envoy are rows in ext/apps.rs; the M20 endroll-cli adapter, its module and path setting are gone, so one switch decides whether she knows Endroll.
tags: [apps, endroll, integration, modules, agent]
decided-by: agent
supersedes: [2026-12-15-endroll-through-its-cli]
related: [2026-12-22-other-applications, 2026-12-22-applications-over-the-shared-connection]
---

# Endroll and Envoy are offered like Engram, and the Endroll program adapter is removed

## Context
Endroll and Envoy now serve the shared connection. The owner had asked for a switch per
application that the character cannot see or override
([record](2026-12-22-other-applications.md), R19). That record kept Endroll's command-line route
until Endroll served the connection.

## Decision
The agent's choices:
- `endroll` and `envoy` are rows in `ext/apps.rs` beside `engram`, with nothing of their own
  beyond name, title and one line about them.
- `ext/endroll.rs` with its five operations, the Endroll module, the `endroll` setting, the prompt
  line about a running timer and the section in Configuration, Modules are removed. Reason: kept
  beside the connection, the old tools would have offered Endroll while its application switch was
  off, and she would have had two sets of tools for one application.
- R17 no longer names Endroll and AC15 is retired; R19 and AC16 cover it.

## Alternatives considered
- Keeping the old adapter and hiding it behind the application's switch: a special case for one
  application, and two ways to start a timer.
- Keeping only the prompt line about the running timer: the same special case.

## Consequences
- She no longer knows about a running timer without asking Endroll.
- Reading or changing Endroll starts its viewer program in the background when it is closed.
- Open, not accepted by the owner: the new switch starts on when Endroll is found, also where the
  Endroll module had been turned off.
