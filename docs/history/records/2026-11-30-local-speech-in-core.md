---
id: 2026-11-30-local-speech-in-core
title: Local speech in the Rust core with sherpa-onnx
date: 2026-11-30
kind: decision
summary: Speech in and out runs locally in the core via sherpa-onnx (Moonshine tiny, Kitten TTS nano) with cpal; models download on request.
tags: [voice, stt, tts, dependencies]
decided-by: agent
---

# Local speech in the Rust core with sherpa-onnx

## Context
SPEC R12 requires voice input and output as optional layers with interruption, and the owner asked
for lightweight local models. Speech must work from the desktop character while the primary window
is closed, and the character's mouth should follow the actual audio.

## Decision
- Speech runs in the core on one worker thread that owns the microphone, the speaker and the
  models. It uses the official `sherpa-onnx` crate (2.0.3) with `cpal` for capture and playback.
- Recognition: Moonshine tiny, English, quantized. Output: Kitten TTS nano, English, eight voices,
  with the published pronunciation lexicon. Together about 110 MB, downloaded once into the
  profile's `models` folder by a cancellable background job; they are not part of a backup.
- A reply is spoken sentence by sentence while it streams. Starting to talk, or the stop control,
  clears the speech queue and nothing else.
- The application links the C runtime statically, because the prebuilt speech library does.

## Alternatives considered
- Speech in the webview (transformers.js, Web Audio): rejected. Each window has its own JavaScript
  context, so the models would load per window, and microphone access from a hidden window was
  uncertain.
- Whisper tiny for recognition: larger and slower than Moonshine tiny for short utterances.
- Kokoro for output: better quality, but about 330 MB against Kitten's 27 MB.
- Piper voices: the crate ignores the espeak data directory since 2.0, so they would need a
  separate phonemizer.

## Evidence
- Verified on this machine: the round-trip test synthesizes 3.4 s of speech in 0.53 s and
  recognizes it in 0.03 s; a spoken reply played through the default device and the presentation
  state went thinking, speaking, idle.
- Not verified: recognition of a real voice through the microphone. Capture was only started and
  stopped; no speech was spoken into it.

## Consequences
- English only until other models are added. Voice quality is modest; it is the price of the size.
- The speech library adds a large static library to the build and requires the static C runtime.
- A different engine means changing `voice/engine.rs` only; the operations and events stay.
