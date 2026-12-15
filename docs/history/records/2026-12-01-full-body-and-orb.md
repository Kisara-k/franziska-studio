---
id: 2026-12-01-full-body-and-orb
title: Full-body character, click-through window and the orb
date: 2026-12-01
kind: decision
summary: The 3D character is shown in full body with generated leg motion in a window that passes clicks where it is empty; an original orb effect shows the agent's state.
tags: [character, renderer, vrm, orb, windows, assets, licensing]
decided-by: agent
related: [2026-11-30-vrm-character-renderer]
---

# Full-body character, click-through window and the orb

## Context
The owner asked for a full-body character and for a glowing effect above the character's head,
shown in a reference image from an animated series, to be explored as a second avatar of the
agent's state, an extension of the character, an ability animation and an ambient animation (R12,
S47). They also asked for a suitable existing model to be chosen and downloaded, with no model
coupled to the application.

## Decision
- **Full body.** Framing defaults to full. The character window's size follows what it shows
  (`shell::character_size`), keeps the character's feet in place when the size changes and is kept
  inside the screen's work area. Generated motion gains a lower body: a slow weight shift with the
  legs leaning back so the feet stay put, a softened knee on the free leg, a crouch for the hop.
- **VRM 0.x.** Such a model is turned to face the viewer, which mirrors its bones' x and z; every
  generated rotation goes through one helper that applies the mirror.
- **Click-through.** The window tests the pointer against discs around the character's joints (and
  the orb, the controls, the bubble) ten times a second and tells the shell whether to take the
  pointer (`character_passthrough`). Only a 3D character has a shape; other visuals keep the window.
- **The orb.** An original effect drawn in code (`src/avatar/orb.ts`): nodes on a sphere linked to
  their neighbours, a faceted outer shell, two rings, a glowing core and drifting square motes.
  It is inspired by the idea in the reference, not a copy of that series' design. One mapping
  covers all four uses: quiet when idle, rings drawn in while listening, nodes lit in sequence
  while thinking, the core beating with the voice, a burst when an operation starts and a dim
  flicker when one fails (`agent.tool` events), and on its own in a small window ("Alone"). It
  follows the system's reduced-motion setting.
- **Glow without bloom.** Additive sprites, not a post-processing pass.
- **A downloadable full-body model.** Sendagaya Shino, a VRoid Studio sample by pixiv under CC0,
  joins the sample list. It is downloaded on request like the others and is not the default.

## Alternatives considered
- A bloom pass (three.js UnrealBloomPass, pmndrs/postprocessing): known to lose the canvas's
  transparency or to bloom the background, and costs extra passes.
- Reading the rendered pixel under the pointer for click-through: needs a GPU read-back per test.
- Authored animations (VRMA packs, Mixamo): terms or accounts stand in the way, as recorded before;
  a `.vrma` file per state still replaces the generated motion.
- VRoid AvatarSample A to C: usable under their own conditions, not CC0; the download needs an
  account. The avatars of the open-source-avatars registry are CC0 but not in this style.

## Evidence
- Verified in the running dev profile (Windows 11, 125% scaling): the model downloaded and rendered
  in full body with the orb; thinking pose, weight shift and the orb's idle and speaking looks on
  captures (`docs/screenshots/m13-*.png`); `scripts/check-clickthrough.ps1` reported click-through
  at two empty points and none on the orb, chest and legs; orb alone, orb above the built-in
  character, and upper-body framing with the orb.
- Verified at the source: pixiv's page for Sendagaya Shino states CC0 and that pixiv waived all
  rights; the file's own metadata says CC0, everyone, commercial use allowed.
- Reported: the file is fetched from a third-party mirror (github.com/madjin/vrm-samples), because
  pixiv's own download needs an account.
- Not verified: motion in motion (only still captures were examined); how the orb reads on a bright
  wallpaper, where additive light is faint; dragging with a real mouse.

## Consequences
- A new look for the orb is one file; the renderer only calls `update`, `burst` and `falter`.
- Anything that changes the character window's size goes through `character_size`.
