---
status: active
milestone: M16
updated: 2026-12-02
---

# M16: adoptions from the reference projects

What is worth taking from the eight reference projects in
`C:\Dev\Agentic\References\franziska-studio` (outside this repository, read-only), compared with
the application at `4b9a372`. Requirements stay in [../SPEC.md](../SPEC.md). Group A is built
(2026-12-02), on the owner's instruction to build what adds clear value to what exists with no
noticeable drawback; the other groups wait for the owner. A task that changes required behavior
says so and waits for that agreement.

**Who decided what.** Every idea that is not taken says who set it aside. "Set aside by the
assistant" is a judgment made while comparing, not reviewed by the owner: it may be raised again
at any time. "Decided by the owner" is final until the owner reopens it, and is not proposed
again. The two are separate tables under "Not adopted".

## Goal
Take the few ideas that make the application more dependable or less tiring to use, each as the
smallest change that fits the existing design. No new runtime, no plugin system, no extra model
call per turn, no polling.

Out of scope, set aside by the assistant (reasons under "Not adopted"): a contribution or plugin
registry, model roles, a heartbeat agent turn, parallel tool calls, sandboxed execution, an
always-listening voice detector, a playback manager, evidence decay of memories, a settings
interface generated from a schema. (Sitting on other windows was on this list until the owner
asked for it; see "Decided by the owner".)

## Context
Compared on 2026-12-02 by four read-only investigations, one per subject. Reference revisions are
the commits in the collection's `README.md` (moltis `8a12400`, N.E.K.O `dc8e16e`, OpenAmika
`eaf2a64`, airi `f18ae34`, companion-desktop `ec07f7e`, Sentient `e6d599c`, SillyTavern `82b64a4`,
Mate-Engine `2c5ea6b`). The symbols named in "Design" were confirmed to exist at those paths
[verified]; what a reference function does in detail is as the investigations read it [reported].
Nothing in a reference was run. Paths in this repository are under `src-tauri/src/` unless they
start with `src/`.

**What the application already has** [verified in code], so nothing is taken:
- Recall that fuses keyword and meaning search (`recall.rs` `fuse`, `memories`), the same shape as
  OpenAmika `brain/methods.py` `_rank` and N.E.K.O `memory/hybrid_recall.py` `_rrf_fuse`.
- Corrections that replace an item (`memory::supersede`), sources and dates per item, tentative
  and confirmed items, an exclusion list. Ahead of both memory references on provenance.
- A cap on agent steps (`agent/mod.rs` `MAX_STEPS` = 6), cancellation through the stream and the
  approval wait, replay protection per tool call, approvals that expire and re-check their target.
- A scheduler that reads what is due from the database and catches up after a restart
  (`ext/scheduler.rs`); interrupted replies and rule runs are marked at start.
- Speech sent sentence by sentence (`voice/mod.rs` `take_sentences`), speech stopped when
  listening starts, lip movement from the output level, a reduced frame rate at rest, disposal of
  a replaced model.
- Persona as data below fixed ground rules (`persona.rs` `system_prompt`); personality never
  touches tools or permissions.

**Gaps the comparison found** [verified in code]:
- The only guard against a model repeating one failing tool call is the step cap.
- Tool arguments are checked by each operation's own parsing; the message a model gets back is
  whatever that parsing says, and "5" for a number is a failure.
- `agent/provider.rs` never retries: one dropped connection is a failed reply.
- The prompt has per-source counts (`memory.rs` `PROMPT_ITEMS` = 8, `HISTORY_ITEMS` = 40, 5 open
  tasks) and no total budget; module context (`ext/mod.rs` `context`) is added in full every turn.
- Rules that let the character speak (`ext/automations.rs` `may_speak`) check initiative, quiet
  mode and the provider, with fixed cooldowns (`BREAK_COOLDOWN_MINUTES` 60,
  `FOLLOW_UP_COOLDOWN_HOURS` 20). Nothing backs off when remarks go unanswered, and nothing stops
  two rules raising the same thing in different words.
- At rest the character's loop still asks for every animation frame and returns early
  (`src/avatar/VrmAvatar.tsx`, the loop around l. 535), and the pointer is polled every 120 ms.
- One mood per reply, set when the text is generated, not when its sentence is spoken.
- Free text for the character's manner is one field of 600 characters
  (`src/config/CharacterSections.tsx`).
