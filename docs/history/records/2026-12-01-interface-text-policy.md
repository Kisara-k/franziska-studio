---
id: 2026-12-01-interface-text-policy
title: Interface text keeps working hints, legal-style statements go to Diagnostics
date: 2026-12-01
kind: decision
summary: Pages keep hints that say how things work; subtitles, reassurances and legal-style statements are removed, the latter kept once in the Notes block in Diagnostics.
tags: [ui, copy, design]
decided-by: owner
owner-words: "Restore as planned, but with the exception that legal type text should also stay removed / in the obscured location as is now." (2026-11-30)
---

# Interface text keeps working hints, legal-style statements go to Diagnostics

## Context
Pages carried a caveat or explanation under nearly every heading. A first pass (commit "Take the
caveats off the pages", later reworked) removed almost all of them, including hints that were the
only description of a feature and text that DESIGN.md and SPEC.md require.

## Decision
- Kept where it is used: how something works or is added (own characters, `.vrma` overrides),
  what a setting does when off, what a backup holds, how to recover after a restore, what a
  deletion or correction leaves behind inside the application, the memory scope notices (R13) and
  the review caveats with the line between records and interpretation (R08, N8).
- Removed: page subtitles that repeat the heading, reassurances ("everything else keeps working"),
  and hints that repeat the label.
- Legal-style statements (asset licensing, backups and model providers still holding deleted data,
  the medical disclaimer) are not repeated on pages or in confirmations. They stay once in the
  collapsed Notes and limits block at the end of Diagnostics. This is the owner's choice and
  narrows DESIGN.md's "what remains (sources, backups)" for confirmations: backups are covered by
  the Notes block, not by each dialog. The same applies to messages from the core (deletion
  scopes, review caveats), to privacy reassurances ("never the screen", "never in backups") and to
  license text: sample characters show only their credit, and each downloaded model keeps its
  license file on disk.

## Alternatives considered
- All interface text in one strings file: no gain without localization or non-developer copy
  editing; most hints interpolate live values and markup. Text stays inline.

## Evidence
- Verified: `pnpm typecheck`, `pnpm lint`, `pnpm test` passed on the commit that restored the hints.
