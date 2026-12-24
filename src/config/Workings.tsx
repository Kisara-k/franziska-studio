// C15 Workings: what the character remembered or wrote before, and what recent replies were
// given and ran. Each entry leads to where the thing itself is changed.
import { ChevronDown, ChevronRight, Trash2 } from "lucide-react";
import { type ReactNode, useEffect, useState } from "react";
import { nav } from "../app/nav";
import { errorText, op, useQuery } from "../core/api";
import { Confirm, Notice, formatTime } from "../design/ui";

interface HistoryEntry {
  id: number;
  at: string;
  kind: "memory" | "profile" | "topic" | "journal";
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

const KIND = {
  memory: { label: "Memory", page: "P11" },
  profile: { label: "Profile", page: "P11" },
  topic: { label: "Topic", page: "P11" },
  journal: { label: "Journal entry", page: "P07" },
};
// A finished reply is the ordinary case and gets no mark.
const STATUS = {
  running: { label: "Replying", tone: "info" },
  complete: null,
  failed: { label: "Failed", tone: "danger" },
  cancelled: { label: "Stopped", tone: "warn" },
} as const;
/** Where what an operation touched is looked at and changed, by the operation's prefix. */
const MANAGED_IN: Record<string, { page: string; label: string }> = {
  memory: { page: "P11", label: "Personal Memory" },
  topic: { page: "P11", label: "Personal Memory" },
  automation: { page: "P12", label: "Automations" },
  task: { page: "P05", label: "Tasks" },
  plan: { page: "P04", label: "Planner" },
  habit: { page: "P06", label: "Habits" },
  journal: { page: "P07", label: "Reflection" },
  goal: { page: "P08", label: "Goals" },
};

export function Workings() {
  return (
    <>
      <div className="page-head">
        <div>
          <h1>Workings</h1>
          <p className="hint">For looking into what the character did. It sees none of this itself.</p>
        </div>
      </div>
      <MemoryHistory />
      <Replies />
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
      <div className="row">
        <h2 className="grow">Memory history</h2>
        {entries.length > 0 && (
          <button className="btn small ghost" onClick={() => setErasing("all")}>
            Erase all
          </button>
        )}
      </div>
      {error && <Notice tone="danger">{error}</Notice>}
      {entries.length === 0 && (
        <p className="hint">Earlier wording appears here when something remembered is replaced or removed.</p>
      )}
      <div className="records">
        {entries.map((e) => (
          <div className="record" key={e.id}>
            <div className="grow workings-body">
              <div className="record-meta workings-meta">
                <span className="badge">{KIND[e.kind].label}</span>
                <span>{e.change === "removed" ? "Removed" : "Replaced"}</span>
                <span>{formatTime(e.at)}</span>
                {e.label && <span className="truncate">{e.label}</span>}
              </div>
              <div className="selectable workings-text">
                <div className={e.now === null ? undefined : "workings-old"}>{e.text || "(empty)"}</div>
                {e.now !== null && <div>{e.now}</div>}
              </div>
            </div>
            <div className="record-actions">
              {e.now !== null && (
                <button className="btn small ghost" onClick={() => nav.openMain(KIND[e.kind].page)}>
                  Open
                </button>
              )}
              <button
                className="btn small icon"
                aria-label={`Erase the entry of ${formatTime(e.at)} from the history`}
                title="Erase from history"
                onClick={() => setErasing(e)}
              >
                <Trash2 aria-hidden />
              </button>
            </div>
          </div>
        ))}
      </div>
      {erasing && (
        <Confirm
          title={erasing === "all" ? "Erase the whole history?" : "Erase this entry?"}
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
          Only the earlier wording is erased. What is remembered now, and what was removed, stays as it is.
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
      <p className="hint">The last 20, kept until the application closes and never saved.</p>
      <div className="records">
        {list.map((r) => {
          const expanded = open === r.message_id;
          const status = STATUS[r.status];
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
                  {status && <span className={`badge ${status.tone}`}>{status.label}</span>}
                  {r.operations > 0 && (
                    <span>
                      {r.operations} operation{r.operations === 1 ? "" : "s"}
                    </span>
                  )}
                  <span>{formatTime(r.at)}</span>
                </span>
              </button>
              {expanded && <ReplyDetail summary={r} />}
            </div>
          );
        })}
      </div>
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

  if (error) return <p className="hint problem workings-detail">{error}</p>;
  if (!trace) return null;
  return (
    <div className="workings-detail">
      {trace.operations.map((o, i) => {
        const managed = MANAGED_IN[o.tool.split("_")[0]];
        return (
          <Part
            key={`o${i}`}
            name={o.result.ok === false ? "Failed" : "Ran"}
            alert={o.result.ok === false}
            preview={<span className="mono">{o.tool}</span>}
            action={
              managed && (
                <button className="linkbtn" onClick={() => nav.openMain(managed.page)}>
                  {managed.label}
                </button>
              )
            }
            body={`input\n${pretty(o.input)}\n\nresult\n${pretty(o.result)}`}
          />
        );
      })}
      {trace.messages.map((m, i) => (
        <Part key={`m${i}`} name={`Given: ${m.role}`} preview={preview(text(m))} body={text(m)} />
      ))}
      {trace.tools.length > 0 && (
        <Part name="Tools offered" preview={String(trace.tools.length)} body={trace.tools.join("\n")} />
      )}
      <button className="linkbtn" onClick={() => nav.openMain("P03", summary.thread_id)}>
        Open the conversation
      </button>
    </div>
  );
}

/** One line that opens to its full text. */
function Part(props: {
  name: string;
  preview: ReactNode;
  body: string;
  alert?: boolean;
  action?: ReactNode;
}) {
  return (
    <details>
      <summary>
        <span className={props.alert ? "workings-alert" : undefined}>{props.name}</span>
        <span className="truncate grow">{props.preview}</span>
        {props.action}
      </summary>
      <pre className="selectable">{props.body}</pre>
    </details>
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

function preview(value: string): string {
  return value.replace(/\s+/g, " ").slice(0, 160);
}
