---
status: active
milestone: M17
updated: 2026-12-02
---

# M17: a character that moves well

Requested by the owner on 2026-12-02: analyze how the 3D character behaves, correct what is not
fluid, add behaviors where they fit (gestures, eye movement, emotional expression, sitting on
windows), keep the implementation modular, and support a vector or Live2D character if that fits
the scope. The fluid behavior of the existing 3D character comes first. Requirements stay in
[../SPEC.md](../SPEC.md) (R12).

This reopens two ideas the M16 plan lists as set aside by the assistant (sitting on other windows,
vowel shapes of the mouth); the owner's request decides the first. See
[m16-reference-adoptions](m16-reference-adoptions.md), "Not adopted".

## Baseline
Read and measured at `919b061` in the dev build (Sendagaya Shino, full body, orb "with", 30 fps).

| Fault | Evidence |
|---|---|
| The body snaps when the state changes: the thinking arm, the listening lean and the talking motion are step functions of `mode` | [verified in code] `VrmAvatar.tsx` `animate` |
| At rest the pose is redrawn about 10 times a second with gaps up to 183 ms, although 20 was intended: the step test runs on 60 Hz frames, so a 50 ms step lands on the fourth frame | [verified, measured] 42 pose changes in 4 s, median gap 67 ms |
| A blink lasts 0.14 s and peaks at its start; at the rest rate it is one or two frames. It is cut off, not eased, when a happy or relaxed face closes the eyes | [verified in code] |
| Eyes and head move as one, at one rate; no eye movement of its own; the character stares at the pointer for ever once it has moved; thinking is one fixed glance | [verified in code] |
| An expression has no body: only the face changes. It never fades, and surprise stays at full strength | [verified in code] |
| Three gestures (wave, nod, hop); none reacts to an emotion or to being dragged | [verified in code] |
| The mouth is one shape (`aa`) following loudness | [verified in code] |
| The built-in vector character is static: CSS states only, no blink, gaze or lip movement | [verified in code] `Avatar.tsx` `BuiltinAvatar` |
| The renderer is one 580-line function; nothing but the gesture curves is testable | [verified in code] |

## Settled decisions
- **Behavior apart from rendering.** `src/avatar/behavior/` holds pure modules (time and inputs
  in, numbers out; no three.js, no DOM): `smooth`, `blink`, `gaze`, `face`, `mouth`, `posture`,
  `held`. A renderer (the VRM rig, the vector character) reads their output. They are unit-tested,
  and a second renderer shares them. Alternative weighed: an animation-layer system with
  priorities and masks. Not taken: one writer per bone already holds, and nothing needs masks.
- **No new dependency for motion.** Springs and damping are a few lines; the references' One-Euro
  filter answers webcam jitter this application does not have.
- **Frame rate at rest** stays reduced (N9), but lands on a whole divisor of the display rate, and
  anything that must be smooth (a blink, a gaze shift, a transition, a gesture) raises it for as
  long as it lasts.
- **Sitting on windows** is built from the public Win32 calls (`EnumWindows`,
  `DwmGetWindowAttribute`), not from Mate-Engine's source, whose license forbids it. The character
  sits only where the owner drops it; it does not walk. One poll while it sits.
- **Live2D is not built here.** Its runtime (Cubism Core) and its sample models are under Live2D's
  own license agreements, which the owner must accept; see "Open questions". The vector character
  is made live instead, on the shared behavior modules, which is also the proof that a second
  renderer fits.

## Tasks
| Id | Task | Files | Done when |
|---|---|---|---|
| T1 | Behavior modules with tests | `src/avatar/behavior/*` | `pnpm test` passes; each module's timing and limits are asserted |
| T2 | The VRM rig reads them: eased state changes, blink, eyes ahead of the head, glances, fading expressions, vowel shapes; rest rate on a divisor | `src/avatar/VrmAvatar.tsx`, `src/avatar/vrm/*` | In the dev build, by `window.__avatar`: no pose value jumps across a state change; pose changes at rest at 20 per second or more; a blink spans 5 frames or more |
| T3 | Body language per expression, more gestures (shake, shrug, bounce, startle, sigh), reaction to being dragged | same, `gestures.ts`, `CharacterWindow.tsx` | Each gesture seen in the dev build and its curve tested |
| T4 | Sitting on windows | `src-tauri/src/perch.rs`, `shell.rs`, `CharacterWindow.tsx`, the rig | Dropped on a window's top edge the character sits and follows that window; when the window goes it drops to the floor |
| T5 | The built-in vector character blinks, looks, speaks and changes expression through the same modules | `src/avatar/BuiltinAvatar.tsx` | Seen in the dev build with the built-in pack |
| T6 | Records: SPEC R12, ARCHITECTURE, history, handoff | `docs/` | Written |

Sequential: T2 to T5 all touch the rig or the character window.

**State on 2026-12-02:** T1 to T6 are built and checked as the
[record](../history/records/2026-12-02-character-behavior-apart-from-rendering.md) says under
"Verification". What is left is under "Open questions" and the record's "not verified" list.
T5's vector character was removed the same day at the owner's word and replaced by a full-body
character drawn from a sprite sheet
([record](../history/records/2026-12-02-built-in-character-from-a-sprite-sheet.md)).

## Open questions
- Live2D: whether the owner accepts Live2D's license terms for the runtime and a sample model.
- Whether idle use (N9) is worse with the higher rest rate: `scripts/measure-idle.ps1`, release build.
- A drag with a real mouse, and the owner's eye on the motion.
- User animations (`.vrma`) still replace the whole body: no gaze, bearing or seat on top of them.
