---
id: 2026-12-02-memory-section-and-rule-operations
title: Memory gets its own Configuration section; rules keep a fixed list of operations
date: 2026-12-02
kind: decision
summary: Memory settings move from Data to a new section C14 beside Personality; the five operations a rule may run stay a reviewed list (I26, I4).
tags: [configuration, memory, automations, permissions, ui]
decided-by: agent
related: [2026-12-01-automation-rules, 2026-12-01-journal-memory, 2026-12-01-issue-tickets-tracked]
---

# Memory gets its own Configuration section; rules keep a fixed list of operations

## Context
Two issues were open because they were choices, not faults. The owner asked for them to be settled
by the most sensible practice for this kind of application.

## Decision
- **I26.** The memory settings (new chats update memory, background learning and its hours, the
  search model) are a Configuration section of their own, **Memory (C14)**, in the Character group
  after Personality. Data keeps the profile, backups and restore. The setting keys and their
  operations are unchanged; only where they are shown moved. C13 stays reserved.
- **I4.** `RULE_OPERATIONS` stays a short list in the code. A rule runs with nobody watching, so
  what it may run is the smallest set that is reversible and needs no judgment; each addition is
  reviewed when a rule that needs it is asked for.
- The rest of I28 is fixed in the same change (journal memories dated by their entry in the
  prompt; a rule's remark told the time). What remains of it, whether journal memory helps over
  weeks, is not an issue and lives in the handoff's next steps.

## Alternatives considered
- Rename Data to "Data and memory": keeps two unrelated subjects on one page, and a person looking
  for how the character remembers looks among the character's settings, as the live run did.
- Put the settings on Personal Memory itself: the project separates records (main workspace) from
  configuration; the two pages link to each other instead.
- Let a rule run any operation that is not `Risk::Confirm`: widens unattended action to every
  write in the application for no request anyone has made.

## Evidence
- `pnpm verify` passed (20 Vitest, 151 Rust tests, 2 ignored).
- Dev build: the Memory section, its two groups and the link from Personal Memory were seen
  (`docs/screenshots/config-memory-section.png`); Data no longer shows the settings.
- Live, `gpt-6-luna`: a strategy written on Nov 29 was offered with that day in 2 of 3 replies
  (0 of 3 before); a follow-up remark at 00:50, after a chat that said "Good morning", opened "Hi".

## Consequences
- A link or note that says "Configuration, Data" for a memory setting is out of date; the code and
  DEVELOPMENT.md were updated.
