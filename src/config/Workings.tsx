// C15 Workings: what the character remembered or wrote before, and what recent replies were
// given and ran. Inspection only; the records themselves are changed where they live.
import { ChevronDown, ChevronRight, Eye, History, Trash2 } from "lucide-react";
import { useEffect, useState } from "react";
import { nav } from "../app/nav";
import { errorText, op, useQuery } from "../core/api";
import { Confirm, Empty, Notice, formatTime } from "../design/ui";

interface HistoryEntry {
  id: number;
  at: string;
  kind: "memory" | "profile" | "topic" | "journal";
  item_id: string;
  change: "replaced" | "removed";
  label: string;
  text: string;
  now: string | null;
}

interface ReplySummary {
  thread_id: string;
  thread_title: string | null;
  message_id: string;
  at: string;
  status: "running" | "complete" | "failed" | "cancelled";
  operations: number;
}

interface Operation {
  tool: string;
  input: unknown;
  result: { ok?: boolean } & Record<string, unknown>;
}

interface ReplyTrace {
  messages: { role: string; content: unknown; tool_calls?: unknown }[];
  tools: string[];
  operations: Operation[];
}

const KIND_LABEL = { memory: "Memory", profile: "Profile", topic: "Topic", journal: "Journal entry" };
const STATUS = {
  running: { label: "Replying", tone: "info" },
  complete: { label: "Finished", tone: "ok" },
  failed: { label: "Failed", tone: "danger" },
  cancelled: { label: "Stopped", tone: "warning" },
} as const;
const ROLE_LABEL: Record<string, string> = {
  system: "Instructions",
  user: "You",
  assistant: "Character",
  tool: "Operation result",
};

export function Workings() {
  return (
    <>
      <div className="page-head">
        <div>
          <h1>Workings</h1>
          <p className="hint">
            A look inside: what was remembered or written before, and what the character was given for its
            recent replies. The character itself sees none of this.
          </p>
        </div>
      </div>
      <MemoryHistory />
      <Replies />
      <section className="section">
        <h2>Where the rest is</h2>
        <div className="chip-row">
          <button className="btn small" onClick={() => nav.openMain("P11")}>
            Personal Memory
          </button>
          <button className="btn small" onClick={() => nav.openMain("P12")}>
            Automations and their runs
          </button>
          <button className="btn small" onClick={() => nav.openConfig("C14", "memory")}>
            Learning
          </button>
          <button className="btn small" onClick={() => nav.openConfig("C12")}>
            Diagnostics
          </button>
        </div>
      </section>
    </>
  );
}

function MemoryHistory() {
  const history = useQuery<HistoryEntry[]>("history.list", null, [
    "history.changed",
    "memory.changed",
    "topic.changed",
    "journal.changed",
  ]);
  const [erasing, setErasing] = useState<HistoryEntry | "all" | null>(null);
  const [error, setError] = useState<string | null>(null);
  const entries = history.data ?? [];

  return (
    <section className="section" id="memory-history">
      <div className="row workings-head">
        <h2 className="grow">Memory history</h2>
        {entries.length > 0 && (
          <button className="btn small quiet" onClick={() => setErasing("all")}>
            Erase all
          </button>
        )}
      </div>
      <p className="hint">
        Wording that was replaced or removed, newest first, beside what it says now. Kept for memories, the
        profile, topics and journal entries.
      </p>
      {error && <Notice tone="danger">{error}</Notice>}
      {entries.length === 0 ? (
        <Empty icon={<History aria-hidden />} title="Nothing replaced or removed yet">
          An entry appears here when something remembered or written is corrected, replaced or removed.
        </Empty>
      ) : (
        <div className="records">
          {entries.map((e) => (
            <div className="record" key={e.id}>
              <div className="grow workings-body">
                <div className="record-meta workings-meta">
                  <span className="chip">{KIND_LABEL[e.kind]}</span>
                  <span className={`chip ${e.change === "removed" ? "danger" : "info"}`}>
                    {e.change === "removed" ? "Removed" : "Replaced"}
                  </span>
                  {e.label && <span className="truncate">{e.label}</span>}
                  <span>{formatTime(e.at)}</span>
                </div>
                <div className="history-pair">
                  <div className="hint">Before</div>
                  <div className="selectable history-text">{e.text || "(empty)"}</div>
                  <div className="hint">Now</div>
                  <div className={`selectable history-text ${e.now === null ? "muted" : ""}`}>
                    {e.now ?? "Removed"}
                  </div>
                </div>
              </div>
              <div className="record-actions">
                <button
                  className="btn small icon"
                  aria-label={`Erase the earlier wording of this ${KIND_LABEL[e.kind].toLowerCase()} from ${formatTime(e.at)}`}
                  title="Erase from history"
                  onClick={() => setErasing(e)}
                >
                  <Trash2 aria-hidden />
                </button>
              </div>
            </div>
          ))}
        </div>
      )}
      {erasing && (
        <Confirm
          title={erasing === "all" ? "Erase the whole history?" : "Erase this from the history?"}
          confirmLabel="Erase"
          danger
          onClose={() => setErasing(null)}
          onConfirm={() => {
            op("history.erase", erasing === "all" ? { all: true } : { id: erasing.id })
              .then(() => setError(null))
              .catch((e) => setError(errorText(e)));
            setErasing(null);
          }}
        >
          {erasing === "all" ? "Every earlier wording kept here is" : "The earlier wording is"} erased for
          good. What is remembered now does not change, and a removed memory stays removed: Personal Memory
          keeps it in its removed list so that it is not learned again.
        </Confirm>
      )}
    </section>
  );
}

