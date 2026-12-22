# A Claude engine for demanding actions, through the subscription

Researched 2026-12-07. Status: a possible direction, not adopted (see [README.md](README.md)).
Overtaken in part on 2026-12-22: the single engine described under "The idea" is gone, and every
task now runs on a preset of the shared models library, where Claude through Claude Code is one of
three providers (R20; [record](../history/records/2026-12-22-models-through-the-shared-library.md)).
The rest of this note is kept as it was researched.

## The idea

Today every agent run goes through one engine: the Rust loop with an OpenAI-compatible provider
(D5 in [ARCHITECTURE.md](../ARCHITECTURE.md)), pointed at a local model, OpenRouter or any other
endpoint. The direction adds a second engine for demanding work only: multi-step tasks, planning,
research and reasoning over long material. That engine is Claude, reached through the owner's
Claude subscription by running Claude Code (directly or through the Claude Agent SDK). Conversation
stays on the existing engine; a Claude model brings nothing there that justifies its cost and
latency.

The choice is made per action, while the application runs: an action is set to the native engine,
to Claude, or to ask. The native model can also hand a task over to Claude through an operation
that needs approval, so a cheap model stays the everyday brain and escalates what it cannot do.

This matches the routing pattern in Anthropic's agent guidance: send easy and common requests to
smaller, cheaper models and hard ones to more capable models, and add complexity only when it pays
([Building effective agents](https://www.anthropic.com/engineering/building-effective-agents)).

## Using the subscription: what is allowed

Verified in [Legal and compliance](https://code.claude.com/docs/en/legal-and-compliance):

- Allowed: the plans' usage limits "assume ordinary, individual usage of Claude Code and the Agent
  SDK". Running the official, unmodified Claude Code program or Agent SDK, signed in with the
  owner's own account, for the owner, fits that.
- Not allowed: routing requests "through Free, Pro, Max, or Ultra plan credentials" in anything else,
  or collecting and passing on Claude.ai tokens. A proxy that turns the subscription into an
  OpenAI-compatible endpoint (the way CLIProxyAPI is used for the current test model) is exactly
  this case. Anthropic made the rule explicit in February 2026; secondary reports describe accounts
  being blocked (reported, [The Register](https://www.theregister.com/2026/02/20/anthropic_clarifies_ban_third_party_claude_access)).
- Not allowed: offering Claude login to other people inside an application. While Franziska has one
  user this does not arise. If it is ever distributed, the owner's login must not ship with it.
- Usage counts against the plan. A separate monthly Agent SDK credit was announced for 2026-06-15;
  a support article snippet says the change is paused (reported, status unclear:
  [support article](https://support.claude.com/en/articles/15036540-use-the-claude-agent-sdk-with-your-claude-plan)).

## How Claude Code and the Agent SDK work

Verified in the [Agent SDK overview](https://code.claude.com/docs/en/agent-sdk/overview) and
[hosting](https://code.claude.com/docs/en/agent-sdk/hosting):

- The Agent SDK (TypeScript and Python) runs the Claude Code program as a subprocess and talks to
  it over stdio. One session is one process. Other languages run the program directly:
  `claude -p "..." --output-format stream-json`.
- Claude Code runs the whole agent loop itself: model call, tool choice, tool execution, result,
  repeat. It brings its own tools, permissions, sessions, context management, subagents and
  adjustable effort. It is an agent, not a single model call, so it cannot sit behind the
  `ChatProvider` trait, which stands for one model response.
- The TypeScript SDK bundles a native Claude Code binary (SDK versions track Claude Code; for
  example SDK 0.3.191 bundles Claude Code 2.1.191). `claude -p` uses the installed program.
- Sign-in: the program uses the local Claude Code login, or a one-year token from
  `claude setup-token` in `CLAUDE_CODE_OAUTH_TOKEN`, which the docs name for "CI pipelines and
  scripts" ([authentication](https://code.claude.com/docs/en/authentication)). `--bare` mode never
  reads OAuth credentials, so it cannot be used with the subscription.
- Output in stream-json: `system`, `assistant` (including `tool_use` blocks), `user` (tool results),
  `stream_event` text deltas with `--include-partial-messages`, and a final `result` with
  `num_turns`, `usage` and `session_id`. Limits per run: `--max-turns`, `--max-budget-usd` (a
  client-side estimate that can overshoot by one response); there is no session timeout by
  default. Model and effort are options (`--model opus`, effort `low` to `max`).
- Startup: a process per run, plus up to `MCP_TIMEOUT` (30 s by default) waiting for MCP servers to
  connect. The SDK can pre-start processes; each costs about 230 to 260 MB. Fine for a task, too
  slow for chat.

## Isolating it from the owner's Claude Code setup

By default the SDK and `claude -p` load the same setup as an interactive session: `~/.claude`
(settings, hooks, CLAUDE.md, skills, agents, commands), the working directory's `.claude/` and
CLAUDE.md files, and local settings
([Claude Code features in the SDK](https://code.claude.com/docs/en/agent-sdk/claude-code-features)).
The owner's personal development instructions and hooks would leak into the character. To keep the
engine specific to Franziska:

| Source | Turn it off | Franziska defines instead |
|---|---|---|
| User, project and local settings, hooks, CLAUDE.md, skills, agents | SDK `settingSources: []`; CLI `--setting-sources` (whether an empty value is accepted is unverified) | Hook callbacks in code (SDK), subagents through `agents`, plugins from a path |
| `~/.claude.json`, session transcripts | `CLAUDE_CONFIG_DIR` set to a folder in the data profile | |
| Auto memory (loads regardless of setting sources) | `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1` | Franziska's own memory, passed as context |
| MCP servers, including claude.ai connectors | `--strict-mcp-config` / `strictMcpConfig: true` (`mcpServers: {}` alone does not block connectors) | Franziska's operations as one MCP server |
| Built-in tools (Bash, Read, Edit, web) | SDK `tools: []` leaves only MCP tools; CLI `--tools` lists the built-ins to keep | Franziska's operations, plus chosen built-ins if wanted |
| System prompt | Without the preset, the SDK uses a minimal prompt | The persona and context from `persona::system_prompt` |

Also: run the process in an empty working folder owned by the data profile, so no project files are
discovered; keep the subscription token in the Windows credential store, where Franziska keeps its
other secrets, and pass it only in the child's environment. The docs warn that the defaults are not
an isolation boundary and that the permission system "is a permission gate, not a sandbox"
([secure deployment](https://code.claude.com/docs/en/agent-sdk/secure-deployment)).

`CLAUDE_CONFIG_DIR` probably moves the login as well, so a token from `setup-token` is the likely
way to sign in there (unverified).

## Where it meets Franziska today

Read in the code on 2026-12-07:

- `agent::drive` (`src-tauri/src/agent/mod.rs`) builds the persona prompt, memory context and the
  last 40 history items in chat-completions form, then loops up to 6 steps. `run_tool_call` checks
  arguments against the schema, skips repeated calls through `op_log`, applies `capability::gate`,
  waits for approval, executes the operation and stores the result as a tool item. The memory-flag
  filter decides which operations are offered in a chat.
- Approvals block inside the loop: `approval::wait` holds a one-shot channel for up to 300 s.
- Reply text passes one sink: the mood filter, voice and the `agent.delta` event to every window.
  Cancellation is a token per thread; one turn runs per thread.
- There is one provider setting (`settings` key `provider`, key in the credential store), used by
  chat, prompted turns, background learning (`learn.rs`) and persona preview. No action chooses
  its own model.
- Nothing outside the application can call the core: the only way in is the Tauri `op` command
  and the `core` event broadcast. `ops::execute_for_thread` sets a thread-local caller thread that
  some handlers read.

## Shape of the direction

```text
action starts ──► engine chosen for this action
                   │
     ┌─────────────┴───────────────┐
     ▼                             ▼
Native engine (today)         Claude engine
drive() + ChatProvider        claude -p (or an SDK sidecar), isolated,
local / OpenRouter / any      subscription login, calls tools over MCP
     │                             │
     └──────────► shared tool path ◄┘
        offer filter · schema check · op_log · gate · approval · execute · store
                          │
               operation registry (unchanged)
```

1. **One shared tool path.** Extract the body of `run_tool_call` into a function both engines call,
   including the offer filter by memory flags and module switches. Without this the Claude route
   would bypass the permission gate and approvals (N2) and the single-operations rule (N10). This
   is the part that makes the duplication of the agent loop safe: the two loops differ, the
   checks do not.
2. **Franziska's operations as an MCP server.** The official Rust SDK `rmcp` supports stdio and
   Streamable HTTP servers (verified in its README; current version not checked). The MCP
   specification asks local servers to bind to 127.0.0.1, validate the `Origin` header against DNS
   rebinding, require an authorization token, and never use the session id as authentication; it
   prefers stdio for local servers
   ([security best practices](https://modelcontextprotocol.io/specification/2025-11-25/basic/security_best_practices),
   [transports](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports)).
   A stdio server would be a small helper process that still has to reach the core, so the simpler
   fit is Streamable HTTP on 127.0.0.1, on a random port, alive only during a run, with a token
   made for that run and bound to one thread. The handler sets the caller thread before executing.
3. **The Claude runner.** Starts the program with the isolation above, `--output-format stream-json
   --include-partial-messages`, Franziska's MCP config, `--model`, effort, `--max-turns` and a
   budget. Text deltas go through the existing reply sink; `tool_use` and results become the usual
   `agent.tool` events and stored tool items; the final result is stored as the assistant's reply.
   Cancelling the turn ends the process.
4. **Approvals stay Franziska's.** Claude Code is allowed to call every Franziska tool
   (`mcp__franziska__*`); the MCP handler runs the shared path, so a held operation simply looks
   like a slow tool call to Claude. If Claude's own built-in tools are allowed (web search, reading a
   work folder), `--permission-prompt-tool` can point at a Franziska MCP tool so those also go
   through the same approval prompt. In `-p` mode a call that needs approval is otherwise denied.
5. **Engine per action.** A setting on the action: native, Claude, or ask, with model, effort and
   limits for Claude. Plus an operation the native engine can call to hand a task to Claude (risk
   class confirm). Every place that resolves a provider today (chat, prompted turns, learning,
   persona preview) would state which engine it may use; learning and preview stay native.
6. **What Claude is given.** A brief, not the stored thread: the task, the persona and memory
   context, and the relevant history summarized. Franziska keeps its own record of the run in its
   usual form.

Two ways to run Claude, compared:

| | `claude -p` from Rust | Agent SDK sidecar (TypeScript) |
|---|---|---|
| Runtime | The installed `claude` program | Node plus the SDK, which bundles the program |
| Permissions | `--permission-prompt-tool` (an MCP tool) | `canUseTool` callback, which may wait indefinitely |
| Sessions | One process per run; `--resume` exists | One long-lived process can serve many turns |
| Fit | Simplest for one task per run | Better if runs become conversations |

For tasks that run once, `claude -p` is the smaller step.

## Tool design for the MCP surface

From [Writing effective tools for agents](https://www.anthropic.com/engineering/writing-tools-for-agents):
fewer, consolidated tools work better than many thin ones; namespace tool names; return only
high-signal information, names rather than ids; keep results small (Claude Code caps MCP output at
about 25,000 tokens by default) and paginate or filter; write error results that say what to do
instead; name parameters precisely (`user_id`, not `user`). The registry's descriptions and schemas
were written for smaller models and may need a review against this before Claude sees them.

## Costs and limits

| Concern | Detail |
|---|---|
| Latency | Process start and MCP connection take seconds per run. Suits tasks, not chat. |
| Two loops | The native 6-step cap and repeated-call guard become `--max-turns` and a budget on Claude's side. Stop behavior differs; safety does not, if the tool path is shared. |
| Approval wait | `MCP_TOOL_TIMEOUT` defaults to about 28 hours, so a 5-minute approval fits. But the idle timeout for network MCP servers defaults to 5 minutes (`CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT`, 30 minutes for stdio), the same as the approval expiry: it needs raising or testing. |
| Context | Claude does not see the stored thread unless it is passed in; mood tags and voice only work if the persona prompt asks for them. |
| Runtime | Needs `claude` installed, or Node for a sidecar; roughly 250 MB per running process. |
| Privacy | Another external destination for memory and context. The deferred disclosure topic in [DEFERRED.md](../DEFERRED.md) would cover it if adopted. |
| Usage | Counts against the owner's plan; personal use only. |
| Size of work | About a milestone: the shared tool path, an MCP module, the runner, settings, the engine selector in the interface and tests. The runner can be tested with a fake `claude` script that prints recorded stream-json. |

## To test first if taken up

1. Whether `--setting-sources` accepts an empty value, or which form loads no sources from the CLI.
2. The input and output contract of `--permission-prompt-tool` (not found in the pages read).
3. Whether a held approval survives the MCP idle timeout, and whether progress notifications reset
   it.
4. Where the login lives under `CLAUDE_CONFIG_DIR`, and whether a `setup-token` token works there.

Version notes from the docs: `--permission-prompt-tool` needs Claude Code 2.1.199 or later;
`--permission-prompts none` 2.1.259; a `-p` run starts in Manual permission mode from 2.1.302.

## Alternatives considered

- **The subscription through a proxy as an OpenAI-compatible endpoint** (CLIProxyAPI or similar):
  no code change, but it is the use the terms forbid.
- **Claude behind the `ChatProvider` trait**: not possible with the subscription; the trait stands
  for one model response and Claude Code runs a whole loop.
- **A shared service in the workspace's `Services/` that serves the subscription to several
  applications**: close to the routing the terms forbid, and the Agent SDK is configured for one
  application's tools and permissions. A shared helper library (start the program, parse the
  stream) would be fine; each application would still run the official program itself.
- **Claude for conversation**: rejected by the owner; the cost and latency are not justified there.

## Sources

- [Legal and compliance](https://code.claude.com/docs/en/legal-and-compliance)
- [Agent SDK overview](https://code.claude.com/docs/en/agent-sdk/overview),
  [Claude Code features in the SDK](https://code.claude.com/docs/en/agent-sdk/claude-code-features),
  [hosting](https://code.claude.com/docs/en/agent-sdk/hosting),
  [secure deployment](https://code.claude.com/docs/en/agent-sdk/secure-deployment),
  [permissions](https://code.claude.com/docs/en/agent-sdk/permissions),
  [MCP in the SDK](https://code.claude.com/docs/en/agent-sdk/mcp),
  [TypeScript reference](https://code.claude.com/docs/en/agent-sdk/typescript)
- [Authentication](https://code.claude.com/docs/en/authentication),
  [headless mode](https://code.claude.com/docs/en/headless),
  [CLI reference](https://code.claude.com/docs/en/cli-reference),
  [MCP in Claude Code](https://code.claude.com/docs/en/mcp),
  [environment variables](https://code.claude.com/docs/en/env-vars)
- [Support: the Agent SDK with your Claude plan](https://support.claude.com/en/articles/15036540-use-the-claude-agent-sdk-with-your-claude-plan)
- [MCP security best practices](https://modelcontextprotocol.io/specification/2025-11-25/basic/security_best_practices),
  [MCP transports](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports),
  [Rust MCP SDK](https://github.com/modelcontextprotocol/rust-sdk)
- [Building effective agents](https://www.anthropic.com/engineering/building-effective-agents),
  [Writing effective tools for agents](https://www.anthropic.com/engineering/writing-tools-for-agents)
- [The Register, 2026-02-20](https://www.theregister.com/2026/02/20/anthropic_clarifies_ban_third_party_claude_access)
