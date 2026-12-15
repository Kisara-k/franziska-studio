---
id: 2026-12-01-issue-tickets-tracked
title: Issues that need more than a line get a tracked ticket file; no untracked tickets folder
date: 2026-12-01
kind: decision
summary: ISSUES.md stays the list; an issue needing steps or a screenshot gets docs/issues/<id>-<slug>.md, committed, with screenshots in docs/screenshots.
tags: [process, issues, documentation]
decided-by: agent
related: [2026-12-01-milestone-status-in-plan]
---

# Issues that need more than a line get a tracked ticket file; no untracked tickets folder

## Context
[ISSUES.md](../../ISSUES.md) holds one line per observation. Some issues found in the M15 run need
steps to reproduce and a screenshot to be fixable later. The owner suggested an untracked local
folder for tickets, to be overridden by best practice where they differ.

## Decision
- ISSUES.md stays the one list and the place for id, class and status.
- An issue that one line cannot carry gets `docs/issues/<id>-<slug>.md`, **committed**, with the
  fields bug-reporting guidance agrees on: what was observed, steps to reproduce, expected and
  actual result, how often, the build and environment, and evidence. Its row links to it.
- Screenshots go to `docs/screenshots/issue-<slug>.png`, committed, as the project rule for
  application screenshots already says. They show test data only.
- Class stays the three of ISSUES.md. A ticket also states frequency and whether the problem
  recurs, the factors usability severity is made of, since class alone hides them.
- One evaluator (an agent) rated these; treat the class as a first estimate until the owner has
  used the build.

## Alternatives considered
- **An untracked local tickets folder.** Rejected: with no external tracker, the files would be the
  only record and would exist on one machine, unversioned. The plain-text trackers looked at
  (tisket, git-issue, issue.md) all keep issue files in the repository so that they travel with
  the code and its history; an ignored folder is used where an external tracker is the record and
  the files are a mirror. It would also split screenshots from the rule that puts them in
  `docs/screenshots/`.
- **GitHub Issues.** Not chosen now: it publishes to a remote, which needs the owner each time, and
  `main` and `origin/main` have diverged (I5). It can replace this later; the fields map one to one.
- **A ticket file for every issue.** Rejected: most are one observation; a file each is ceremony.

## Evidence
Reported by the sources, not tested here: reports need numbered steps, expected and actual results,
environment and build, and evidence such as annotated screenshots; severity (impact) is separate
from priority (urgency); usability severity combines frequency, impact and persistence, and one
evaluator's rating is unreliable (Nielsen Norman Group).

- https://www.nngroup.com/articles/how-to-rate-the-severity-of-usability-problems/
- https://marker.io/blog/write-bug-report/
- https://www.techtarget.com/searchsoftwarequality/tip/What-details-to-include-on-a-software-defect-report
- https://github.com/cjohnhanson/tisket , https://steviee.github.io/git-issues/ , https://jeromeetienne.github.io/issue.md/
- https://dev.to/saxmanjes/managing-jira-issues-in-markdown-why-i-keep-my-backlog-in-the-repo-4gdk

## Consequences
- Screenshots add binary files to the repository; keep one per issue and state.
- A fixed issue keeps its ticket; its row moves to Closed with the commit.
