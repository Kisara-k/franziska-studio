// P03 Conversations: the general agent workspace. Threads, the open thread with tool
// results and status, and the composer.
import {
  ArrowLeft,
  Check,
  CircleAlert,
  Hourglass,
  Lock,
  MessageSquarePlus,
  MessagesSquare,
  Pencil,
  SendHorizontal,
  SlidersHorizontal,
  Square,
  Trash2,
} from "lucide-react";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { nav, useView } from "../app/nav";
import { errorText, op, useEvent, useQuery } from "../core/api";
import {
  type Message,
  type Thread,
  type ThreadSummary,
  useActiveTurns,
  useProviderStatus,
} from "../core/state";
import { Confirm, Dialog, Empty, Notice, Toggle, formatTime } from "../design/ui";
import { Markdown } from "../design/Markdown";
import { plainText } from "../design/mdparse";
import { ComposerExtras, VoiceNotice } from "./ComposerExtras";
import "./main.css";

interface View extends Record<string, unknown> {
  item: string | null;
  drafts: Record<string, string>;
  showList: boolean;
}

export function Conversations() {
  const [view, setView] = useView<View>("P03", { item: null, drafts: {}, showList: false });
  const threads = useQuery<ThreadSummary[]>("thread.list", null, ["conversation.changed"]);
  const thread = useQuery<Thread>(view.item ? "thread.get" : null, { id: view.item }, [
    "conversation.changed",
  ]);
  const turns = useActiveTurns().data ?? [];
  const provider = useProviderStatus().data;
  const [live, setLive] = useState<Record<string, string>>({});
  const [error, setError] = useState<string | null>(null);
  const [renaming, setRenaming] = useState<ThreadSummary | null>(null);
  const [deleting, setDeleting] = useState<ThreadSummary | null>(null);
  const [filter, setFilter] = useState("");
  const needle = filter.trim().toLowerCase();
  const shownThreads = (threads.data ?? []).filter(
    (t) => !needle || `${t.title}\n${t.preview ?? ""}`.toLowerCase().includes(needle),
  );
  const newChatsUpdate =
    useQuery<{ new_chats_update: boolean }>("settings.get", { key: "memory" }, ["settings.changed"]).data
      ?.new_chats_update ?? true;

  // Text of replies in progress: seeded from the core, then fed by deltas.
  useEffect(() => {
    setLive((prev) => {
      const next: Record<string, string> = {};
      for (const t of turns)
        next[t.message_id] = (prev[t.message_id]?.length ?? 0) > t.text.length ? prev[t.message_id] : t.text;
      return next;
    });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [JSON.stringify(turns.map((t) => t.message_id))]);
  useEvent("agent.delta", (p: { message_id: string; text: string }) =>
    setLive((prev) => ({ ...prev, [p.message_id]: (prev[p.message_id] ?? "") + p.text })),
  );

  // An open thread that was deleted elsewhere is closed here.
  useEffect(() => {
    if (view.item && thread.error) setView({ item: null });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [thread.error]);

  const draftKey = view.item ?? "new";
  const draft = view.drafts[draftKey] ?? "";
  const setDraft = (text: string) => setView({ drafts: { ...view.drafts, [draftKey]: text } });
  const busy = !!view.item && turns.some((t) => t.thread_id === view.item);

  // Something said by voice into a new conversation opens that conversation here.
  useEvent("voice.transcript", () => {
    if (view.item) return;
    window.setTimeout(async () => {
      const list = await op<ThreadSummary[]>("thread.list").catch(() => []);
      if (list[0] && !nav.get().views.P03?.item) setView({ item: list[0].id });
    }, 200);
  });

  async function send(text: string, modality?: string) {
    if (!text.trim() || busy) return;
    setError(null);
    try {
      const result = await op<{ thread_id: string }>("conversation.send", {
        thread_id: view.item,
        text,
        modality,
      });
      const drafts = { ...view.drafts };
      delete drafts[draftKey];
      setView({ item: result.thread_id, drafts, showList: false });
    } catch (e) {
      setError(errorText(e));
    }
  }

  const current = view.item ? thread.data : undefined;
  const isPrivate = current?.mode === "private";
  // The one memory switch of the chat in view. Before the first message there is no chat
  // yet, so switching creates it.
  const memoryChecked = current ? (isPrivate ? current.use_memory : current.memory_writes) : newChatsUpdate;
  async function setMemory(on: boolean) {
    setError(null);
    try {
      const id = view.item ?? (await op<Thread>("thread.create", { mode: "normal" })).id;
      await op("thread.set_memory", { id, on });
      if (!view.item) setView({ item: id });
    } catch (e) {
      setError(errorText(e));
    }
  }
  async function newPrivate() {
    setError(null);
    try {
      const created = await op<Thread>("thread.create", { mode: "private" });
      setView({ item: created.id, showList: false });
    } catch (e) {
      setError(errorText(e));
    }
  }
  return (
    <div className={`conv ${view.showList ? "show-list" : ""}`}>
      <aside className="conv-list" aria-label="Conversations">
        <div className="head">
          <h3>Conversations</h3>
          <span className="row" style={{ gap: 4 }}>
            <button
              className="btn quiet small icon"
              onClick={newPrivate}
              aria-label="New private chat"
              title="New private chat: not saved to memory, not found from other chats"
            >
              <Lock aria-hidden />
            </button>
            <button
              className="btn small"
              onClick={() => setView({ item: null, showList: false })}
              title="Start a new conversation"
            >
              <MessageSquarePlus aria-hidden /> New
            </button>
          </span>
        </div>
        {(threads.data ?? []).length > 5 && (
          <input
            className="input"
            type="search"
            aria-label="Filter conversations"
            placeholder="Filter by title or last message"
            value={filter}
            onChange={(e) => setFilter(e.target.value)}
            style={{ marginBottom: 6 }}
          />
        )}
        <div className="items">
          {shownThreads.length === 0 && filter && (
            <div className="hint" style={{ padding: 8 }}>
              No conversation matches "{filter}".
            </div>
          )}
          {shownThreads.map((t) => (
            <div key={t.id} className="thread-row" data-current={t.id === view.item}>
              <button
                className="open"
                aria-current={t.id === view.item ? "true" : undefined}
                onClick={() => setView({ item: t.id, showList: false })}
              >
                <span className="title truncate">
                  {t.mode === "private" && <Lock className="thread-lock" aria-label="Private chat" />}
                  {t.title}
                </span>
                <span className="preview truncate">
                  {t.preview ? plainText(t.preview) : "No messages yet"}
                </span>
              </button>
              <span className="row-actions">
                <button
                  className="btn quiet small icon"
                  aria-label={`Rename ${t.title}`}
                  title="Rename"
                  onClick={() => setRenaming(t)}
                >
                  <Pencil aria-hidden />
                </button>
                <button
                  className="btn quiet small icon"
                  aria-label={`Delete ${t.title}`}
                  title="Delete"
                  onClick={() => setDeleting(t)}
                >
                  <Trash2 aria-hidden />
                </button>
              </span>
            </div>
          ))}
          {threads.data?.length === 0 && (
            <div className="hint" style={{ padding: 8 }}>
              Nothing yet. Say hello.
            </div>
          )}
        </div>
      </aside>

      <section className="thread" aria-label="Conversation">
        <div className="thread-head">
          <button
            className="btn quiet small icon only-narrow"
            aria-label="Show conversations"
            onClick={() => setView({ showList: true })}
          >
            <ArrowLeft aria-hidden />
          </button>
          <span className="title truncate">{current?.title ?? "New conversation"}</span>
          {isPrivate && (
            <span className="chip info">
              <Lock aria-hidden /> Private
            </span>
          )}
          <span className="grow" />
          <label
            className="memory-switch"
            title={
              isPrivate
                ? "On: this chat can use what is remembered and refer to other chats. It never adds to memory."
                : "On: this chat can add to long-term memory. Off: nothing from it is remembered. Other chats can still refer to it either way."
            }
          >
            <span>{isPrivate ? "Use memory" : "Memory"}</span>
            <Toggle
              label={isPrivate ? "Use memory in this chat" : "Update memory from this chat"}
              checked={memoryChecked}
              onChange={setMemory}
            />
          </label>
          {provider && (
            <button
              className="btn quiet small"
              onClick={() => nav.openConfig("C05")}
              title="Model connection"
            >
              {provider.configured ? provider.model : "No model"}
            </button>
          )}
          <button
            className="btn quiet small icon"
            aria-label="Personality and behaviour"
            title="Personality and behaviour"
            onClick={() => nav.openConfig("C03")}
          >
            <SlidersHorizontal aria-hidden />
          </button>
        </div>

        {isPrivate && (
          <div className="private-banner" role="note">
            <Lock aria-hidden />
            <span>
              Private chat. Nothing here is added to memory and no other chat can refer to it. It stays in
              this list until you delete it.
            </span>
          </div>
        )}
        <ThreadItems thread={current} live={live} />

        <div className="composer">
          <div className="composer-inner">
            {provider && !provider.configured && (
              <Notice
                tone="warning"
                action={
                  <button className="btn small" onClick={() => nav.openConfig("C05")}>
                    Open AI Providers
                  </button>
                }
              >
                The character is unavailable: no model is configured.
              </Notice>
            )}
            {error && <Notice tone="danger">{error}</Notice>}
            <VoiceNotice />
            <Composer
              value={draft}
              onChange={setDraft}
              busy={busy}
              disabled={!provider?.configured}
              onSend={() => send(draft)}
              onStop={() => view.item && op("conversation.cancel", { thread_id: view.item })}
              extras={<ComposerExtras disabled={!provider?.configured || busy} />}
            />
          </div>
        </div>
      </section>

      {renaming && <RenameDialog thread={renaming} onClose={() => setRenaming(null)} />}
      {deleting && (
        <Confirm
          title="Delete this conversation?"
          confirmLabel="Delete"
          danger
          onClose={() => setDeleting(null)}
          onConfirm={async () => {
            const id = deleting.id;
            setDeleting(null);
            try {
              await op("thread.delete", { id });
              if (view.item === id) setView({ item: null });
            } catch (e) {
              setError(errorText(e));
            }
          }}
        >
          "{deleting.title}" and all of its messages are removed. This cannot be undone.
        </Confirm>
      )}
    </div>
  );
}

function RenameDialog(props: { thread: ThreadSummary; onClose: () => void }) {
  const [title, setTitle] = useState(props.thread.title);
  const save = async () => {
    if (title.trim()) await op("thread.rename", { id: props.thread.id, title });
    props.onClose();
  };
  return (
    <Dialog
      title="Rename conversation"
      onClose={props.onClose}
      actions={
        <>
          <button className="btn" onClick={props.onClose}>
            Cancel
          </button>
          <button className="btn primary" onClick={save} disabled={!title.trim()}>
            Rename
          </button>
        </>
      }
    >
      <input className="input" aria-label="Title" value={title} onChange={(e) => setTitle(e.target.value)} />
    </Dialog>
  );
}

function ThreadItems({ thread, live }: { thread: Thread | undefined; live: Record<string, string> }) {
  const scroller = useRef<HTMLDivElement>(null);
  const pinned = useRef(true);
  const liveSize = Object.values(live).reduce((n, t) => n + t.length, 0);
  // Follow new text only while the reader is at the bottom.
  useLayoutEffect(() => {
    const el = scroller.current;
    if (el && pinned.current) el.scrollTop = el.scrollHeight;
  }, [thread?.messages.length, liveSize, thread?.id]);
  useEffect(() => {
    pinned.current = true;
  }, [thread?.id]);

  return (
    <div
      className="thread-scroll"
      ref={scroller}
      onScroll={(e) => {
        const el = e.currentTarget;
        pinned.current = el.scrollHeight - el.scrollTop - el.clientHeight < 60;
      }}
    >
      {!thread || thread.messages.length === 0 ? (
        <Empty icon={<MessagesSquare aria-hidden />} title="Start a conversation" />
      ) : (
        <div className="thread-items" aria-live="polite">
          {thread.messages.map((m) => (
            <Item key={m.id} message={m} liveText={live[m.id]} />
          ))}
        </div>
      )}
    </div>
  );
}

function Item({ message: m, liveText }: { message: Message; liveText: string | undefined }) {
  if (m.role === "user") {
    return <div className="msg user selectable">{m.content}</div>;
  }
  if (m.role === "tool") return <ToolRow message={m} />;
  const streaming = m.status === "streaming";
  const text = streaming ? (liveText ?? "") : m.content;
  const error = m.meta?.error as { code: string; message: string } | undefined;
  return (
    <div className="msg assistant">
      {text && <Markdown text={text} />}
      {streaming &&
        (text ? <span className="cursor" aria-hidden /> : <span className="hint">Thinking...</span>)}
      {m.status === "cancelled" && (
        <div className="msg-meta">
          <span className="chip">Stopped</span>
          {error?.code === "interrupted" && <span>{error.message}</span>}
        </div>
      )}
      {m.status === "failed" && (
        <Notice
          tone="danger"
          action={
            error?.code === "provider_unavailable" ? (
              <button className="btn small" onClick={() => nav.openConfig("C05")}>
                Open AI Providers
              </button>
            ) : undefined
          }
        >
          No reply: {error?.message ?? "the request failed."}
        </Notice>
      )}
    </div>
  );
}

/** The actual result of an operation the character ran, shown apart from what it says. */
function ToolRow({ message: m }: { message: Message }) {
  const meta = m.meta ?? {};
  const pending = m.status === "pending";
  const awaiting = pending && !!meta.approval_id;
  const ok = meta.ok === true;
  let detail = "";
  try {
    const parsed = m.content ? JSON.parse(m.content) : null;
    if (parsed && !parsed.ok) detail = parsed.error ?? "";
  } catch {
    detail = "";
  }
  const label = opLabel(String(meta.op ?? meta.tool ?? "operation"));
  const Icon = pending ? Hourglass : ok ? Check : CircleAlert;
  return (
    <div className={`toolrow ${pending ? "pending" : ok ? "ok" : "fail"}`}>
      <Icon aria-hidden />
      <div className="grow">
        <div>
          <span className="what">{label}</span>
          <span>
            {awaiting
              ? ": needs your approval"
              : pending
                ? ": running"
                : ok
                  ? ": done"
                  : meta.declined
                    ? ": not done"
                    : ": failed"}
          </span>
        </div>
        {awaiting && <div className="detail selectable">{String(meta.summary ?? "")}</div>}
        {detail && <div className="detail selectable">{detail}</div>}
        {awaiting && (
          <div className="row" style={{ marginTop: 6 }}>
            <button
              className="btn small primary"
              onClick={() => op("approval.decide", { id: meta.approval_id, approve: true }).catch(() => {})}
            >
              Approve
            </button>
            <button
              className="btn small"
              onClick={() => op("approval.decide", { id: meta.approval_id, approve: false }).catch(() => {})}
            >
              Decline
            </button>
          </div>
        )}
      </div>
      <span className="hint">{formatTime(m.created_at)}</span>
    </div>
  );
}

/** What each operation the character can run is called in a conversation. */
const OP_LABELS: Record<string, string> = {
  "activity.recent": "Look at recent activity",
  "checkin.list": "Look at check-ins",
  "checkin.outcome": "Record what was tried",
  "checkin.record": "Record a check-in",
  "checkin.what_helped": "Look at what helped before",
  "focus.current": "Check the focus session",
  "focus.pause": "Pause the focus session",
  "focus.resume": "Resume the focus session",
  "focus.start": "Start a focus session",
  "focus.stop": "Stop the focus session",
  "goal.list": "Look at goals",
  "goal.save": "Save a goal",
  "habit.list": "Look at habits",
  "habit.log": "Record a habit",
  "habit.save": "Save a habit",
  "journal.read": "Read the journal",
  "journal.write": "Save a journal entry",
  "memory.remember": "Remember",
  "memory.search": "Look in memory",
  "memory.search_chats": "Search earlier conversations",
  "plan.day": "Look at the day's plan",
  "plan.next": "Work out what is next",
  "plan.propose": "Change the plan",
  "plan.week": "Look at the week's plan",
  "reminder.cancel": "Cancel a reminder",
  "reminder.create": "Set a reminder",
  "reminder.list": "Look at reminders",
  "review.summary": "Look at the review",
  "task.complete": "Complete a task",
  "task.create": "Create a task",
  "task.create_many": "Save several tasks",
  "task.delete": "Delete a task",
  "task.list": "Look at tasks",
  "task.reopen": "Reopen a task",
  "task.update": "Change a task",
  "topic.note": "Note an ongoing topic",
};

/** The label of an operation; one without a label of its own reads "Create task". */
function opLabel(name: string): string {
  if (OP_LABELS[name]) return OP_LABELS[name];
  const [noun, verb] = name.split(".");
  if (!verb) return name;
  const text = `${verb.replace(/_/g, " ")} ${noun}`;
  return text.charAt(0).toUpperCase() + text.slice(1);
}

export function Composer(props: {
  value: string;
  onChange: (text: string) => void;
  onSend: () => void;
  onStop: () => void;
  busy: boolean;
  disabled: boolean;
  extras?: React.ReactNode;
}) {
  const ref = useRef<HTMLTextAreaElement>(null);
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    el.style.height = "auto";
    el.style.height = `${Math.min(el.scrollHeight, 180)}px`;
  }, [props.value]);
  return (
    <div className="composer-bar">
      <textarea
        ref={ref}
        rows={1}
        aria-label="Message to the character"
        placeholder="Say something..."
        value={props.value}
        onChange={(e) => props.onChange(e.target.value)}
        onKeyDown={(e) => {
          // Enter that confirms an input-method composition is not a send.
          if (e.key === "Enter" && !e.shiftKey && !e.nativeEvent.isComposing) {
            e.preventDefault();
            if (!props.disabled) props.onSend();
          }
        }}
      />
      {props.extras}
      {props.busy ? (
        <button className="btn" onClick={props.onStop} title="Stop this reply">
          <Square aria-hidden /> Stop
        </button>
      ) : (
        <button
          className="btn primary icon"
          aria-label="Send"
          title="Send (Enter)"
          disabled={props.disabled || !props.value.trim()}
          onClick={props.onSend}
        >
          <SendHorizontal aria-hidden />
        </button>
      )}
    </div>
  );
}
