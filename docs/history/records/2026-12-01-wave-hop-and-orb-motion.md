---
id: 2026-12-01-wave-hop-and-orb-motion
title: A wave that shows the palm, a hop with planted feet, and a motion setting for the orb
date: 2026-12-01
kind: decision
summary: The generated wave and hop were rebuilt from measured poses; the orb, still on this machine because Windows animation effects are off, gets its own motion setting and richer motion.
tags: [character, renderer, vrm, orb, motion, accessibility]
decided-by: agent
related: [2026-12-01-full-body-and-orb, 2026-12-01-live-memory-checks-and-orb-backing]
---

# A wave that shows the palm, a hop with planted feet, and a motion setting for the orb

## Context
The owner asked for the character's movements to be inspected, the wave and the direction of
the hands in particular, and for the orb to be animated if it was static, with a choice of motion.

## Findings (measured in the dev build, Sendagaya Shino, VRM 0.x)
- **Wave.** The forearm swung between horizontal and about 50 degrees up, folding down toward the
  upper arm rather than standing up, and the palm faced the floor throughout (palm direction about
  (0, -1, 0); toward the viewer is +z). The arm was straight out to the side and the hand left the
  window ([before](../../screenshots/m13-wave-before.png)).
- **Hop.** The hips rose while the knees bent, so the feet left the floor during the crouch.
- **Resting arms.** At 83 degrees down the hands sank into the flared skirt.
- **The orb was static** because Windows animation effects are off on this machine, which WebView2
  reports as `prefers-reduced-motion: reduce`, and the orb then stopped all motion. Its motion
  code itself worked.

## Decision
- **Wave** (`src/avatar/gestures.ts`, `VrmAvatar.tsx`): upper arm out, a little forward and below
  the shoulder; forearm upright; forearm and wrist twisted together about 90 degrees so the palm
  faces the viewer; the forearm swings about the elbow and the hand trails it; the head tips
  toward the hand. The forearm and hand bones use Euler order ZYX so the twist about their length
  is applied before the bend. Measured afterwards: palm direction z about 0.96, forearm upright
  swinging about 20 degrees each way ([after](../../screenshots/m13-wave-after.png)).
- **Hop**: crouch with the hips lowered by what the bent knees take off the legs, spring up with
  straight legs and pointed toes, land and give. Measured: feet within 7 mm of the floor except
  in the air, about 4.5 cm up at the top.
- **Resting arms** hang about 15 degrees out.
- **Orb motion setting** (`character.orb_motion`: system, lively, gentle, still; default system).
  System keeps the accessible default: still when the system reduces motion, lively otherwise.
  Configuration says which applies. Lively and gentle animate regardless of the system setting,
  because picking one in the setting is an explicit choice of motion (the agent's design; the owner
  asked for "an animation option with dynamic appropriate animations").
- **Orb motion** (`src/avatar/orb.ts`): it floats (bob, drift, lean) apart from its backing, the
  rings precess, nodes and motes twinkle, a ripple is drawn inward while listening and sent outward
  with the voice and with a burst, and a wave or hop gives it a quick spin. Above a 3D character it
  hangs on a damped spring from the head, so it lags and overshoots a little when the character
  sways or hops. Gentle is smaller and slower; still has none of this.
- While the orb moves, an idle 3D character is drawn at up to 20 frames a second instead of 12, as
  the orb alone already was.

## Alternatives considered
- Treating reduced motion as gentle instead of still: rejected; the system setting keeps meaning
  what it says, and the owner can choose motion explicitly.
- Authored wave animations: still possible with a `wave.vrma` file; no licence-clean pack exists
  (see the earlier records).

## Evidence
- Verified in the running dev profile through `scripts/devtools.mjs` with a development-only
  `window.__avatar` hook (play a gesture, read the right arm, palm, feet and orb position).
- Verified: the orb's glow on captures a second apart, ring tilt and position changing; the
  Configuration control ([capture](../../screenshots/m13-setup-orb-motion.png)).
- Not verified: idle resource use at the new rate; the motion watched live by a person; the left
  hand (it does not wave); a VRM 1.0 model's wave.

## Consequences
- A new gesture's timing goes in `gestures.ts` with a test; rotations still go through `turn`.
