# Issue tickets

[../ISSUES.md](../ISSUES.md) is the list of issues: one row each, with id, class and status. A file
here exists only for an issue that one row cannot carry, because fixing it later needs the steps or
a screenshot. Why these files are committed and not kept in a local folder:
[record](../history/records/2026-12-01-issue-tickets-tracked.md).

## Writing one
File name: `<id>-<slug>.md`, for example `I17-approval-for-empty-entry.md`. Link it from the row in
ISSUES.md. Describe what was observed; a suspected cause is labelled as a guess.

```markdown
# I00: one line that names the symptom and where

- Class: blocking | important | refinement
- Status: open
- Found: date, build (branch and commit), profile, operating system, model if one was involved
- How often: every time | n of m tries | once

## Steps to reproduce
1. ...

## Expected
## Actual
## Evidence
Screenshot (`../screenshots/issue-<slug>.png`), the text read from the page, or the operation's result.

## Notes
What was checked, what was not, and any guess at the cause, labelled as a guess.
```

When it is fixed, set Status to `fixed in <commit>` and move its row in ISSUES.md to Closed. The
file stays.
