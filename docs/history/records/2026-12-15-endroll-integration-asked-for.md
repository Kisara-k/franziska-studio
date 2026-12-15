---
id: 2026-12-15-endroll-integration-asked-for
title: The character works with Endroll, the owner's time tracker
date: 2026-12-15
kind: decision
summary: The owner asked that Endroll work with Franziska Studio; the agent chose that the character reads their time record in Endroll and starts and stops their timer and a countdown; R17 and AC15 now cover it.
tags: [endroll, integration, scope, modules]
decided-by: agent
related: [2026-12-15-endroll-through-its-cli, 2026-12-01-two-modules]
---

# The character works with Endroll, the owner's time tracker

## Context
Endroll (formerly Chronicle) is the owner's own time tracking and timer application, with an agent
command-line program. Until now the specification listed "an integration with an external activity
history source" as out of scope, possible later.

## Decision
On 2026-12-15 the owner asked that Endroll be "a complete, useful time tracking and management
application that works with Franziska Studio"; they did not say what the character should do with
it. The agent chose that the character reads the owner's time record and running timers from
Endroll and, on request, starts and stops the owner's time-entry timer and starts a countdown, by
running Endroll's agent command-line program. Endroll
gets nothing specific to this application; all of the change is here. This application's own focus
timer and activity recorder stay as they are.

The request reached the implementing agent through the session that coordinated the work, not in
the owner's own message; the quoted words are the owner's, from their request in that session.

SPEC.md changed with it: R17 names the Endroll module and what it may do, AC15 is its criterion,
and the out-of-scope line now excludes other external integrations and, within Endroll, its
activity history and the editing or deleting of entries.

Correction (2026-12-15): first recorded as the owner's decision; the owner's words did not make this choice, so it is the agent's.

## Alternatives considered
None were put to the owner. How the link is built is the agent's choice, in
[its own record](2026-12-15-endroll-through-its-cli.md).

## Evidence
- [reported] The owner's request, as given in the work brief of 2026-12-15.

## Consequences
- A third module, Endroll, and one adapter to an external program.
- Reading Endroll's recorded activity or changing its entries needs a new request.
