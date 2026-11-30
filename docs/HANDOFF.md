---
updated: 2026-11-30
branch: main
commit: b3a18bd
history: [2026-11-30-adopt-extended-template, 2026-11-30-initial-stack, 2026-11-30-modular-monolith, 2026-11-30-text-agent-first]
plan: docs/PLAN.md
---

# Handoff

Current development state, written so a different person or coding agent can continue without the
previous conversation. Overwrite it at each handoff (git keeps earlier versions). Durable decisions
go to `docs/history/`, not here.

## Goal
Deliver what [SPEC.md](SPEC.md) specifies. Current milestone: M0, the interface design in OpenPencil
(see [PLAN.md](PLAN.md)); M1, the Tauri foundation and first direct slice, follows.

## Constraints
- Requirements and criteria are in [SPEC.md](SPEC.md); design in [ARCHITECTURE.md](ARCHITECTURE.md) and
  [DESIGN.md](DESIGN.md); intent in [VISION.md](VISION.md); acceptance scenarios in
  [SCENARIOS.md](SCENARIOS.md).
## State
- [verified] Documents only; no application code, no build or test commands.
- [verified] The pre-template documents are only in Git, at commit `faa65a9`.
- [verified] SPEC, ARCHITECTURE, PLAN and DESIGN restructured into the template form; VISION and
  SCENARIOS unchanged.
- [reported] Design review findings F1 to F8 and F10 (see
  [reviews/2026-11-30-architecture-critic.md](reviews/2026-11-30-architecture-critic.md)) are open design
  choices for the M1 and M2 plans.

- [verified] The first M0 design pass (OpenPencil .fig, 12 PNG exports, DESIGN.md handoff, two
  history records) is on branch `design/m0-openpencil` (325f393 to d1a4c4a), not merged into `main`.

## Done since last handoff
- Project adopted into the extended-project template and registered in the workspace `PROJECTS.md`.
- Design files are no longer committed (`design/` and `*.fig` are git-ignored); screenshots of the
  running app go in `docs/screenshots/`. History README now says what belongs in a record.

## In progress
- Nothing.

## Working tree
- Branch `main`. Branch `design/m0-openpencil` holds the design commits and is left unchanged; it
  commits .fig and PNG files, so do not merge it as is.

## Next steps
1. Answer the SPEC.md open question about `prompts/01-DESIGN.md` and `prompts/02-BOOTSTRAP.md`.
2. M0 tasks T1 to T5 in PLAN.md (design work in Codex and OpenPencil). Decide what to bring over
   from `design/m0-openpencil`: its DESIGN.md text and history records, without the design files.
3. At M1: bootstrap Tauri per its official docs, decide F1 to F8 with the user in `plans/m1-foundation.md`,
   fill the Commands in AGENTS.md and the README quick start, extend `.gitignore` and the deny list in
   `.claude/settings.json` for real data-profile and secret locations, and review framework integrations
   (Tauri MCP or UI automation).

## Blockers and open questions
- M1 needs the M0 design handoff unless an unstyled shell is explicitly allowed (review F10).

## Relevant files and records
- Plan: [PLAN.md](PLAN.md). Specification: [SPEC.md](SPEC.md). Architecture: [ARCHITECTURE.md](ARCHITECTURE.md). History: [history/INDEX.md](history/INDEX.md).

## Run and verify
Commands are listed under Commands in [../AGENTS.md](../AGENTS.md); they are not repeated here.
Last verification run: 2026-11-30, `init_project.py check` (documents only).

## Gotchas
- Scenario ids S01 to S43 live in SCENARIOS.md; user journeys in SPEC.md use J1 to J6 to avoid a clash.
