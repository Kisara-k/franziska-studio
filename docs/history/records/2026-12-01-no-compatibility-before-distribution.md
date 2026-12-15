---
id: 2026-12-01-no-compatibility-before-distribution
title: No backward compatibility in the app until it is distributed
date: 2026-12-01
kind: decision
summary: Until distribution the app builds no upgrade or ingestion code; local and test data is converted in place when a change needs it.
tags: [data, migrations, process]
decided-by: owner
owner-words: "the intent here is to not build in backwards compatibility or ingestion pipelines into the app" (2026-12-01)
---

# No backward compatibility in the app until it is distributed

## Context
The rule so far was that shipped migrations are never edited, which makes removing or reshaping a
feature carry its old tables and upgrade paths along. Nobody else has a copy of the application.

## Decision
Build no backward compatibility or data ingestion pipelines into the application. When a change
needs existing data migrated, do it in place on the local and test data, programmatically or
otherwise. Such pipelines become necessary when the application is distributed, not when the owner
starts using it.

## Alternatives considered
- Keep appending migrations now: rejected, it builds upgrade paths nobody needs yet.
- Switch to the stricter rule when the owner starts using the app: rejected by the owner. Their data
  can still be converted in place.

## Consequences
- The upgrade tests and the comment in `store.rs` still describe the stricter rule; adjust them with
  the first schema change that needs it.
