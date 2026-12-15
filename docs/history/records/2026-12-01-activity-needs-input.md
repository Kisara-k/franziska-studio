---
id: 2026-12-01-activity-needs-input
title: Activity is recorded only while there is keyboard or pointer input
date: 2026-12-01
kind: decision
summary: After three minutes without input nothing is recorded, so a window left in front is not activity and cannot lead to a break suggestion.
tags: [activity, automations, windows]
decided-by: agent
related: [2026-12-01-automation-rules, 2026-12-01-two-modules]
commits: [c2ccfd8]
---

# Activity is recorded only while there is keyboard or pointer input

## Context
Activity history sampled the window in front on every scheduler wake-up. A window left open counted
as activity for as long as it stayed there, so the break rule could suggest a pause to nobody
(ISSUES I1), and Activity History showed hours at an application nobody was using.

## Decision
`activity::foreground` returns nothing when the session has had no keyboard or pointer input for
`AWAY_AFTER_SECONDS` (180), read with `GetLastInputInfo`. No sample means no record, and the gap
ends the stretch the break rule measures (it allows gaps of five minutes).

## Alternatives considered
- Leave it and filter in the break rule only: Activity History would still show the false hours.
- A longer limit, such as ten minutes: a break suggestion after 90 minutes would then tolerate long
  absences. Three minutes plus the five-minute gap means about eight minutes away ends a stretch.

## Evidence
- `pnpm verify` passed (151 Rust tests). The test covers the limit and that nothing observed
  records nothing; the idle reading itself was not observed on a machine left idle.
- `GetLastInputInfo` and `LASTINPUTINFO` read in the source of the installed `windows` 0.62.2
  crate (features `Win32_UI_Input_KeyboardAndMouse`, `Win32_System_SystemInformation`).

## Consequences
- Reading or watching something without touching the keyboard or pointer for three minutes is no
  longer recorded as activity. If that proves wrong in use, raise the limit; note it in ISSUES.
