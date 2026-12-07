---
id: 2026-12-07-conventional-commit-history
title: Commit messages rewritten to Conventional Commits; every hash changed
date: 2026-12-07
kind: change
summary: All 104 commits on main, feat/m14-profiles and design/m0-openpencil got Conventional Commits subjects; contents, dates and merges are unchanged, hashes are new.
tags: [git, process, history]
---

# Commit messages rewritten to Conventional Commits

## Context
The owner asked for the existing history to follow Conventional Commits 1.0.0, which is now the
default for new commits, with scopes and with the development timeline kept.

## Decision
Only the subject line of each commit changed, to `type(scope): description` chosen from what the
commit changes. Bodies and trailers are kept byte for byte, except that a hash naming an earlier
commit now names its rewritten form. Trees, parents and merge topology, author and committer
names, emails, dates and time zones are unchanged. Merges read `feat(scope): merge M..`.

Scopes in use: `character`, `memory`, `voice`, `agent`, `persona`, `journal`, `modules`,
`automations`, `profiles`, `planner`, `tasks`, `shortcuts`, `activity`, `personal`, `chat`,
`config`, `ui`, `core`, `devtools` for code; `spec`, `plan`, `architecture`, `design`, `history`,
`issues`, `acceptance`, `handoff`, `dev`, `screenshots` for documents.

Hashes cited in documents were updated in the same pass. `origin/main` still holds the old
history; publishing the new one needs a force push, which the owner has not authorized.

## Alternatives considered
- `git filter-repo`: not installed; native `git filter-branch --msg-filter` changes only messages
  and keeps the committer fields, which an interactive rebase would reset.
- Leaving the old hashes in documents: they would resolve only through the backup.

## Evidence
A script compared each rewritten commit with its original through the paired graph: 104 of 104
with equal tree, author, committer and other headers, parent count and body. Branch tips have no
diff; `git log --graph` shapes match. No commit was signed and there are no tags.

## Consequences
- Recovery: the refs `refs/backup/pre-conventional/*` and a bundle of every ref in
  `Data/Apps/franziska-studio/Outputs/git-backups/` hold the old history.
- A hash in an older note or chat transcript that does not resolve is from before this rewrite;
  look it up in the backup's map of old to new hashes in the same folder.
