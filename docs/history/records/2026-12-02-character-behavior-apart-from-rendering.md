---
id: 2026-12-02-character-behavior-apart-from-rendering
title: The character's behavior is computed apart from its rendering; it can be carried and sits on windows
date: 2026-12-02
kind: decision
summary: M17 as built. Blink, gaze, expression, mouth, posture and gestures are pure modules shared by the 3D and the vector character; the body no longer snaps; the character sits on a window it is dropped on. Live2D waits for the owner's word on its license.
tags: [character, renderer, vrm, motion, windows, licensing, references]
decided-by: agent
related: [2026-11-30-vrm-character-renderer, 2026-12-01-modularity-assessed, 2026-12-01-wave-hop-and-orb-motion, 2026-12-02-reference-comparison]
commits: [5151198, fc03ee0]
---

# The character's behavior is computed apart from its rendering

## Context
The owner asked on 2026-12-02 for the 3D character's behavior to be analyzed and corrected
(gestures, eye movement, emotional expression, sitting on windows), kept modular, and for a vector
or Live2D character if that fits. The fluid behavior of the existing 3D character came first.

Measured and read at `3d77566` in the dev build (Sendagaya Shino, full body, orb, 30 fps):
- The thinking arm, the listening lean and the talking motion were step functions of the state:
  the body snapped.
- At rest the pose changed 42 times in 4 s (median gap 67 ms, largest 183 ms) where 20 per second
  was intended: the step test ran on 60 Hz frames, so a 50 ms step waited for the fourth frame.
- A blink lasted 0.14 s, peaked at its start and was cut off under a happy face.
- Eyes and head moved as one; the character stared at the pointer for ever once it had moved.
- An expression changed only the face and never eased off.
- All of it lived in one 580-line function; only the gesture curves had tests.

## Decision
- **Behavior apart from rendering.** `src/avatar/behavior/` holds pure modules (time and inputs
  in, numbers out): `blink`, `gaze`, `face`, `mouth`, `posture`, `held`, composed by `performer`.
  A renderer only decides which bone or shape takes which value: `vrm/rig.ts` for the model,
  `BuiltinAvatar.tsx` for the vector character, which is thereby alive too. This supersedes the
  part of [the modularity assessment](2026-12-01-modularity-assessed.md) that left a renderer
  contract until a second renderer called for one: the vector character is that renderer.
- **Every value eases.** States are critically damped springs, moods damp in at their own speed
  and out more slowly, breathing integrates its rate so it never skips. The eyes jump and the head
  follows; at rest the eyes make small movements and glance aside; a pointer that has not moved for
  five seconds is let go.
- **A mood has a body.** A bearing per expression (head, lean, shoulders, breathing, sway) and a
  reaction when it arrives (startle, bounce, sigh). Gestures added: shake, shrug, bounce, startle,
  sigh, land.
- **The rest rate** stays reduced for N9 but is met (a 4 ms allowance against the display's frame
  grid), and anything a low rate would spoil reports itself as busy and is drawn at the full rate.
- **Carried, seated, falling.** While its window is dragged the character hangs and swings. Set
  down with its seat within 28 pixels of the top edge of another application's window, it sits
  there. `perch.rs` finds that edge among the visible windows front to back (skipping an edge
  covered by a window in front), follows the window every 16 ms while seated, and lets the
  character fall to the bottom of the work area when the window closes, is minimized or leaves no
  room for the head. A seat is not remembered as the character's place.
- **The mouse button travels with the pointer reading.** A page hears nothing while the system
  drags its window, so `character_pointer` also says whether the button is down.

## Alternatives considered
- An animation-layer system with priorities and masks: not taken. One writer per bone already
  holds and nothing needs masks.
- A One-Euro filter on gaze (N.E.K.O): it answers camera jitter, which this application has not.
- Copying Mate-Engine's window handler: its license forbids it. Only the idea was taken (which
  windows count, a reach around the edge); the code is written from the Win32 documentation.
- Thighs level when seated: on a model with a skirt the spring bones lift it. The seated pose
  brings the thighs forward only a little and lets the lower legs hang.
- Vowel shapes from the audio (airi, N.E.K.O): audio is played in Rust, so it needs a new path.
  The mouth's shape wanders between vowels by itself instead.
- **Live2D**: not built. The runtime (Cubism Core) and the sample models are under Live2D's own
  license agreements, which only the owner can accept. Set aside by the assistant pending that
  answer, not rejected by the owner.

## Verification
- `pnpm verify` passed: 47 Vitest (23 new, on the behavior modules), 170 Rust tests (2 new, on
  finding a seat), 2 ignored.
- In the dev build through `window.__avatar`: a change to thinking takes 45 frames with no step
  larger than a tenth of the way; a blink spans 7 frames; 278 frames in 12 s at rest; surprise
  starts a startle and eases from 0.73 to 0.41.
- Sitting, against a test window: seated on its edge, followed a move of -120, -80 exactly, fell
  to the work area's bottom when it closed, landed. The pick-up was started from a script.
- [not verified] A drag with a real mouse; how the motion feels to a person; idle CPU against the
  earlier measurement (the rest rate without the orb went from 12 to 20); a seat on a second
  monitor or at another display scale; user animations (`.vrma`), which still replace the body.

## Consequences
- A new behavior is a module or a value in `behavior/` with a test, then a line in each renderer.
- The built-in character honors the system's reduced-motion setting (it is drawn settled, once per
  change); the 3D character does not, as before.
- `window.__avatar` in a dev build gained `set`, `sit`, `carry` and `state`; `window.__carry.lift()`
  picks the desktop character up.
