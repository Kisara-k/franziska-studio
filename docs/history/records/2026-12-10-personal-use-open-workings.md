---
id: 2026-12-10-personal-use-open-workings
title: Developed for the owner's own use, with its workings visible
date: 2026-12-10
kind: decision
summary: Until the owner says otherwise the application is personal, so nothing is built for distribution, and its internal workings are shown in the Studio window.
tags: [scope, process, data, ui]
decided-by: owner
owner-words: "Franziska Studio will be developed primarily for my own use, until specified otherwise, rather than as an application intended for general users." (2026-12-10)
supersedes: [2026-12-01-no-compatibility-before-distribution]
---

# Developed for the owner's own use, with its workings visible

## Context
The earlier rule left out backward compatibility until the application is distributed. The owner has
now set the direction more widely: it is developed primarily for their own use.

## Decision
By the owner:
- Assume a local, single-user application until told otherwise. Add nothing for public distribution,
  compliance, backward compatibility or data migration; convert existing local data directly.
- With one user there is less reason to hide the internal workings for simplicity. The Studio window
  gives visibility and direct control (R18); the agent window and everyday interaction stay
  uncluttered.

Existing purpose and functionality stay as they are.

## Consequences
- Read by the assistant: the Studio window is the primary window (titled "Franziska Studio") with
  its configuration window; the agent window is the desktop character. Details are shown beside what
  they explain ([DESIGN.md](../../DESIGN.md)), not in a new destination.
- Diagnostics is no longer limited to what the logs hold.
- Backup, restore and the separation of test data from personal data stay: they protect the owner's
  data.
