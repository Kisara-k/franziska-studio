---
id: 2026-12-01-wellbeing-kept-journal-memory-next
title: Wellbeing tracker kept as optional input; journal memory chosen over emotion assessment
date: 2026-12-01
kind: decision
summary: Retiring the wellbeing tracker was weighed and rejected; the next help comes from learning the journal and memory, not from mood scores, classifiers or voice tone.
tags: [wellbeing, journal, memory, scope]
decided-by: owner
owner-words: "your build suggestions are great, but the existing mood tracker is also great given that it is not made into like a daily requirement" (2026-12-01)
related: [2026-12-01-modularity-assessed, 2026-12-01-module-switches]
---

# Wellbeing tracker kept as optional input; journal memory chosen over emotion assessment

## Context
The owner questioned why wellbeing is part of the application: the original idea was supportive
feedback from what the user writes and says, not metrics. A survey of the code (base `759cc8b`)
found the tracker is a self-report log (mood, energy, stress on 1 to 5, sleep, a note) and a
"What helped" list, with averages, one low-energy rule and its latest values in the prompt. No
code assesses emotion; the character cannot read the journal, and support in chat is only the
listen, advise or balanced wording (ISSUES I6).

## Decision
- Keep the tracker and its module switch. Every field is optional, nothing asks for a daily
  check-in, and the switch costs about 30 lines across shared machinery.
- Build the help the owner wanted from records that already exist: M15
  ([plan](../../plans/m15-journal-memory.md)).

## Alternatives considered
- Retire the tracker: proposed first, then dropped by the owner, who finds the log useful when it
  is not a daily duty.
- Inferred mood scores or an emotion classifier on journals and messages: rejected, it adds
  abstract numbers that need caveats, while the words already carry what helps.
- Emotion from voice tone: rejected for now. Audio is transcribed locally and only text reaches the
  model; speech emotion recognition is reported to drop sharply on real-world audio.
- A reaction each time an entry is saved: rejected, visible but of little lasting use.
- Removing the switch so the tracker is always present: rejected, it would make Wellbeing a special
  case among modules for little saving.

## Consequences
- ISSUES I7 (chat search can find a check-in typed into an earlier chat while Wellbeing is off) is
  accepted: the switch governs the tracker, not what was said.
- Compliance and distribution questions about emotional support are left until distribution.
