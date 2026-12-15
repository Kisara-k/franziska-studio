---
id: 2026-12-15-endroll-through-its-cli
title: Endroll is reached by running its agent program once per call
date: 2026-12-15
kind: decision
summary: The adapter starts endroll-cli for each call with fixed arguments: five trimmed operations, a module on by default, a path setting, a cached prompt line.
tags: [endroll, integration, modules, agent, security]
decided-by: agent
related: [2026-12-15-endroll-integration-asked-for, 2026-12-01-two-modules]
---

# Endroll is reached by running its agent program once per call

## Context
The owner asked for the link to Endroll
([record](2026-12-15-endroll-integration-asked-for.md)). Endroll offers agents one program,
`endroll-cli.exe`, as a one-shot command and as an MCP server (Endroll at `80e6515`). The
architecture here gives the character no shell, touches each external system through one adapter
and treats what an external tool returns as untrusted.

## Decision
The agent's choices, not yet confirmed by the owner:
1. **One process per call**: `endroll-cli.exe --agent franziska call <tool> <json>`, started
   directly with arguments built in code, no console window, a five-second limit. Reason: calls
   are rare, the command is a stable contract, and nothing has to be supervised.
2. **Five operations with trimmed results**, not Endroll's 23 tools: status, report, start and stop
   the user's timer, start a countdown. Whose timer it is and creating projects are not among the
   inputs.
3. **The module is on by default**, and off means the program is never run. Reason: the owner
   asked for the link, and a missing program is said in plain words.
4. **The program's path is a setting** defaulting to Endroll's release build
   (`C:\Dev\Agentic\Apps\endroll\target\release\endroll-cli.exe`); only a file named `endroll-cli`
   is run, and the character cannot change settings.
5. **The line in the prompt** is its own section outside the authoritative state, with Endroll's
   text cut, cleaned and quoted. It is reused for 30 seconds; an older one is read again on a
   worker thread that the reply waits for at most 400 ms.
6. **A countdown asked for again** with the same name and length restarts the existing one, so a
   daily request leaves one countdown in Endroll's list.

## Alternatives considered
- Keeping `endroll-cli mcp` running: a child process to supervise and an MCP client to write, for
  a handful of calls.
- Reading Endroll's database: its schema is not a contract, and writes would bypass Endroll.
- Offering every Endroll tool: more than was asked for, including deleting entries.
- Refreshing the prompt line on the scheduler's tick: a process every 30 seconds for as long as
  the application runs. Reading it inline with the full limit: a hung program would hold every
  reply for five seconds.
- The module off by default, like Activity history: that one is off because observing the user is
  opt-in; here the owner asked for the link.

## Evidence
- [verified] `cargo test endroll`: 16 tests passed, among them the real program on a temporary
  `ENDROLL_HOME` (start with quotes and an ampersand in the description, status, the prompt line,
  an unknown project, stop, report, and a countdown refused because no recorder runs there).
- [verified] `endroll-cli call status` took about 120 ms on this computer.
- [not verified] The choice of these tools by a live model.

## Consequences
- A dev or test build with the module on reaches the owner's real Endroll unless it is started
  with `ENDROLL_HOME` set (noted in DEVELOPMENT.md).
- If Endroll changes a tool's name, arguments or result, only `ext/endroll.rs` changes; the test
  against the real program shows it.
- If Endroll gets an installed location, the default path changes.
