---
id: 2026-12-22-other-applications
title: The character works with the owner's other applications and hands work to them
date: 2026-12-22
kind: decision
summary: Franziska reads and uses Engram, Envoy and Endroll through one shared connection and delegates work to each application's own AI; a switch per application.
tags: [apps, agent, integration]
decided-by: owner
owner-words: "Francisca can launch the application if closed, and also show me the settings and change the application settings if I tell her to. But the actual work process should be done by each application." (2026-12-22)
related: [2026-12-15-endroll-integration-asked-for, 2026-12-15-endroll-through-its-cli]
---

# The character works with the owner's other applications and hands work to them

## Context
The specification excluded integrations other than Endroll. While planning AI for Engram, Envoy and
Endroll the owner set how Franziska relates to them. On reading: "anything I can read on the three
applications, Francisca should be able to read" (2026-12-22). On the switch: "Add like a hard toggle
in settings ... that is like a manual setting override thing and not something discoverable by the
agent" (2026-12-22; the dots mark where the owner's sentence about detecting the location is left
out here, not in `owner-words`).

## Decision
R19: full read and use access, work delegated to the application's own AI, the application started
when closed, and a location plus switch per application that the character cannot see or change.
The agent chose: the `agent-kit` connection (MCP on this computer, nine fixed functions), one fixed
set of character tools per application instead of tools discovered at run time, the switch starting
on when the application is found, and Engram as the first application (the owner chose Engram
first: "Making the first app as Engram and not Endroll", 2026-12-22).

## Alternatives considered
- The character's own model doing the work inside the other application's data: rejected by the
  owner's words above.
- Tools discovered from the other application at run time: rejected, the operation registry is
  static and each tool needs a risk class decided here.
- Endroll's existing route (its agent program once per call, M20): kept for now; it moves to the
  shared connection when Endroll gets it.

## Evidence
Reported: plan in `C:\Dev\Agentic\Reports\agent-backbone.md`. Verified 2026-12-22: the library's
connection passed its tests and Claude Code called a tool through it.

## Consequences
SPEC R19, R20, AC16, AC17. What the character reads in another application goes to her own model.
Open risk, not yet told to the owner: any program running as this Windows user can read the
connection token.
