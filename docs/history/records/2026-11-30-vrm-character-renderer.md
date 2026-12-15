---
id: 2026-11-30-vrm-character-renderer
title: Rendered character as a VRM model in three.js with generated motion
date: 2026-11-30
kind: decision
summary: The 3D character is a VRM model in three.js with motion generated in code; sample models are downloaded, not shipped.
tags: [character, renderer, vrm, assets, licensing]
decided-by: agent
---

# Rendered character as a VRM model in three.js with generated motion

## Context
SPEC R12 requires a replaceable rendered character driven by what the agent is doing, with asset
and renderer selection left open until a prototype. The owner asked for a free model with bones,
animations and pointer interaction.

## Decision
- Format and renderer: VRM (humanoid bones, standard expressions, eye direction) drawn with
  three.js and `@pixiv/three-vrm` in the existing transparent character window. The renderer is a
  separate chunk loaded only when a model is in use, and a load or WebGL failure falls back to the
  built-in 2D character.
- Motion is generated in code from the presentation state: breathing, blinking, expression blends,
  eyes and head following the pointer across the screen, lip movement from the level of the speech
  actually playing, and wave, nod and hop gestures. A `.vrma` file named after a state in the
  character's folder replaces the generated motion for that state.
- Sample models (the VRM Consortium's `VRM1_Constraint_Twist_Sample` and `Seed-san`, both under
  the VRM Public License 1.0) are downloaded from the consortium's repository when the user asks,
  with a license note written beside them. No model or animation file is in this repository.

## Alternatives considered
- Shipping a model in the repository or the installer: rejected; redistribution terms would have
  to be checked per asset, and binary assets grow the repository.
- VRoid sample avatars: their terms page could not be read (it refused automated access), so they
  were not used.
- The pixiv VRMA motion pack: its terms prohibit redistribution and the download needs an account.
- Mixamo animations retargeted to VRM: needs an Adobe account and adds an FBX pipeline.

## Evidence
- Verified: both samples download, load and render transparently in the character window and in
  the two previews; expression, mouth movement during speech and framing were checked on
  screenshots.
- Reported from the fetched pages: the license statements of the two samples.
- Not verified: the full text of the VRM Public License 1.0 was not read; pointer following and
  gestures were not observed in motion, only in still captures.

## Consequences
- Generated motion is plain compared with authored animation; `.vrma` files are the way to improve
  a specific state.
- The first use of a 3D character needs a download; without one the built-in character is shown.
