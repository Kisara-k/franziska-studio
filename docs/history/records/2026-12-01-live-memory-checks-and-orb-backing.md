---
id: 2026-12-01-live-memory-checks-and-orb-backing
title: Live checks of memory modes and background learning, and a backing for the orb
date: 2026-12-01
kind: finding
summary: With a live model the three chat modes, cross-chat search and background learning behaved as specified; the orb was nearly invisible on a bright background and got a dark backing.
tags: [memory, verification, orb, character]
related: [2026-12-01-chat-memory-modes, 2026-12-01-layered-memory, 2026-12-01-full-body-and-orb]
---

# Live checks of memory modes and background learning, and a backing for the orb

## Context
M12 and M13 were merged with several things checked only against a stub model or on still
captures. On 2026-12-01 they were checked in running builds: the dev data with the owner's local
provider (model `gpt-6-luna`), and the test data for what needs no model.

## Findings
- **Chat modes (S45, S46), verified live.** Asked to remember something: with memory on the
  character called `memory.remember`; with memory off it said it cannot save in this chat and made
  no call; in a private chat it made no saving call and did not promise to remember. From a new
  chat it found what was said in the memory-off chat, and did not find what was said in the private
  chat. A private chat with memory use on recalled a remembered fact.
- **Background learning (S38 as built), verified live.** The first run read the 16 waiting chats of
  the dev data in 16 requests and added 2 items, both grounded in the user's words and not
  duplicating what was already remembered. A later run on a passing remark ("my two cats Miso and
  Nori") added that item and nothing about the dinner in the same sentence. Nothing from the
  private or the memory-off chat was learned. "Learn now" in Personal Memory started a run.
- **The short description was never written** by the first runs: the model left it empty because
  the instruction said empty keeps the current one. The instruction now asks for it when there is
  none and something is remembered; the next run wrote a sound one.
- **The download of the search model from Configuration, Data, verified** in the test data: the
  job fetched the model and ONNX Runtime, loaded it and indexed the one item present in about
  15 s; a query sharing no word with the item then found it.
- **The orb on a bright background** was a pale outline that could hardly be seen (captures of the
  transparent window come out on white, which shows it). Additive light adds nothing to white. A
  soft dark backing sprite, blended normally and drawn first, now sits behind the orb: it reads on
  white, and on a dark background the backing cannot be seen.
- **Motion.** Captures a second apart differ in stance, arm and head position, so the generated
  motion runs; nobody has yet watched it for quality.
- **Click-through right after start** passed in two runs started the moment the character window
  appeared. The single earlier failure was not reproduced and its cause stays unknown.

## Not checked
Dragging and resizing the character with a real mouse, recognition of a real voice, a real sleep
and wake, the installer.
