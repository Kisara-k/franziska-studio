# I18: the time of a planned task is cut off in Planner

- Class: important
- Status: fixed in `81bba87`: the field is wider and showed "12:05 AM" whole in the dev build
  ([after](../screenshots/issue-planner-time-fixed.png)); its scroll width equals its width.
- Found: 2026-12-01, dev build on `feat/m15-journal-memory` at `daeeb5e`, dev profile, Windows 11
  with a 12-hour clock, main window about 1475 px wide
- How often: every time a planned task has a time

## Steps to reproduce
1. Tasks: have an open task.
2. Planner, Day: "Plan for today" on the task, then set its time to 09:30.

## Expected
The time field shows the whole time, "09:30 AM".

## Actual
The field shows "09:30 AN": the last letter is cut by the clock icon. The same kind of field in
Configuration, Data ("Only learn between these times") is wide enough and shows "10:00 PM".

## Evidence
![Planner with the clipped time field](../screenshots/issue-planner-time-clipped.png)

## Notes
- Verified by screenshot only. Not checked with a 24-hour clock, where the text is shorter and
  probably fits.
- Guess: the field has a fixed width sized for a 24-hour time.