- Background jobs (`jobs.rs`) live in memory only; after a crash the panel is simply empty.

## Candidates

Value and cost are judgments from reading, not measurements. "Code" says whether the reference's
code may be adapted (MIT, Apache-2.0 with notice) or only its idea (AGPL, source-available).

| # | Adoption | Reference | Value | Cost | Code | Group |
|---|---|---|---|---|---|---|
| A1 | Stop a repeated failing tool call early: nudge, then answer without tools | moltis `crates/agents/src/tool_loop_detector.rs` (`ToolCallFingerprint`, `ToolLoopDetector::record`) | high | low | MIT | A |
| A2 | Check tool arguments against the tool's schema, coerce plain scalars, return one clear message | moltis `crates/agents/src/tool_arg_validator.rs` (`validate_tool_args`, `coerce_scalar_args`) | high with small local models | low | MIT | A |
| A3 | Retry a reply once on a transient provider error, only before any text arrived | moltis `crates/agents/src/provider_chain.rs` (`classify_error`, `should_failover`) | high | low | MIT | A |
| B1 | Back off unasked remarks while earlier ones went unanswered | N.E.K.O `memory/anti_repeat.py` (`AntiRepeatCorpus.score_unanswered_proactive_draft`) | high | low | idea | B |
| B2 | Tell a rule's remark what was recently said unasked, so it is not repeated | N.E.K.O `memory/anti_repeat.py` (the injected "recently talked about" terms) | medium | low | idea | B |
| C1 | A total budget for the prompt with a fixed order of what is dropped first | SillyTavern `public/scripts/PromptManager.js`, `openai.js` (token budget per collection) | medium now, high as modules grow | medium | idea (AGPL) | C |
| C2 | Module context only when it is relevant or active | SillyTavern `public/scripts/world-info.js` (`checkWorldInfo`) | medium | medium | idea (AGPL) | C |
| C3 | A longer description of the character with an example of how it speaks | SillyTavern card fields `description`, `mes_example` | medium | low | idea (AGPL) | C |
| D1 | A timer at rest in place of an animation-frame loop that returns early | N.E.K.O `static/live2d/live2d-core.js` (`_enterIdleTickMode`), `static/frame-pacing.js` | medium (idle use is measured here) | low | idea | D |
| D2 | Mood per sentence, applied when that sentence starts to play | OpenAmika `speech/hane_parser.py` (emotion with each text piece) | medium | medium | idea | D |
| D3 | Small random eye movements at rest | airi `packages/stage-ui-three/src/composables/vrm/utils/eye-motions.ts` (`randomSaccadeInterval`) | low | low | MIT | D |
| E1 | "Allow this for the rest of the chat" on an approval | Sentient `sentient/agent/approvals.py` (`remember_session`); moltis `crates/tools/src/approval.rs` | medium | medium | idea (AGPL) / MIT | E |
| E2 | Jobs that survive a restart as "interrupted" | Sentient `sentient/tasks/service.py` (`recover_interrupted`); moltis `crates/cron/src/service.rs` (`clear_stuck_jobs`) | low | low | idea / MIT | E |
| E3 | One file that holds a character's manner, voice and model | SillyTavern `src/character-card-parser.js` (card v2 and v3) | low until characters are shared | medium | idea (AGPL) | later |
| E4 | A message typed while a reply runs is taken up at the next step | Sentient `sentient/agent/loop.py` (`SteerQueue`) | low | medium | idea (AGPL) | later |

Recommended order: A (built), B, D1, then C, then D2 and E as use asks for them. A and B are the two
groups where the application is weakest against its own goals (a dependable agent, initiative
that does not nag).

## Design

### Group A: a turn that fails less and wastes less (`agent/mod.rs`, `agent/provider.rs`)
As built on 2026-12-02 (`agent/mod.rs` `drive` and `run_tool_call`, `agent/args.rs`, tests in
`agent/resilience_tests.rs`). Written fresh from the idea; no reference code was copied.
- **A1.** `drive` counts failed calls of the reply by tool and arguments. The second failure of
  the same call adds a note to the result the model reads (`REPEAT_NOTE`); the third adds
  `REPEAT_STOP`, and a tool call after that is not run: the reply ends with a line saying the
  step kept failing. A success clears the count. The step cap stays as the outer bound. The note
  goes to the model only; the stored result is what the operation returned.
  Differs from the proposal and from moltis: the request keeps listing the tools instead of
  dropping them for the last step. A request with earlier tool calls and no tool list is a shape
  this application never sent, and whether every OpenAI-compatible server accepts it could not
  be checked; ending the reply here gives the same bound without it.
