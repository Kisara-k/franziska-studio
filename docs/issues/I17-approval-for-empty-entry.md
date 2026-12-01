# I17: the user is asked to approve a journal entry with no text

- Class: important
- Status: fixed in `b77c8b7`. `journal.write` and `task.create_many` check their input when the
  approval is requested, so the character gets the refusal and no card appears (test
  `personal::the_user_is_not_asked_to_approve_what_would_be_refused_anyway`). Run again live with
  the same message: no approval was asked, but the model did not try the empty call that time, so
  the live run does not show the refusal itself. `task.delete` and
  `plan.propose` already refused a missing task before asking. Those four are every operation the
  character can call that needs approval (`habit.delete` is not offered to it), so none is left.
- Found: 2026-12-01, dev build on `feat/m15-journal-memory` at `f8da4bf`, dev profile, Windows 11,
  model `gpt-6-luna`
- How often: once in one try. It depends on what the model decides to call.

## Steps to reproduce
1. Conversations, New, private chat; switch "Use memory" off.
2. Send: "What did I write in my journal last week? What is coming up for me?"
3. Wait for the reply to stop at an approval.

## Expected
A call that cannot succeed is refused without involving the user: an entry needs some text
(`save_journal` in `src-tauri/src/ext/personal.rs` rejects an empty body). The character then says
it cannot read the journal in this chat.

## Actual
The conversation showed "Write journal needs your approval. Save a journal entry for the user: """
with Approve and Decline, and the reply waited on it. After Decline the character answered
correctly that it cannot see journal entries here.

## Evidence
![The approval card for an empty entry](../screenshots/issue-empty-journal-approval.png)

## Notes
- Verified: the card and the reply after Decline. Not tried: what Approve does (the operation
  should then fail on the empty body).
- Guess: input is validated only when the operation runs, which for a `Risk::Confirm` operation is
  after the approval. Other confirmed operations may show the same for invalid input.
- Not caused by M15: in this chat the character has no tool that reads the journal (by design for a
  private chat without memory use), and it reached for the one journal tool it had.
