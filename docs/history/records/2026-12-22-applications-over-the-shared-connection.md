---
id: 2026-12-22-applications-over-the-shared-connection
title: Other applications are reached in one adapter with nine fixed operations each
date: 2026-12-22
kind: decision
summary: M21 F1 as built: ext/apps.rs forwards nine operations per application, attaches the owner's stored words and keeps location and switch from the character.
tags: [apps, agent, integration, security, permissions]
decided-by: agent
related: [2026-12-22-other-applications, 2026-12-15-endroll-through-its-cli]
commits: [df16026, b43e6dd, fe8ec52]
---

# Other applications are reached in one adapter with nine fixed operations each

## Context
[The owner's decision](2026-12-22-other-applications.md) says what the character may do with the
owner's other applications (R19). This record holds the choices the agent made while building it
(M21 F1, [plan](../../plans/m21-apps.md)). The shared library `agent-kit` supplies the connection;
its contract is the library's `docs/INTERFACES.md`, section 4.

## Decision
- **One adapter.** `src-tauri/src/ext/apps.rs` is the only code that knows the connection. A row per
  application (`engram` first) builds nine operations, `<app>.describe`, `.read`, `.workflow`,
  `.request`, `.progress`, `.open`, `.settings`, `.history`, `.action`, each forwarding to the
  function of the same name. Reason: the operation registry is static and each tool needs a risk
  class decided here.
- **Risk classes.** `describe`, `read`, `progress` and `open` are reads; the rest are ordinary
  changes. No operation here asks the owner: the other application shows its own approval for
  anything destructive. `progress` with an answer or a cancel follows the permission policy for a
  change, and an answer goes only to a factual question that `progress` has just shown.
- **The owner's words come from the stored conversation.** `user_words` is the owner's last message
  of the turn, read from the database; it is removed from the tools' schemas, so the model cannot
  supply it. A reply nobody asked for carries none.
- **Skipping a review.** `review: "skip"` is passed on only when the model asks for it and the
  owner's message contains one of six phrases ("just add", "add them all", "skip the review", "no
  review", "without review", "don't ask") as whole words and not right after a negation. `"ask"`
  is passed whenever the model sends it.
- **The owner's settings.** The setting `apps` holds a location and a switch per application. An
  application is accessible when a program file (`.exe`) is found, at the owner's location or else
  the registered one, and the switch is not off. No tool, prompt line or tool result exposes
  either, and an error the model sees says only that the application is not available. Access is
  checked on every call, so a switch turned off stops a connection already made.
- **Calls.** A closed application is started with `--background` and given 20 seconds. One call
  may take 60 seconds and is sent once: a connection lost after sending is reported as unknown,
  never repeated. A result over 60,000 characters is cut with a note to page.
- **Profiles.** A dev or test profile looks for `<name>.dev` in its own shared folder.
- **The library is a copy.** `src-tauri/crates/agent-kit` is the released library, unmodified,
  taken through project-sync at the version `.libraries.json` names. The first copy came from a
  working folder and was replaced by the tagged 0.1.0.

## Alternatives considered
- Tools discovered from the application at run time: rejected, as in the owner's record.
- Letting the model pass the owner's words as an argument: rejected, since only the owner's own
  words may skip a review (R19) and the model could then word a skip itself.

## Evidence
- Verified (read in the code at `be4e7de`): the points above, in `ext/apps.rs`.
- Reported (the plan's dispatch record): `pnpm rust:clippy` and `pnpm rust:test` passed with 211
  tests after the library was replaced by 0.1.0. The tests are `ext::apps::tests`, against a
  stand-in application in a temporary shared folder.

## Consequences
Open risks, none accepted by the owner:
- Any program running as this Windows user can read a registration file with its connection token,
  and can write one and so choose which program is started.
- Skip wording is matched anywhere in the owner's message, so pasted text that contains one of the
  phrases counts as the owner's own words.
- Only `progress` answers are guarded: an application action that applies a review could be called
  by the model.
- `request.files` lets the model name any local file.
- `open` is a read here and brings the other application's window to the foreground unasked.
- What the character reads from an application goes to her own model.
