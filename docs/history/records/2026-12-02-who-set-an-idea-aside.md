---
id: 2026-12-02-who-set-an-idea-aside
title: An idea that is not taken records who set it aside, the owner or the assistant
date: 2026-12-02
kind: decision
summary: Rejections by the owner are final and kept apart from ideas the assistant set aside unreviewed, which may be raised again; corrects the wording of the reference comparison.
tags: [process, planning, references, documentation]
decided-by: owner
owner-words: "make the distinction that it was rejected by you and not by me after review" (2026-12-01)
related: [2026-12-02-reference-comparison]
commits: [f3cb748]
---

# An idea that is not taken records who set it aside

## Context
The reference comparison ([record](2026-12-02-reference-comparison.md)) listed twelve ideas under
"Rejected, so they are not proposed again without new evidence". All twelve were set aside by the
assistant while comparing. The owner had reviewed none of them. Read later, that heading would
pass an assistant's judgment off as a decision of the owner's.

## Decision
The owner, 2026-12-02: the two must be told apart when revisiting, so that what the owner
personally rejected is not brought up again, while what the assistant set aside stays open.
- **Decided by the owner**: reviewed by the owner and accepted or rejected, with the owner's
  reason and the date. Final until the owner reopens it. Not proposed again.
- **Set aside by the assistant, not reviewed by the owner**: a judgment made while working. It
  may be raised again at any time and needs no new evidence.
- An idea moves to the first kind only on the owner's own word, never by inference from silence
  or from an instruction about something else.
- A plan that weighs several ideas keeps the two as separate lists
  ([plans/README.md](../../plans/README.md)). The accepted issues in
  [ISSUES.md](../../ISSUES.md) already say, row by row, whether the owner decided.

## Correction of the earlier record
The twelve ideas in the reference comparison are of the second kind: set aside by the assistant,
not reviewed by the owner. Its sentence "so they are not proposed again without new evidence"
does not hold. The M16 plan lists them under that heading now, with an empty table for the
owner's decisions.

## Alternatives considered
- One list with a "decided by" column: easy to skim past; two headings cannot be missed when
  revisiting.
- Moving the owner's rejections to [DEFERRED.md](../../DEFERRED.md): that document is for topics
  set aside for now, not for ideas refused.

## Consequences
- Before proposing an idea, look for it under "Decided by the owner" in the plan it belongs to.
- A history record that reports a rejection says whose it was.