- **A2.** `args::check` runs before approval and execution, against the schema the model was
  given: required fields, types, enumerations, into arrays and nested objects. A scalar written
  as another is converted where the meaning is not in doubt ("5" to 5, 10.0 to 10, "true" to
  true, 7 to "7"). Everything else goes back as one message naming each field. Fields the schema
  does not mention, and an optional field sent as null, are left to the operation, whose own
  `parse` stays the authority. A test walks every registered tool schema.
- **A3.** `drive` tries a request once more, after 800 ms, when it ended in
  `ProviderError::Unavailable` (no connection, a timeout, a stream that broke) before any text
  was shown, unless the reply was cancelled meanwhile. Tools cannot run twice: they run after a
  complete response. No fallback chain and no circuit breaker: there is one provider.
  Narrower than the proposal: HTTP 429 and 5xx are not retried. They arrive as `Rejected`
  together with real refusals, a short wait rarely clears a rate limit, and telling them apart
  needs a new error variant in four places. Left for when it is seen to matter.

### Group B: initiative that notices it is not wanted (`ext/automations.rs`)
- **B1.** "Unanswered" is a remark from a rule (a run with `rule_runs.spoke` set, started through
  `agent::start_prompted_turn`) with no user message in any normal chat after it.
  `may_speak` gains one query for the count of consecutive unanswered remarks. From two, the
  follow-up and break rules wait twice their cooldown; from four, the character stays silent
  until the user next writes. Notifications a rule was asked to send are not remarks and are not
  held. The reason shows in the rule's run list, like the existing "quiet mode" and "initiative
  off" reasons.
- **B2.** The prompt for a rule's remark gets the last few unasked remarks (the replies of
  prompted turns, normal chats only) under "said recently, do not repeat". No scoring, no second
  call, no regeneration: N.E.K.O's drop-and-retry half is not taken.
- **Changes required behavior** (R11, how initiative behaves): needs the owner's agreement and a
  line in SPEC before it is built. The thresholds are the owner's to set.

### Group C: a prompt that stays in proportion (`context.rs`, `persona.rs`, `ext/mod.rs`)
- **C1.** `context::for_prompt` builds sections with a priority instead of joining strings: ground
  rules and persona are never dropped; then the profile, dated memories near today, ranked
  memories, state that is active now (a running session, a due reminder), snippets from other
  chats, the rest of module context. A budget in characters (a rough token estimate, no tokenizer
  dependency) drops from the end. `ext::context` returns each block with an id and an order.
- **C2.** After C1: a module's block is included when its state is active or the latest user text
  matches a short word list the module declares; otherwise it is left out and the tools remain
  the way to look. Risk: the ground rule against inventing state relies on state being present,
  so the active-state rule must be generous.
- **C3.** A second optional field in Personality, "How it speaks, with an example" (capped, counted
  in the C1 budget, skipped in plain mode). Stays below the ground rules, as custom style does now.

### Group D: the character at rest and while speaking (`src/avatar/`, `voice/`, `presentation.rs`)
- **D1.** When the model is at rest and nothing moved the pointer, cancel the animation-frame
  chain and step from a timer at the rest rate; any activity (pointer, gesture, state change,
  speech) returns to animation frames. The orb's loop the same. Measure before and after with
  `scripts/measure-idle.ps1` (five runs, median): keep it only if idle use drops.
- **D2.** `MoodFilter` already reads mood tags from the stream. Carry the current mood with each
  sentence queued in `voice::on_reply_text`, and set it through `presentation` when
  `engine.rs` `tick_speech` starts that sentence. With speech off, behavior is as now. The core
  still knows nothing of the renderer.
- **D3.** Jump the look target by a small random offset every half second to four seconds while
  at rest, shown by the rest tick.

