---
id: 2026-12-01-modularity-assessed
title: Modularity assessed; two leaks fixed, the restructuring left out
date: 2026-12-01
kind: decision
summary: A switched-off module's records still reached the prompt and the review; both are fixed and tested. Per-extension descriptors, file splits and a renderer-neutral contract were weighed and not built.
tags: [modules, architecture, wellbeing, renderer, scope]
decided-by: agent
related: [2026-12-01-module-switches, 2026-11-30-modular-monolith, 2026-11-30-vrm-character-renderer]
---

# Modularity assessed; two leaks fixed, the restructuring left out

## Context
The owner asked how far parts can change alone: the character's motion and interactions, the orb,
the model itself (an SVG or Live2D character), and switching off a component such as wellbeing. A
survey of the code found the boundaries mostly sound and two real faults.
The owner left the extent open: "Only implement it if it provides a meaningful advantage of isolation and development ease without sacrificing performance." (2026-12-01)

## Findings
- Verified: with Wellbeing off and Habits on, the latest check-in (mood, energy, stress, sleep) was
  still put into the character's context. Both modules shared one summary gated on either switch.
- Verified: `review.summary`, which the character can call as a tool, returned check-ins, outcomes,
  habits, tasks, focus and journal counts whatever was off, and the Reviews page drew them all.
- Verified: Reflection (P07) showed its Wellbeing subviews whenever Journal kept the page visible.
- Verified: nothing outside `src/avatar/` touches bones, clips or the scene; the core and the agent
  know only the presentation state (mode and expression). The orb reads the model's bounding box,
  not its skeleton.
- Reported (survey, not re-read line by line): `CharacterWindow.tsx` keys click-through on
  `pack.kind === "model"` and assumes the 3D renderer's coordinates; pack scanning in
  `character.rs` accepts VRM only.

## Decision
- Fix the leaks at the point of use. Each module contributes its own context line under its own
  switch; a review leaves out the section of a module that is off; Reflection shows a subview only
  while its module is on.
- Guard the one stringly-typed gate with a test instead of replacing it: every operation's name
  prefix is either mapped to a module in `capability::module_of` or listed as always available.
- Build nothing else for modularity now.

## Alternatives considered
- A descriptor per extension (module, operations, context, tick) that `ext/mod.rs` loops over:
  rejected. It replaces a dozen plain lines with indirection and isolates nothing, because the
  switch is enforced per operation in `ops::execute`.
- Declaring the module on each operation instead of deriving it from the name: started, then
  dropped. The test gives the same protection against a silently unswitched operation in fifteen
  lines, and three operations registered by Shortcuts would have needed overrides.
- Splitting `ext/personal.rs` and `main/Personal.tsx` by feature: rejected for now. It is file
  organization; it changes no boundary, and both files read well in sections.
- A renderer-neutral contract (gestures, hit-testing and "has a shape" as capabilities each
  renderer declares): deferred. It pays off only when a second animated renderer is being added.
- Compile-time removal of a module (Cargo features): rejected. A runtime switch is enough for a
  local application, and two build variants double what must be checked.

## Evidence
- Verified: Rust test `a_module_that_is_off_is_absent_from_the_review_and_the_prompt` (fails on the
  code before the fix), `every_operation_prefix_is_under_a_module_or_listed_as_always_available`.
- Not verified in the running application: the Reviews and Reflection pages with modules off.

## Consequences
- Performance is unchanged: the fixes remove queries and prompt text for modules that are off and
  add none.
- Revisit the renderer contract when a Live2D or other animated 2D character is actually wanted:
  move `Gesture` and the hit-test type out of `VrmAvatar.tsx`, let a renderer say whether it has a
  shape, and widen pack scanning in `character.rs`. A static SVG or image character needs none of
  this; those pack kinds exist.
- Revisit the file splits when one of the two files is the reason a change is hard.
