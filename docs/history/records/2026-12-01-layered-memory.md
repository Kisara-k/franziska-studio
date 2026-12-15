---
id: 2026-12-01-layered-memory
title: Layered memory in SQLite with hybrid search, local embeddings and background learning
date: 2026-12-01
kind: decision
summary: Memory stays in SQLite: a profile, items with supersession, search over past chats (FTS5 plus local vectors, fused by rank), and a background job with no daily cap.
tags: [memory, search, embeddings, dependencies, architecture]
decided-by: agent
related: [2026-12-01-chat-memory-modes, 2026-11-30-initial-stack, 2026-11-30-local-speech-in-core]
---

# Layered memory in SQLite with hybrid search, local embeddings and background learning

## Context
The owner asked for the best architecture for long-term memory, naming a pgvector implementation
from work and newer approaches. Memory was a table ranked by word overlap, with no search over past
conversations.

## Decision
- **Layers.** The current chat; a short profile that accompanies every message
  (`memory_profile`); remembered items, where a newer statement supersedes an older one
  (`status = 'superseded'`, never recalled, never learned again); and recall over earlier normal
  chats (a `memory.search_chats` tool, plus up to three snippets added to a prompt only for a
  strong match).
- **Search.** FTS5 keyword search and meaning vectors, fused by reciprocal rank. FTS5 tables hold
  the text with the row id as an unindexed column. Vectors are BLOBs in `embeddings`, scanned in
  Rust.
- **Two write paths.** Path 1: the character saves during a chat (`memory.remember`,
  `topic.note`), unchanged and unlimited. Path 2: background learning (`learn.rs`) reads a chat's
  eligible user messages once it has been quiet for 10 minutes, asks the model once per batch, and
  reconciles (add, or supersede a known item). Both store through `memory::add`.
- **Path 2 controls.** A setting, on by default; a per-chat watermark that moves only after a batch
  is applied; watermarks start empty; no daily cap; three failed runs in a row stop it until a retry
  or the next start; an unreachable provider waits 10 minutes and is not a failure. An item must be
  grounded in the words it was read from, or it is dropped.
- **Embeddings.** `fastembed` 7.8 with `multilingual-e5-small` (8-bit), ONNX Runtime 1.24.4 loaded
  from a DLL in the profile (`ort` `load-dynamic`). Model and runtime are downloaded on request
  (about 150 MB); without them search is keyword only.

## Alternatives considered
- pgvector: needs a PostgreSQL server, against the local single-file design (D2); its benefit at
  one person's scale is reproduced in SQLite.
- Mem0, Zep/Graphiti, Letta as dependencies: Python services or servers. Their patterns are used
  (extract and reconcile, validity of facts, a small always-present block, consolidation between
  turns), not their code.
- sqlite-vec: still 0.1.x; unnecessary below about 100k vectors.
- Linking ONNX Runtime statically for embeddings: the speech library already links a static copy.
- A daily cap on path 2: no comparable product documents one; the watermark already bounds the work
  to one pass per message, and the real risk (a failing batch retried forever) is handled directly.
- External-content FTS5 tables: the rows have text keys, so rowids are not stable across
  `VACUUM INTO`.

## Evidence
- Verified: `embedding_round_trip` (ignored test, real model in this binary beside the speech
  library): load 0.95 s, 3 texts in 7 ms, one query in 3 ms; a German sentence was found by an
  English question. Windows 11, release of 2026-12-01, test build.
- Verified: Rust tests in `learn.rs` and `recall.rs` (eligible user messages only and once,
  supersession, removed and excluded items do not return, the user's profile is kept, setting and
  module off, three failures stop, unreachable waits, vectors removed with their chat).
- Verified in the running dev profile: 34 items indexed after start; with the provider unreachable
  the job reported it and waited.
- Not verified: the quality of what background learning extracts with a live model.
- Reported: vendor benchmarks for the memory frameworks contradict each other; none was relied on.

## Consequences
- `ort` 2.0.0-rc.15 needs ONNX Runtime 1.24 or newer; the runtime URL is pinned in `embed.rs`.
- Similarity thresholds belong to the model (`Embedder::thresholds`); a new model needs its own.
- Backups hold the indexes and vectors; the model files are downloaded again after a restore
  elsewhere.
- M8 adds only scheduling policy for memory maintenance; the job exists.
