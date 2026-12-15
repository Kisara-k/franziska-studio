---
id: 2026-12-01-orb-astral-look
title: The orb's astral look, with outlines instead of a dark backing
date: 2026-12-01
kind: decision
summary: The dark disc behind the orb read as a black hole; it is replaced by steel-blue line bodies, ink rings under nodes and a pale haze, with a brighter network, shell nodes, a flare and square motes.
tags: [orb, character, renderer, design]
decided-by: agent
related: [2026-12-01-live-memory-checks-and-orb-backing, 2026-12-01-wave-hop-and-orb-motion]
---

# The orb's astral look, with outlines instead of a dark backing

## Context
The owner found that the orb, with the dark backing added for bright wallpapers, looked like a
black hole, and asked for it to look like the luminous reference image again; less visibility on a
bright background is acceptable, and any help for it should follow the orb's own shape.

## Decision
- **No backing disc.** Contrast on a bright background comes from the shape itself: each line has
  an opaque steel-blue body (three.js `LineSegments2`, about 1.5 CSS pixels) under a 1-pixel
  additive glowing line; each node has a soft deep-blue ring beneath it; the core sits on a pale
  blue haze drawn with normal blending. On a dark background the bodies read as light blue lines.
- **The look**: 56 bright nodes on the sphere linked to their neighbours and 18 loose nodes inside;
  a faceted icosahedral shell with a large node at each vertex; three tilted orbit rings; a white
  core with a blue halo and a four-ray flare; 22 square motes, white with a blue edge so they show
  on light and dark. Motion and state mapping are unchanged.
- The bodies are opaque because wide lines are drawn as overlapping pieces: a translucent body
  showed as beads at every joint (seen on the first capture).

## Evidence
- Verified in the dev build on white and on a dark fill:
  [bright](../../screenshots/m13-orb-astral-on-bright.png),
  [dark](../../screenshots/m13-orb-astral-on-dark.png),
  [alone](../../screenshots/m13-orb-astral-alone.png).
- Not verified: over a real busy wallpaper; GPU cost of the extra lines (idle use still to measure).

## Consequences
- Supersedes the dark backing of [2026-12-01-live-memory-checks-and-orb-backing].
- `Orb.resize` must be called with the view's CSS size, or line bodies have the wrong width.
