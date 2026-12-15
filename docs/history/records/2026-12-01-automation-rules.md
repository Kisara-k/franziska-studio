---
id: 2026-12-01-automation-rules
title: Automation rules as rows on the scheduler tick
date: 2026-12-01
kind: decision
summary: Rules are database rows evaluated on the existing tick, with a closed set of triggers and actions, one run record per occurrence and the policy precedence as the order of checks; no event bus, workflow engine or rule tool for the character.
tags: [automations, scheduler, policy, architecture, notifications]
decided-by: agent
related: [2026-11-30-modular-monolith, 2026-12-01-module-switches, 2026-11-30-operation-registry-and-provider]
---

# Automation rules as rows on the scheduler tick

## Context
M8 asks for user-configured triggers, conditions and actions, proactive suggestions and follow-ups,
with a stated precedence between permissions, quiet mode, rules, initiative and personality (R16,
N4, S33 to S41). The scheduler already reads what is due from the database on every tick and keeps
no timers; events are forwarded to windows and nothing in the core listens to them.

## Decision
- A rule is a row: trigger, conditions, one action, whether it notifies and whether the character
  may speak. The scheduler tick asks each enabled rule which occurrences are due since its cursor.
- An event trigger reads the durable record of what happened (a completed session or task after the
  cursor), not an emitted event. A successful change wakes the scheduler when such a rule exists.
- One run record per occurrence, claimed under a unique id before anything executes. The claiming
  statement re-checks that the rule is enabled and at the revision that was read.
- Triggers and actions are a closed set. An operation action names one of five reversible
  operations with its exact input.
- Only the user saves rules: no rule operation carries a tool schema. Saving bumps the revision and
  moves the cursor to now, so a rule never fires for something that happened before it was saved.
- The check order is the precedence: restore review, module, enabled, unattended-action permission,
  conditions, action, delivery policy, and last the optional remark (initiative, quiet mode, model).
- A time found more than three hours late is recorded as missed and not fired; several missed days
  collapse into one record. Nothing held back by quiet mode is delivered later.
- Memory maintenance (S38) gets a time window on the learning loop, not a rule.

## Alternatives considered
- An in-core event bus with rule subscriptions: rejected. It loses what happened while no process
  ran and adds a second dispatch path beside the tick.
- A general condition language or chained rules: rejected, nobody asked for them and they make
  "authorized scope" hard to state.
- Letting the character create rules through a tool: rejected. A rule runs unattended, so its
  authorization must be the user's own act.
- A rule per notification kind in settings instead of rule rows: rejected, it cannot express the
  user's own triggers.

## Evidence
- Verified: 16 Rust tests in `ext/automations_tests.rs` with an explicit clock and the stub model:
  once per occurrence across ticks and a restart, saved-after-the-time, missed after three days,
  quiet mode holding back notification and remark but not the operation, disabled rule, denied
  permission, module off, stale revision, failure recorded and shown as a failed job, interrupted
  run, event trigger, condition, overview limited to modules that are on, initiative off, one
  follow-up per topic state, one break suggestion per stretch, validation.
- Not verified: wording of a spoken briefing or follow-up with a live model; prolonged-activity
  detection against real use (the activity record says which window was in front, not whether the
  user was at the keyboard).

## Consequences
- A new trigger or action is one enum variant plus its branch in `due_occurrences` or `perform`,
  and an entry in the interface's lists.
- A break suggestion can be wrong when the computer sat idle with a window in front. Revisit if it
  nags: record input idleness in the activity sample.
- The profiles branch `feat/m14-profiles` also numbers a migration 007; it must be renumbered if
  it is ever merged.
