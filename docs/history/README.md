# Development history

An append-only, dated record of the decisions, changes, incidents and findings that shaped this
project. It is plain Markdown and needs no tooling: any person or coding agent can read, search and
extend it by following the rules below. The code is the source of truth for what the system does
now; this history explains why it is that way and what was tried before.

## Layout

```text
history/
  README.md      this file: the format rules
  INDEX.md       one line per record, oldest first
  records/
    YYYY-MM-DD-short-slug.md    one record per file
```

## How to use it

- **Before changing design, dependencies, conventions or anything that looks deliberate**: read
  `INDEX.md`, pick the records whose title, summary or tags match, and open only those.
- **After making a significant decision or learning something durable**: add a record in the same
  change as the work.
- **If a record contradicts the code**: trust the code after checking, then add a new record that
  explains the change. Do not rewrite the old one.

## Record format

File name: `YYYY-MM-DD-slug.md`. The date is when the record was written; the slug is a short
lowercase topic (letters, digits, hyphens). One event per file; if two events happen on the same day,
use two files with different slugs. The file name without `.md` is the record's **id** and must
be unique.

```markdown
---
id: 2026-11-17-flat-records
title: Keep records in one flat directory
date: 2026-11-17
kind: decision
summary: One line, 160 characters or fewer, written so a reader can decide whether to open the record.
tags: [history, format]
supersedes: [2026-10-02-monthly-folders]
related: [2026-10-20-index-format]
commits: [3f9c2ab]
---

# Keep records in one flat directory

## Context
## Decision
## Alternatives considered
## Evidence
## Consequences
```

Fields (all required except `supersedes`, `related` and `commits`; frontmatter is simple `key: value` lines,
with lists written inline as `[a, b]`):

| Field | Meaning |
|---|---|
| `id` | Same as the file name without `.md`. |
| `title` | Human-readable name. |
| `date` | `YYYY-MM-DD`; equals the date in the file name. |
| `kind` | `decision`, `change`, `incident`, `finding` or `milestone`. |
| `summary` | The line shown in the index. |
| `tags` | Lowercase kebab-case topics for filtering; may be `[]`. |
| `supersedes` | Ids of earlier records that this one replaces. Optional. |
| `related` | Ids of other records worth reading alongside. Optional. |
| `commits` | Git commits the record is about: the revision studied, the change made, a commit that failed. Hex hashes, 7 to 40 characters. Optional. |

Keep records short: more than a commit message, less than a design document. State the reason, not
only the outcome, and name the alternatives that were rejected.

**What to write.** Decisions: context, the decision, alternatives considered with why each was
rejected, evidence, consequences. Findings, incidents and changes: context, what happened,
attempts and outcomes (including fixes that failed), evidence, follow-up. Evidence is the commands
run and their actual results, and the source revisions relied on, each claim marked verified
(observed) or reported (read, not confirmed).

**Git references.** Cite commits in `commits` or by hash in the text. A record is committed with the
work it describes, so it cannot name the commit that contains it; find that with
`git log -- <record path>`. Prefer the base revision, the commit under study, or earlier attempts.
A hash that git no longer has (rebase, squash) is a warning, not an error.

**This is not a changelog.** Do not log routine edits or task progress: `git log` records changes and
`docs/HANDOFF.md` records current state. Write a record when a decision, failure or finding would
otherwise be lost.

## Rules that preserve the history

1. **Records are append-only.** Never delete a record and never rewrite its substance. Typo and
   broken-link fixes are fine.
2. **Change a decision by superseding it.** Write a new record with `supersedes: [old-id]`. The old
   record stays exactly as it was; whether it is superseded is derived from the newer record's
   `supersedes` field, so the old file never needs editing. A superseded decision remains useful: it
   shows what was tried and why it was dropped.
3. **Corrections of fact** go in a new record (kind `finding` or `change`) with the old id in
   `related`, unless it is a trivial typo.
4. **No other partitioning.** Records stay in one directory regardless of how many there are. The
   index is the entry point, not directory structure.
5. **Do not put secrets, credentials or personal data in records.**

## Index format

`INDEX.md` holds one line per record between the two marker comments, oldest first (new lines go at
the end):

```text
- 2026-11-17 | decision | [Keep records in one flat directory](records/2026-11-17-flat-records.md) - summary text [tags: history, format]
```

Fields: date, kind, title linked to the record, a hyphen, the summary, then optional `[tags: ...]`.
Everything outside the markers is ordinary prose and may be edited freely. If concurrent branches
add lines, keep all of them, order by date then id, and drop exact duplicates.

## Consistency checks

If you add or edit records by hand, confirm by reading that: every record has an index line and every
index line has a record; ids are unique and match file names; `supersedes` and `related` name ids that
exist; a record only supersedes an older (or same-day) one.

Optional tooling: a helper script may exist outside this repository to automate these checks,
rebuild the index and search records. Nothing here requires it; the rules above are complete.
