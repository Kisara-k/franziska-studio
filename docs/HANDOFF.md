---
updated: 2026-11-30
branch: main
commit: 715849b
history: [2026-11-30-initial-stack, 2026-11-30-modular-monolith, 2026-11-30-text-agent-first]
plan: docs/plans/m1-character-core.md
---

# Handoff

Current development state, written so that work can continue from the repository alone. Overwrite it
at each handoff (git keeps earlier versions). Durable decisions go to `docs/history/`, not here.

## Goal
Deliver what [SPEC.md](SPEC.md) specifies. Next: M1, the character core (see [PLAN.md](PLAN.md) and
[plans/m1-character-core.md](plans/m1-character-core.md)).

## Constraints
- Requirements and criteria are in [SPEC.md](SPEC.md); design in [ARCHITECTURE.md](ARCHITECTURE.md) and
  [DESIGN.md](DESIGN.md); intent in [VISION.md](VISION.md); acceptance scenarios in
  [SCENARIOS.md](SCENARIOS.md).
- The character and its interactions are the core and come first (M1 to M4); productivity and the
  other capabilities are extensions from M5.

## State
- [verified] Documents only; no application code, no build or test commands.
- [verified] VISION, SPEC (objective, journeys, priorities), PLAN (milestones M1 to M10) and
  ARCHITECTURE describe a character-first product. The main destination P02 is Character and the
  configuration section C02 is Character Setup.
- [verified] The interface is a main workspace (P01 to P12) and a configuration workspace (C01 to
  C12) in one primary window (SPEC R18, AC13; ARCHITECTURE "Frontend and workspaces").
- [verified] No milestone depends on a design artifact.
- [verified] Data protection, privacy and disclosure control are set aside in
  [DEFERRED.md](DEFERRED.md), outside any milestone; SPEC ids N3 and AC4 went with them, and the
  configuration section C10 is now Permissions & Context.
- [proposed] The M1 plan's decisions and assumptions (first model provider, the temporary
  character visual, close-to-tray) await the owner's confirmation.
- [verified] Toolchain present: rustc 1.100.0 (MSVC), Node 26.13.0, pnpm 12.16.1, VS 2022 C++
  tools, WebView2.
- [reported] The three stack and architecture history records still name the earlier milestone
  numbers (text agent at M2, voice at M4a); PLAN.md is authoritative for sequencing.

## In progress
- Nothing.

## Working tree
- Branch `main`, uncommitted on top of `715849b`: AGENTS.md, README.md, every document under
  `docs/` except the history index and three older records (so including docs/DEVELOPMENT.md,
  docs/README.md, docs/VISION.md, docs/SCENARIOS.md, docs/plans/README.md, docs/reviews/README.md,
  docs/reviews/2026-11-30-architecture-critic.md and
  docs/history/records/2026-11-30-adopt-extended-template.md), plus the new
  `docs/plans/m1-character-core.md` and `docs/DEFERRED.md`.
- The unmerged branch `design/m0-openpencil` predates this structure and commits binary design
  files. Nothing depends on it; do not merge it.

## Next steps
1. Confirm or change the assumptions in [plans/m1-character-core.md](plans/m1-character-core.md).
2. Start at its task T1: bootstrap Tauri 2.13 per the official steps recorded there, then fill the
   Commands in AGENTS.md and the README quick start. Extend the deny list in
   `.claude/settings.json` once real data-profile locations exist.

## Blockers and open questions
- None blocking T1 to T4. T5 needs the choice of first model provider and a test credential.

## Relevant files and records
- Plan: [PLAN.md](PLAN.md), [plans/m1-character-core.md](plans/m1-character-core.md). Specification: [SPEC.md](SPEC.md). Architecture: [ARCHITECTURE.md](ARCHITECTURE.md). Interface: [DESIGN.md](DESIGN.md). History: [history/INDEX.md](history/INDEX.md).

## Run and verify
Commands are listed under Commands in [../AGENTS.md](../AGENTS.md); they are not repeated here.
Last verification run: 2026-11-30, `init_project.py check`, `history.py check`,
`handoff_state.py check` and `instruction_budget.py check` (documents only).

## Gotchas
- Scenario ids S01 to S43 live in SCENARIOS.md; user journeys in SPEC.md use J1 to J7.
- F-ids in the review report are findings (F10 is unused); F1 to F10 in DESIGN.md are interface flows.
