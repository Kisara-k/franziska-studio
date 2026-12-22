# Deferred considerations

Material that is deliberately **not part of the current product definition**. Nothing here is a
requirement, an acceptance criterion, a design commitment or a milestone, and no gate in
[PLAN.md](PLAN.md) checks any of it. It is kept so that the thinking is not lost and can be taken up
at some point if and when it becomes relevant.

How this differs from the other documents:

| Document | Status of its content |
|---|---|
| [SPEC.md](SPEC.md), [SCENARIOS.md](SCENARIOS.md) | Required and checked. |
| [ARCHITECTURE.md](ARCHITECTURE.md), [DESIGN.md](DESIGN.md) | The design that is being built. |
| [PLAN.md](PLAN.md) | The order in which it is built. |
| This document | Set aside. Not required, not designed for, not scheduled. |

Do not implement, test or design around anything in this document while it stays here. To adopt a
topic, the owner decides so; then move its content into SPEC.md (requirements and criteria),
ARCHITECTURE.md and DESIGN.md (design) and PLAN.md (a milestone or gate), and delete it from here.
Ids that were removed from SPEC.md when a topic was deferred (for example N3 and AC4) are not
reused for anything else and return with the topic.

## Profiles: separate sets of chats and memory

**Set aside because:** the application has one user, and what profiles would give that user is
already covered: a private chat is never saved from and never referenced, each chat has a memory
switch, a subject can be excluded and any remembered item removed or corrected. Profiles that keep
only chats and memory apart (sharing settings, the character and every record, as requested) would
not separate two people or two lives: the character in one profile still sees the journal,
check-ins and day of the other. Meanwhile every later feature that reads or writes chats or memory
(M8 follow-ups, check-ins, rules) would have to decide which profile it belongs to, and a query that
forgot would quietly land in the first profile. Decision:
[profiles set aside](history/records/2026-12-01-profiles-set-aside.md).

**What exists:** a complete, tested implementation (milestone id M14, requirement id R19, scenario
S48, section C13, all reserved) on the local branch `feat/m14-profiles`, built on the M13 merge
`080e1c8`. Its plan is `docs/plans/archive/m14-profiles.md` on that branch, and its design record
is `docs/history/records/2026-12-01-profiles.md` there.

**Take it up when:** a second person uses the same installation, or the owner wants the character
to keep two lives apart (for example work and personal). For the first, sharing the journal,
check-ins, goals and activity is wrong, and the boundary on the branch must be widened before it is
merged. In either case the branch must be rebased onto the current `main`, and every query added
since over chats or memory must take the profile scope.

## Data protection, privacy and disclosure control

**Set aside because:** in the early application the only data that leaves the machine is the
conversation the user is deliberately having with the model provider. Fine-grained control over
what is sent becomes meaningful only when memory, tool results, activity context and speech exist.

**Since 2026-12-22 more leaves the machine,** and nothing was designed to control it: what the
character reads from the owner's other applications (R19) becomes part of the conversation sent to
her model, as memory, tool results and activity context already do. Recorded as an open risk, not
accepted by the owner, in ARCHITECTURE.md ("Risks and open questions").

**What stays in the active documents regardless:** credentials are kept in the operating system's
credential store and never enter prompts, logs or Git; development and test data are isolated from
personal data; activity observation, when that extension is built, is opt-in; the user can inspect,
correct and remove remembered information.

### Requirement that was deferred (formerly N3)
Collection, retention, retrieval and use, and external disclosure are separate decisions. Disclosure
permission is enforced on every outgoing provider request (history, tool arguments and results,
attachments, summaries, retries, external speech input); denied disclosure yields a local result or
an explicit limitation. No full history or raw screens are sent by default.

Related parts removed from other requirements:
- Backup and restore (N6): restoring an older backup reconciles newer privacy decisions where
  available, and external disclosure stays suspended until the user has reviewed the restored state.
- Settings (R18): dedicated privacy settings.
- Proactive policy (AC5, S40): with a denied permission, no optional disclosure happens.

### Acceptance criterion that was deferred (formerly AC4)
Given local retrieval allowed and external disclosure denied, when the agent answers, retries or
uses tool results, then no prohibited payload appears in captured provider requests.

### Checks that were deferred
- S13 branch: with local observation allowed but external disclosure denied, no prohibited payload
  reaches the provider. Also a later tool result containing disallowed context, a subsequent
  provider request, and a permission change before a retry or dispatch; where supported,
  attachments, history, summaries and external speech input.
- S42 branch: after restoring an older backup, external disclosure remains suspended until review.
- S43 step 6: permitted local context remains undisclosed if external disclosure is denied.
- Method: synthetic sensitive payloads and captured provider-bound requests inspected in isolation,
  never real private information sent to a live provider.

### Design notes for when it is adopted
- Local access is not consent to transmit: source, sensitivity, destination and purpose constraints
  would apply to every outgoing provider payload, with permissions rechecked at each dispatch,
  including background jobs. A tool's permission to retrieve something is not permission to return
  its result to a model. Unauthorized payloads are denied or minimized and a local result or a
  limitation is given.
- This only works if each provider request is rebuilt from structured conversation items that carry
  source and sensitivity labels, in one place in the provider adapter, with a capture mode for
  tests; an appended provider-format transcript cannot be re-filtered (review finding F2 in
  [reviews/2026-11-30-architecture-critic.md](reviews/2026-11-30-architecture-critic.md)).
  **Cost of deferring:** conversation storage built without such labels will need a migration and a
  change to how requests are assembled when this is adopted.
- During a restore, external disclosure would default to off until reconciliation and review, and
  newer privacy exclusions would be preserved where available.
- Logging would avoid retaining private content beyond what diagnosis needs.

### Interface notes for when it is adopted
- The configuration section C10 would hold separate decisions for collection, retention, retrieval
  and use, and external disclosure, on the principle that local use never implies external
  disclosure. Activity History and Personal Memory would link to it for their policies.
- Privacy choices would state their scope: what is paused, corrected, excluded or deleted, and what
  remains (sources, backups, data already sent).
- A cross-interface flow "privacy correction": change the policy in C10 and see the agent use only
  the revised permitted context.
- An application security note (what is protected, data flows and external services, permissions,
  accepted risks) would be written at the same time.
