---
id: 2026-12-01-milestone-status-in-plan
title: Milestone status returns to PLAN.md, with evidence links
date: 2026-12-01
kind: decision
summary: PLAN.md again holds a status per milestone with evidence links; M1 to M7 are "built" since their gates were never recorded one by one.
tags: [docs, plan, process]
decided-by: agent
related: [2026-11-30-adopt-extended-template]
commits: [ca0b242, 152acd8, 080e1c8]
---

# Milestone status returns to PLAN.md, with evidence links

## Context
The extended-project template gives PLAN.md a Status column, and the template adoption record says
the progress ledger "is replaced by the milestone status column, HANDOFF.md and history". Commit
`ca0b242` (the character-first restructure) removed that column with the design phase and
declared PLAN.md "no progress tracking", without a recorded reason; the adoption record kept its
wording. Nothing in DEFERRED.md or history set milestone status aside.

Afterwards the only statement of what was built lived in HANDOFF.md, which is overwritten each
session. The rule to snapshot it into `handoffs/archive/` at milestone boundaries was not followed,
so the per-milestone evidence for M1 to M7 (handoff at `152acd8`) and M11 to M13 (handoff at
`080e1c8`) survived only in git. SCENARIOS.md requires each gate run to be recorded as passed,
failed, blocked or deferred with evidence; for M1 to M7 only live smoke checks were recorded.

## Decision
- PLAN.md's milestone table has a Status column again, changed only at milestone boundaries, each
  entry linking to its evidence. Values: `planned`, `next`, `active`, `built`, `done`, `set aside`.
- `built` means implemented and checked by tests and live smoke checks, with the gate's scenarios
  not recorded one by one. M1 to M7 are `built`; the M9 gate now records those scenarios.
- `done` means the gate ran and its results are recorded: M11 to M13.
- The two missing handoff snapshots were restored from git as
  `handoffs/archive/2026-11-30-m1-to-m7.md` and `handoffs/archive/2026-12-01-m11-to-m13.md`,
  unedited.

## Alternatives considered
- Keep PLAN.md free of status and rely on HANDOFF.md: rejected; it is overwritten, and that is
  how the evidence went missing.
- A separate STATUS.md: rejected; one more document to keep consistent for a table of a dozen
  rows that changes only at milestone boundaries.
- A machine-readable feature list with pass flags (as in Anthropic's long-running agent harness
  guidance, reported): rejected for now; the scenarios already are the checklist, and the gap was
  recording, not format.
- Mark M1 to M7 `done`: rejected; it would claim gate passes that were never recorded.

## Evidence
- Verified: `git show ca0b242` removes the Status column; its message names "status columns" among
  what was removed and gives no reason.
- Verified: `docs/handoffs/archive/` held only its README before this change.
- Verified: `git show 152acd8:docs/HANDOFF.md` lists the live checks for M1 to M7;
  `git show 080e1c8:docs/HANDOFF.md` lists S44 to S47 as verified.

## Consequences
- Finishing or setting aside a milestone updates its PLAN.md row and archives the handoff.
- ARCHITECTURE.md no longer repeats milestone status; it points to PLAN.md.
