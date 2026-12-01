# Milestone plans

[../PLAN.md](../PLAN.md) holds the milestones, their sequencing and their gates. When a milestone
needs more than that (real design choices, parallel work, several sessions), give it its own plan here
as `<milestone-id>-<slug>.md` (for example `m2-sync.md`).

## What a milestone plan contains

Implementation only. Requirements and acceptance criteria stay in [../SPEC.md](../SPEC.md); refer to
their ids. Drop sections that do not apply; keep it proportionate.

- **Context**: facts found when inspecting the code, dependencies and prior decisions (history ids).
- **Settled decisions**: each with its reason and the rejected alternative; lasting ones also get a
  history record.
- **Design**: component responsibilities, dependency boundaries and shared interfaces for this
  milestone, consistent with [../ARCHITECTURE.md](../ARCHITECTURE.md). Update the architecture when
  the milestone changes it.
- **Affected files**: path, change, reason.
- **Tasks**: one line each with an id, what it depends on (`needs`), whether it can run in parallel
  (`[P]`) and which paths it owns (`owns`), when it is done and how that is verified.
- **Parallelism and ownership**: only if used; owned paths are disjoint and shared interfaces frozen
  first.
- **Integration order and checkpoints**: the order pieces are combined and where the repository must
  be green.
- **Verification**: how each covered acceptance criterion is checked.
- **Open questions and risks.**
- **Ideas not taken**, when a plan weighs several: two separate lists. "Decided by the owner"
  (reviewed and rejected by the owner, with reason and date; not proposed again) and "Set aside
  by the assistant, not reviewed by the owner" (may be raised again at any time). An idea moves
  to the first list only on the owner's own word.

Frontmatter: `status` (`proposed`, `active`, `done`, `abandoned`), `milestone`, `updated`.

## Lifecycle

1. Active plans live in this folder. Update tasks and status as work is verified.
2. When every covered acceptance criterion is verified, set `status: done` and move the file to
   [archive/](archive/README.md) with `git mv`.
3. A plan that is dropped is moved to the archive with `status: abandoned` and a one-line reason.
   Archived plans are historical: do not edit them, write a new plan instead.
