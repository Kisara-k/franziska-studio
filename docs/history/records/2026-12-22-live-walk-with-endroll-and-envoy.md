---
id: 2026-12-22-live-walk-with-endroll-and-envoy
title: Live walk with Endroll and Envoy
date: 2026-12-22
kind: finding
summary: With Claude haiku she read, changed, opened and started both applications and left an approval to Envoy; earlier chats still name an application that is switched off.
tags: [apps, agent, endroll, envoy, verification]
related: [2026-12-22-endroll-over-the-shared-connection, 2026-12-22-live-walk-with-engram]
commits: [550c764]
---

# Live walk with Endroll and Envoy

## Context
Dev builds of this application, Endroll (viewer only, a temporary `ENDROLL_HOME`) and Envoy,
Chat on Claude's smallest model, after both became rows in `ext/apps.rs`.

## What happened
All verified:
- Studio, Applications showed Endroll and Envoy found and running with their switches.
- She read the day's time entries, started and stopped a timer on a named project, read Envoy's
  brief, added a feed with a direct action and opened Envoy at its history.
- Asked to remove the feed, she got `needs_approval`, opened the request in Envoy's window, said
  nothing was removed yet, and confirmed the removal after it was approved there.
- With Envoy closed, a question about its sources made her start it with `--background`.
- With Envoy's switch off she had no tool for it. Asked by name, she recalled what an earlier chat
  had read there and once offered help she could not give; asked which applications she can use,
  she named Endroll and said she cannot reach Envoy.

## Follow-up
- The switch stops tools and the prompt line. It does not remove what was read earlier from chats,
  memory or recall. Open, not accepted by the owner.
- A dev build of Endroll takes its profile from `ENDROLL_HOME` alone, so one started without it
  uses the real time record. Reported to the owner; not changed here.
- Not observed: `review_ready`, Endroll's approval, starting a closed Endroll, `request` handed to
  either application's own AI.
