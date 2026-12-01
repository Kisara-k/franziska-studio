# I19: a journal entry is deleted on one click, with no confirmation and no undo

- Class: important
- Status: fixed in `223fcc3`: the bin opens "Delete this journal entry?", which says the entry
  cannot be brought back and that what was remembered from it stays. Seen in the dev build; Cancel
  left the entry in place. No undo was added.
- Found: 2026-12-01, `feat/m15-journal-memory` at `daeeb5e`, read in the code and seen on the page
- How often: every time

## Steps to reproduce
1. Reflection, Journal: have an entry.
2. Click the bin icon on the entry.

## Expected
A confirmation that names what is lost, as everywhere else an irreversible deletion asks: Personal
Memory's "Delete source" asks "Delete the journal entry? ... This cannot be undone." for the same
entry, and deleting a habit asks too.

## Actual
The entry is gone at once. `src/main/Personal.tsx` calls `journal.delete` straight from the button,
and the operation is a hard delete. The bin sits next to the pencil that edits the entry.

## Evidence
![The journal list with the edit and delete icons side by side](../screenshots/m15-journal-entry.png)

## Notes
- Verified in the code at the commit above; the click itself was not made on a real entry.
- An entry is the user's own writing and exists nowhere else unless a backup was made, which is why
  this is rated important and not a refinement.
- Since M15, what was learned from the entry stays after this deletion (by decision); only "Delete
  source" removes both.