### Group E: smaller conveniences
- **E1.** An approval card offers "Allow for this chat" for operations that are not destructive.
  `capability::gate` consults a per-thread list held in memory. Never offered for deletion, for
  saving several items at once, or for `plan.propose`: the rule that the character changes a plan
  only through an approved proposal stays whole. Changes R18 and N2: owner's agreement first.
- **E2.** A `jobs` table; a job found running at start is shown once as interrupted, never resumed.

## Not adopted

### Decided by the owner
Reviewed and rejected by the owner. Final until the owner reopens one; do not propose these again.

| Idea | Reference | Decision and reason | Date |
|---|---|---|---|
| Sitting on windows | Mate-Engine `AvatarWindowHandler.cs` (ideas only, no code) | **Accepted**: the owner asked for it by name among the character's behaviors. Built in [M17](m17-avatar-behavior.md) from the public Win32 calls. Taskbar walking was not asked for and is not built. | 2026-12-02 |

No idea has been rejected by the owner yet. When the owner rejects (or accepts) an idea from the
table below, move its row here with the owner's reason and the date.

### Set aside by the assistant, not reviewed by the owner
Judgments made by the assistant on 2026-12-02 while comparing. None of these was put to the
owner. Any of them may be raised again; a new look needs no new evidence.

| Idea | Reference | Why the assistant set it aside |
|---|---|---|
| Contribution or plugin registry | companion-desktop `src/plugins/registry.ts`, `src-tauri/src/plugin_host/` | Internal modules are a decision ([two modules](../history/records/2026-12-01-two-modules.md)); a registry invites runtime plugins with their loading, compatibility and security cost. |
| Model roles (fast, deep, reflection, memory writer) | OpenAmika `config/llm_roles.json` | Extra calls per turn and constant reflection. |
| Heartbeat agent turn, cron service | moltis `crates/cron/src/heartbeat.rs`, `service.rs` | A periodic model turn costs at idle; the database-driven tick already handles missed runs. |
| Parallel tool calls | moltis `crates/agents/src/runner/streaming.rs` | One database connection behind one mutex, and approvals are ordered. |
| Evidence decay and promotion of memories | N.E.K.O `memory/evidence.py` | New signals and columns against "two write paths"; the user already curates. Revisit if stale memories become a complaint. |
| Silence remarks from an idle clock | OpenAmika `tests/test_silence_clock.py` | Needs a timer on silence; the follow-up rule and the initiative setting cover the intent. |
| Always-on voice detection, vowel visemes from the audio | airi `packages/stage-ui/src/libs/audio/vad.ts`, `composables/vrm/lip-sync.ts` | A resident model and echo handling; audio is played in Rust, so visemes need a new path for little gain. (M17 varies the mouth's vowel shape without analysing the audio.) |
| Playback manager, model instance cache | airi `managers/playback-manager.ts`, `vrm-instance-cache.ts` | One voice and one model at a time. |
| Settings interface generated from a schema | Sentient `sentient/config/schema.py`, moltis `crates/config/src/schema.rs` | Loses control over wording and accessibility of hand-written sections. |
| Undo window for agent actions | Sentient `sentient/agent/undo.py` | Needs an inverse per operation; approvals cover the risk. |
| Taskbar walking | Mate-Engine `AvatarTaskbarController.cs` | Restricted license, and locomotion needs authored animation. Different reactions by where the character is touched could reuse the existing hit test, if ever wanted. (Sitting on windows moved to the owner's table above.) |
| Wayland click-through | companion-desktop `src-tauri/src/click_through.rs` | Not Windows. |

## Tasks
Ids are local to this plan. `[P]` marks tasks that can run beside others; groups A, B and D1 own
disjoint paths.

| Id | Task | Needs | Owns | Done when |
|---|---|---|---|---|
| T1 | A1 loop detection. **Done 2026-12-02** | | `agent/mod.rs`, `agent/resilience_tests.rs` | A stub model repeating one failing call gets the note on the second failure and is stopped after the third; a success or other arguments reset the count. Verified by test |
| T2 | A2 argument check and coercion. **Done 2026-12-02** | T1 | `agent/mod.rs`, new `agent/args.rs` | Missing field, wrong type and "5" for 5 each covered by a test; every registered tool schema passes the check. Verified by test |
| T3 | A3 one retry when the connection fails. **Done 2026-12-02** | T2 | `agent/mod.rs`, `agent/provider.rs` (stub only) | Stub: failure then success gives one reply; a second failure, a refusal, and a failure after text was shown are not retried. Verified by test. Cancelling during the wait is in the code and has no test |
| T4 | B1 back-off, B2 "said recently" `[P]` | owner agrees; SPEC line | `ext/automations.rs`, `ext/automations_tests.rs` | With an explicit clock: two unanswered remarks double the wait, four silence, a user message clears; the reason is listed |
| T5 | D1 timer at rest `[P]` | | `src/avatar/VrmAvatar.tsx`, `src/avatar/OrbAvatar.tsx` | `measure-idle.ps1` median over five runs lower than before on the same machine, recorded beside the result; wake-up on pointer within one rest tick |
| T6 | C1 budgeted prompt | | `context.rs`, `ext/mod.rs`, `memory.rs`, `persona.rs` | Tests: persona and ground rules survive any budget; sections drop in the stated order; today's prompts are unchanged under the default budget |
| T7 | C3 example of speech | T6; owner agrees | `persona.rs`, `src/config/CharacterSections.tsx` | Preview shows the effect; plain mode ignores it |
| T8 | C2 relevant module context | T6 | `ext/*.rs` `context` | A running focus session is always present; an unrelated question carries no habit list; live check that the character still answers about state by using its tools |
| T9 | D2 mood per sentence | | `voice/mod.rs`, `voice/engine.rs`, `agent/mod.rs`, `presentation.rs` | Test: two sentences with different moods set the state at each sentence's start; text-only replies unchanged |
| T10 | D3 eye movement | T5 | `src/avatar/VrmAvatar.tsx` | Seen in the dev build; idle measurement not worse than T5 |
| T11 | E1 allow for this chat | owner agrees; SPEC line | `capability.rs`, `approval.rs`, `src/main/Conversations.tsx` | Tests: a destructive operation and `plan.propose` always ask; the allowance ends with the chat and with a restart |
| T12 | E2 interrupted jobs | | `jobs.rs`, a migration | A job running at a forced stop is listed as interrupted at the next start |

## Integration order and checkpoints
T1 to T3 as one branch, `pnpm verify` green after each. T4 and T5 on their own branches at any
time. T6 before T7 and T8. Each group ends with its live check in the dev build and a row in
[../ACCEPTANCE.md](../ACCEPTANCE.md) where a scenario is touched.

## Verification
- A: `StubProvider` tests as listed; one live turn against a small local model with a deliberately
  wrong argument, reported separately as a live check.
- B: explicit clock in `automations_tests.rs`; S-scenarios on initiative re-run once SPEC is changed.
- C: prompt tests beside `agent/tool_tests.rs`; a live chat long enough to hit the budget.
- D: `scripts/measure-idle.ps1` before and after on the release build, environment recorded;
  motion and feel are `Check: human`.

## Licenses
Before adapting code from a reference, read its `LICENSE` at the pinned commit. moltis, airi,
OpenAmika and companion-desktop are MIT; N.E.K.O is Apache-2.0 (keep its notice if code or
constants are ported). SillyTavern and Sentient are AGPL-3.0 and Mate-Engine is source-available:
ideas only, written fresh. Every task above can be done as a fresh implementation in this
repository's own style; none needs a new dependency.

## Open questions and risks
- Group A is verified by tests with the scripted provider only (`pnpm verify`, 168 Rust tests).
  Not verified against a live model: that a real model heeds the note about a repeated call, and
  how often conversion of arguments is needed with the owner's models.
- The tool schemas use only `type`, `properties`, `required`, `enum` and `items`, and all pass
  the check (tested). A schema that states a field as required while its operation tolerates
  leaving it out would now be refused earlier, with a clear message; none was found.
- A rule's remark is an ordinary reply in the latest conversation (`automations.rs`, around
  l. 885). Whether a prompted turn's reply can be told apart from an asked-for one in the messages
  table was not checked; B2 may need a marker on the message.
- How large is module context today? Not measured; C1's default budget must be set from a real
  prompt so that nothing changes on the day it lands.
- Whether WebView2 slows a timer in a hidden or covered window enough to matter for D1's wake-up.
- B and E1 change what the specification promises; they stay proposed until the owner agrees.
- What each reference really does beyond the named symbols was read, not run; treat details as
  reported.