function Replies() {
  const replies = useQuery<ReplySummary[]>("trace.list", null, ["agent.finished", "conversation.changed"]);
  const [open, setOpen] = useState<string | null>(null);
  const list = replies.data ?? [];

  return (
    <section className="section" id="replies">
      <h2>Recent replies</h2>
      <p className="hint">
        What the character was given for each of its last 20 replies and the operations it ran. Kept in memory
        only: nothing is saved, and the list is empty after a restart.
      </p>
      {list.length === 0 ? (
        <Empty icon={<Eye aria-hidden />} title="No replies since the application started">
          Talk to the character and its reply can be looked into here.
        </Empty>
      ) : (
        <div className="records">
          {list.map((r) => {
            const expanded = open === r.message_id;
            const status = STATUS[r.status] ?? STATUS.complete;
            return (
              <div className="record workings-reply" key={r.message_id}>
                <button
                  className="workings-toggle"
                  aria-expanded={expanded}
                  onClick={() => setOpen(expanded ? null : r.message_id)}
                >
                  {expanded ? <ChevronDown aria-hidden /> : <ChevronRight aria-hidden />}
                  <span className="record-title truncate">{r.thread_title || "Conversation"}</span>
                  <span className="record-meta workings-meta">
                    <span className={`chip ${status.tone}`}>{status.label}</span>
                    <span>
                      {r.operations === 0
                        ? "No operations"
                        : `${r.operations} operation${r.operations === 1 ? "" : "s"}`}
                    </span>
                    <span>{formatTime(r.at)}</span>
                  </span>
                </button>
                {expanded && <ReplyDetail summary={r} />}
              </div>
            );
          })}
        </div>
      )}
    </section>
  );
}

function ReplyDetail({ summary }: { summary: ReplySummary }) {
  const [trace, setTrace] = useState<ReplyTrace | null>(null);
  const [error, setError] = useState<string | null>(null);
  // Read again when the reply ends or runs another operation.
  useEffect(() => {
    let current = true;
    op<ReplyTrace>("trace.get", { message_id: summary.message_id })
      .then((t) => current && setTrace(t))
      .catch((e) => current && setError(errorText(e)));
    return () => {
      current = false;
    };
  }, [summary.message_id, summary.status, summary.operations]);

  if (error) return <Notice tone="warning">This reply is no longer kept. {error}</Notice>;
  if (!trace) return null;
  return (
    <div className="workings-detail">
      <h3>Operations it ran</h3>
      {trace.operations.length === 0 && <p className="hint">None.</p>}
      {trace.operations.map((o, i) => (
        <div className="workings-block" key={i}>
          <div className="record-meta workings-meta">
            <span className="mono">{o.tool}</span>
            <span className={`chip ${o.result.ok === false ? "danger" : "ok"}`}>
              {o.result.ok === false ? "Failed" : "Done"}
            </span>
          </div>
          <div className="history-pair">
            <div className="hint">Input</div>
            <pre className="selectable workings-pre">{pretty(o.input)}</pre>
            <div className="hint">Result</div>
            <pre className="selectable workings-pre">{pretty(o.result)}</pre>
          </div>
        </div>
      ))}

      <h3>What it was given</h3>
      <p className="hint">
        {trace.messages.length} parts, in the order they were sent.
        {trace.tools.length > 0 ? ` Offered ${trace.tools.length} tools.` : " No tools were offered."}
      </p>
      {trace.messages.map((m, i) => (
        <details className="workings-block" key={i} open={i === 0 && trace.messages.length === 1}>
          <summary>
            <span>{ROLE_LABEL[m.role] ?? m.role}</span>
            <span className="hint truncate">{preview(m)}</span>
          </summary>
          <pre className="selectable workings-pre">{text(m)}</pre>
        </details>
      ))}
      {trace.tools.length > 0 && (
        <details className="workings-block">
          <summary>
            <span>Tools offered</span>
            <span className="hint">{trace.tools.length}</span>
          </summary>
          <div className="chip-row workings-tools">
            {trace.tools.map((t) => (
              <span className="chip mono" key={t}>
                {t}
              </span>
            ))}
          </div>
        </details>
      )}
      <div className="row">
        <button className="btn small" onClick={() => nav.openMain("P03", summary.thread_id)}>
          Open the conversation
        </button>
      </div>
    </div>
  );
}

function pretty(value: unknown): string {
  return typeof value === "string" ? value : JSON.stringify(value, null, 2);
}

function text(m: { content: unknown; tool_calls?: unknown }): string {
  if (typeof m.content === "string" && m.content) return m.content;
  if (m.tool_calls) return pretty(m.tool_calls);
  return m.content == null ? "(nothing)" : pretty(m.content);
}

function preview(m: { content: unknown; tool_calls?: unknown }): string {
  return text(m).replace(/\s+/g, " ").slice(0, 120);
}
