---
id: 2026-11-30-adopt-extended-template
title: Adopt the extended-project template for the documents
date: 2026-11-30
kind: decision
summary: Restructure the original product documents into the extended-project template; originals only in Git, VISION and SCENARIOS kept as is.
tags: [docs, template]
decided-by: owner
owner-words: "use the extended project template (if existing docs are overwritten, keeping a copy of them) and adapt the architecture, design, plan and spec to the form of the extended project template" (2026-11-30)
commits: [ae3cd4b]
---

# Adopt the extended-project template for the documents

## Context
The project started as six hand-written documents (vision, requirements, architecture, interface
design, milestone plan, scenarios) with no code, committed unchanged in `ae3cd4b`. The workspace
convention is a template-based project layout with one fact per document.

## Decision
Apply the extended-project template (several components, tests, docs and CI ahead) in adopt mode,
which overwrote nothing, then rewrite SPEC, ARCHITECTURE, PLAN and DESIGN in template form. The
originals are not kept as files; they remain in commit `ae3cd4b`.
- SPEC.md: objective, prioritized journeys J1 to J6, requirements R01 to R18 (wording kept, ids
  unchanged, priority and scenario columns added), cross-cutting behavior as N1 to N10, constraints,
  out of scope, acceptance criteria AC1 to AC12 referring to SCENARIOS.md.
- ARCHITECTURE.md: template sections; decision log moved into history records.
- PLAN.md: milestone table, sequencing rules and gates; the progress ledger is replaced by the
  milestone status column, HANDOFF.md and history.
- DESIGN.md: kept as a project-specific interface brief (the template has none), with ids U1 to U8,
  P01 to P17 and F1 to F9 and requirement links.
VISION.md and SCENARIOS.md stay unchanged as project-specific documents.

## Alternatives considered
- Keep the original documents as they were: rejected by the user's request.
- Fold DESIGN.md into ARCHITECTURE.md: rejected; the interface description serves a different
  purpose than the technical architecture.

## Evidence
- Verified: `init_project.py --adopt` reported "KEEP existing" for SPEC, ARCHITECTURE and PLAN and wrote
  15 new files.
- Verified: originals present in commit `ae3cd4b`.

## Consequences
- References to `REQUIREMENTS.md` in the originals now point to SPEC.md.
- Priority (P1 to P3) is a new, derived attribute: the milestone of first partial delivery.
