---
id: 2026-12-02-built-in-character-from-a-sprite-sheet
title: The built-in 2D character is Furina, drawn from a sheet of frames; the drawn placeholder is removed
date: 2026-12-02
kind: decision
summary: The owner found the built-in vector face off-putting and supplied a full-body character as a sprite sheet. It replaces the placeholder; a director picks the frame for each state, mood, gesture, look direction and carry. No SVG, no GIFs.
tags: [character, renderer, sprite, assets, licensing, windows]
decided-by: owner
owner-words: "Integrate this as the baseline 2D avatar instead of the existing image." (2026-12-01)
related: [2026-12-02-character-behavior-apart-from-rendering, 2026-11-30-vrm-character-renderer]
commits: [e03b032]
---

# The built-in 2D character is drawn from a sheet of frames

## Context
The built-in character was a vector face drawn as a placeholder at M1 and brought to life in M17
(`BuiltinAvatar.tsx`, commit `e03b032`). The owner, 2026-12-02: it is off-putting and strange;
remove it, do not keep it as a reference, and use the character in `design/avatars-2d/Furina` as
the baseline 2D character, full body, with properly designed behavior. Whether that needs an SVG
or can use the existing material was left to the assistant.

The folder holds a generated chibi character as a sprite atlas: 8 columns of 192 by 208 pixels,
11 rows (idle, running right and left, waving, jumping, failed, waiting, running, review, and 16
looking directions in two rows), with transparency, plus one GIF per row and the creation record.

## Decision
- **The sheet is used as it is.** No SVG is drawn and the GIFs are not used: the sheet has every
  frame of every row with real transparency and the 16 looking directions, which the GIFs lack,
  and a frame can be chosen at any moment, which a GIF does not allow. It is stored once as
  lossless WebP (`src/avatar/sprite/furina.webp`, 1.9 MB, from the 2.5 MB PNG).
- **A director picks the frame** (`sprite/director.ts`, pure and tested), in this order:
  1. Carried: the run to the right or left when the window moves faster than 140 pixels per
     second sideways, the top of the jump while it hangs or falls; set down, the landing.
  2. A gesture or a reaction, played through once: wave, jump (hop, and a happy or surprised mood
     as it arrives), the slump of "failed" (a sad or angry mood as it arrives, a shake).
  3. At rest only, the head turns to one of 16 directions toward a pointer that is away from the
     face, or for a glance aside; it turns back when the pointer comes near or has been still for
     five seconds.
  4. Otherwise the state's loop: idle; "review" (hands together) for listening; "running" (arms
     working) for thinking; "waiting" (open palms) for speaking. Each row's closed-eyes drawing
     is left out of the loop and shown by the blink module instead.
  The figure bobs with the loudness of speech and dips for a nod; it has no mouth frames.
- **It stands on windows.** The same carry and drop as the 3D character, with the soles as the
  seat: no sitting pose exists on the sheet, and standing on an edge reads well.
- **Clicks pass beside it.** The figure's shape is the sheet's own transparency, read once.
  The hit test now takes window coordinates for every renderer.
- **The drawn placeholder is removed**, not kept aside: a half-body vector character would be
  drawn anew, and the old one is in Git at `e03b032` should anyone want it. The 3D character's
  fallback while loading is now nothing instead of the placeholder.
- Windows that let clicks through (another application's overlay) are neither a seat nor a cover
  in `perch.rs`: one such overlay made every edge under it count as covered.

## Alternatives considered
- Tracing the sheet to SVG: 86 frames of shaded art do not trace cleanly, and nothing is gained;
  the frames are the animation.
- A general "sprites" kind of character folder, so any such sheet could be installed: the director
  and the renderer take the sheet as data and would serve one, but no second sheet exists. Left
  until there is one.
- Honoring the system's reduced-motion setting, as the placeholder did: not done. Animation
  effects are off on the owner's machine, and the character's animation is the point of it; the
  3D character does not honor it either. It can be hidden.

## Verification
- `pnpm verify` passed: 57 Vitest (10 new, on the director), 170 Rust tests, 2 ignored.
- In the dev build: every state, gesture, mood and carry showed the row intended (read from
  `window.__avatar.state()` and seen in captures); at rest 35 redraws in 9 s; a point on the
  figure is hit and the window's corner is not; set down on a test window it stood on its edge,
  followed a move of -120, -80 exactly and fell to the bottom of the work area when it closed.
- [not verified] A drag with a real mouse; the look toward the real pointer at all 16 directions
  (seen for three); speech with real audio; sharpness at other display scales (the 192-pixel
  frames are enlarged about twice and are soft).

## Consequences
- **Before distribution** the built-in character must be replaced or cleared: it is a fan
  drawing of a character from Genshin Impact, which the owner generated for personal use. The
  earlier rule that no model is shipped with the application
  ([record](2026-11-30-vrm-character-renderer.md)) was about licensing too.
- The source folder `design/` stays out of Git; only the sheet is in the repository.
- Switching between a tall and a short character keeps the window's top-left corner, not the
  feet, when it happens while the character is hidden: an older behavior, seen again here.
