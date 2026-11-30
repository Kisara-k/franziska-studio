# Design review: proposed architecture before M1

- **Scope**: docs/SPEC.md, docs/ARCHITECTURE.md, docs/DESIGN.md, docs/SCENARIOS.md, docs/VISION.md and the
  original milestone plan, as restructured on 2026-11-30. No code exists; nothing was run.
- **Reviewer**: `architecture-critic` agent (fresh context, read-only).
- **Method**: document reading only. All findings are **reported** (inferred from the documents);
  claims about Tauri or Windows behavior are unverified and need confirming in the M1 bootstrap.

## Verdict
`accept with changes`. The layering is sound: one validated operation path, a single in-process
scheduler, events after commit, a Rust core. The risks are that M1 carries heavy N6/N7 machinery and
that several contracts M2 relies on are still prose rather than data shapes.

## Findings
| Id | Severity | Finding | Suggested fix |
|---|---|---|---|
| F1 | major | N2 and ARCHITECTURE.md "Approval binding" never say which operations need confirmation, so S27/AC3 has no pass criterion. | A static risk class per operation (read, create, modify or delete, external) in one registry; an approval record (operation, target id, target revision, parameter hash, expiry, consumed). |
| F2 | major | Disclosure enforcement on retries and later turns (N3, S13) only works if each provider payload is rebuilt from structured, labelled items; an appended provider transcript cannot be re-filtered. | Store conversation items and tool results with source and sensitivity labels; build every payload in one adapter function that filters; a capture mode for tests. |
| F3 | major | Idempotency of agent tool calls is "where needed"; S10 and S28 depend on it. | An operation log keyed by tool-call or correlation id that stores the structured result (also the authoritative result the UI shows). |
| F4 | major | Single-instance and profile isolation may collide: a per-app-identifier single-instance guard would block a dev profile or fail to separate profiles (N5, N7). | One app identifier per profile (separate data directory and notification identity) plus an exclusive lock file in the profile directory, acquired before reconciliation. |
| F5 | minor | M1 restore scope is disproportionate: there is no disclosure or automation at M1, and the design does not say where newer records survive a restore that overwrites the database. | M1: SQLite online backup or `VACUUM INTO`, and a restore that sets a persisted dispatch-paused-pending-review flag; design the newer-record store at M6. |
| F6 | minor | Sleep and missed-time handling has no mechanism and S42's "configured missed-reminder policy" has no default. | Compare wall-clock due times on power resume and on a bounded tick; choose and document a default policy. |
| F7 | minor | Timer invariants are undefined (concurrent focus sessions; start while one is active), which S30 needs. | Decide before M1. |
| F8 | minor | Rust types, TypeScript bindings and tool schemas could drift. | Generate bindings and schemas from the Rust types; route UI commands and agent tools through one `execute(op, origin, approval?)`. |
| F9 | minor | P1 labels on R01, R02, R18 conflicted with their delivery in M5. | Resolved 2026-11-30: SPEC.md now defines priority as the milestone of first partial delivery. |
| F10 | minor | The M1 gate needs the M0 design handoff, which is all pending. | Finish M0 first, or explicitly allow an unstyled M1 shell. |
| F11 | nit | AC2 wording said direct work showed an unavailable state. | Resolved 2026-11-30: AC2 reworded. |
| F12 | nit | Dangling references (history records D1 to D4, `REQUIREMENTS.md`, `prompts/*.md`). | Resolved 2026-11-30 for history records and `REQUIREMENTS.md`; `prompts/*.md` is an open question in SPEC.md. |

**Strongest simpler alternative** (implementation level): for M1 and M2 merge the capability interface,
policy and interaction controller into one operations registry (name, typed input and output, risk
class, handler) dispatched for both Tauri commands and agent tools; one async scheduler task over an
occurrences table; profiles as app identifiers plus a lock file; a Rust-only agent loop against one
OpenAI-compatible HTTP API (which also reaches local servers), taking the Python decision off M2's
critical path. Weaknesses: dynamic dispatch loses some compile-time typing; a compatibility API may hide
provider-specific streaming or tool features.

**Unresolved**: what a user can deny disclosure of at M2 (otherwise AC4 is vacuous at M2); whether M1
reminders need recurrence; which provider M2 targets and whether a local model counts as external.

## Follow-up
F1 to F8 and F10 are design choices for the M1 and M2 plans; they are listed in ARCHITECTURE.md "Risks
and open questions" and are to be decided with the user when those plans are written.
