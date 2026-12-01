// P11 Personal Memory: what the character understands about you, with source and date.
// Correct, remove, exclude or delete the source, each with its scope stated.
import { Brain, Plus, ShieldOff } from "lucide-react";
import { useState } from "react";
import { nav } from "../app/nav";
import { errorText, op, useQuery } from "../core/api";
import { dayLabel } from "../core/ext";
import { Confirm, Dialog, Empty, Field, Notice, formatTime } from "../design/ui";
import { LearningSection, ProfileSection, originLabel } from "./MemoryExtras";

interface Memory {
  id: string;
  kind: string;
  content: string;
  certainty: "confirmed" | "tentative";
  origin: "user" | "conversation" | "background";
  source_thread: string | null;
  source_excerpt: string | null;
  /** The journal entry it was learned from; then there is no source conversation. */
  source_journal: string | null;
  /** The day it is about, when it is about one. */
  concerns_on: string | null;
  created_at: string;
  updated_at: string;
}
interface Exclusion {
  id: string;
  content: string;
  created_at: string;
}

const KINDS: Record<string, string> = {
  fact: "Fact",
  preference: "Preference",
  aspiration: "Aspiration",
  experience: "Experience",
  circumstance: "Temporary circumstance",
  interpretation: "Interpretation",
};

type Action = { type: "remove" | "exclude" | "source"; item: Memory };

export function MemoryPage() {
  const memories = useQuery<Memory[]>("memory.list", null, ["memory.changed"]);
  const exclusions = useQuery<Exclusion[]>("exclusion.list", null, ["memory.changed"]);
  const [filter, setFilter] = useState("all");
  const [editing, setEditing] = useState<Memory | "new" | null>(null);
  const [action, setAction] = useState<Action | null>(null);
  const [notice, setNotice] = useState<{ tone: "ok" | "danger"; text: string } | null>(null);
  const [excluding, setExcluding] = useState(false);
  const items = (memories.data ?? []).filter((m) => filter === "all" || m.kind === filter);

  async function run(name: string, input: unknown) {
    try {
      const out = await op<{ scope?: string }>(name, input);
      setNotice(out?.scope ? { tone: "ok", text: out.scope } : null);
    } catch (e) {
      setNotice({ tone: "danger", text: errorText(e) });
    }
  }

  return (
    <div className="page">
      <div className="page-inner">
        <div className="page-head">
          <div>
            <h1>Personal Memory</h1>
          </div>
          <button className="btn primary" onClick={() => setEditing("new")}>
            <Plus aria-hidden /> Add
          </button>
        </div>
        {notice && <Notice tone={notice.tone}>{notice.text}</Notice>}

        <ProfileSection />

        <div className="row" style={{ flexWrap: "wrap" }}>
          <select
            className="select"
            aria-label="Kind"
            value={filter}
            onChange={(e) => setFilter(e.target.value)}
          >
            <option value="all">All kinds</option>
            {Object.entries(KINDS).map(([k, label]) => (
              <option key={k} value={k}>
                {label}
              </option>
            ))}
          </select>
          <span className="hint">{items.length} remembered</span>
        </div>

        {items.length === 0 ? (
          <Empty icon={<Brain aria-hidden />} title="Nothing remembered yet">
            The character saves what you tell it about yourself when it matters, or you can add something
            here.
          </Empty>
        ) : (
          <div className="records">
            {items.map((m) => (
              <div className="record" key={m.id}>
                <div className="grow">
                  <div className="record-title selectable">{m.content}</div>
                  <div className="record-meta">
                    <span className="chip">{KINDS[m.kind] ?? m.kind}</span>
                    {m.certainty === "tentative" ? (
                      <span className="chip warning">Tentative: the character's guess</span>
                    ) : (
                      <span className="chip ok">Confirmed</span>
                    )}
                    {m.concerns_on && <span className="chip">Day: {dayLabel(m.concerns_on)}</span>}
                    <span>
                      {m.source_journal ? "Learned from your journal" : originLabel(m.origin)},{" "}
                      {formatTime(m.updated_at)}
                    </span>
                    {(m.source_journal || m.source_thread) && (
                      <button
                        className="linkbtn"
                        onClick={() =>
                          m.source_journal
                            ? nav.openMain("P07", m.source_journal)
                            : nav.openMain("P03", m.source_thread)
                        }
                      >
                        Open source
                      </button>
                    )}
                  </div>
                  {m.source_excerpt && (
                    <div className="hint selectable">
                      {m.source_journal ? "You wrote" : "You said"}: "{m.source_excerpt}"
                    </div>
                  )}
                </div>
                <div className="record-actions">
                  {m.certainty === "tentative" && (
                    <button
                      className="btn small"
                      onClick={() => run("memory.update", { id: m.id, confirm: true })}
                    >
                      Confirm
                    </button>
                  )}
                  <button className="btn small" onClick={() => setEditing(m)}>
                    Correct
                  </button>
                  <button className="btn small" onClick={() => setAction({ type: "remove", item: m })}>
                    Remove
                  </button>
                  <button className="btn small" onClick={() => setAction({ type: "exclude", item: m })}>
                    Exclude
                  </button>
                  {(m.source_journal || m.source_thread) && (
                    <button className="btn small" onClick={() => setAction({ type: "source", item: m })}>
                      Delete source
                    </button>
                  )}
                </div>
              </div>
            ))}
          </div>
        )}

        <LearningSection />

        <section className="section">
          <div className="row" style={{ justifyContent: "space-between" }}>
            <h2>Excluded from personalization</h2>
            <button className="btn small" onClick={() => setExcluding(true)}>
              <ShieldOff aria-hidden /> Exclude a subject
            </button>
          </div>
          <p className="hint">
            Subjects listed here are never remembered or used, also when old conversations are processed
            again.
          </p>
          {(exclusions.data ?? []).length === 0 && <p className="hint">Nothing is excluded.</p>}
          {(exclusions.data ?? []).map((x) => (
            <div className="setting" key={x.id}>
              <div className="label selectable">{x.content}</div>
              <div className="control">
                <button className="btn small" onClick={() => run("exclusion.remove", { id: x.id })}>
                  Allow again
                </button>
              </div>
            </div>
          ))}
        </section>
      </div>

      {editing && <MemoryEditor item={editing === "new" ? null : editing} onClose={() => setEditing(null)} />}
      {excluding && <ExcludeDialog onClose={() => setExcluding(false)} />}
      {action?.type === "remove" && (
        <Confirm
          title="Remove this memory?"
          confirmLabel="Remove"
          onClose={() => setAction(null)}
          onConfirm={() => {
            void run("memory.remove", { id: action.item.id });
            setAction(null);
          }}
        >
          "{action.item.content}" is removed from what the character remembers and will not be learned again.
          The {action.item.source_journal ? "journal entry" : "conversation"} it came from stays as it is.
        </Confirm>
      )}
      {action?.type === "exclude" && (
        <Confirm
          title="Exclude this from personalization?"
          confirmLabel="Remove and exclude"
          onClose={() => setAction(null)}
          onConfirm={() => {
            void run("memory.exclude", { id: action.item.id });
            setAction(null);
          }}
        >
          "{action.item.content}" is removed, and nothing similar is remembered or used from now on.
          Conversations that mention it are not changed. You can allow the subject again below.
        </Confirm>
      )}
      {action?.type === "source" && (
        <Confirm
          title={action.item.source_journal ? "Delete the journal entry?" : "Delete the source conversation?"}
          confirmLabel={action.item.source_journal ? "Delete entry" : "Delete conversation"}
          danger
          onClose={() => setAction(null)}
          onConfirm={() => {
            void run("memory.delete_source", { id: action.item.id });
            setAction(null);
          }}
        >
          The whole {action.item.source_journal ? "journal entry" : "conversation"} this came from is deleted,
          together with everything remembered from it. This cannot be undone.
        </Confirm>
      )}
    </div>
  );
}

function MemoryEditor({ item, onClose }: { item: Memory | null; onClose: () => void }) {
  const [content, setContent] = useState(item?.content ?? "");
  const [kind, setKind] = useState(item?.kind ?? "fact");
  const [error, setError] = useState<string | null>(null);
  const save = async () => {
    try {
      if (item) await op("memory.update", { id: item.id, content, kind });
      else await op("memory.add", { kind, content });
      onClose();
    } catch (e) {
      setError(errorText(e));
    }
  };
  return (
    <Dialog
      title={item ? "Correct this memory" : "Add a memory"}
      onClose={onClose}
      actions={
        <>
          <button className="btn" onClick={onClose}>
            Cancel
          </button>
          <button className="btn primary" disabled={!content.trim()} onClick={save}>
            Save
          </button>
        </>
      }
    >
      <Field
        label="What should be remembered"
        hint={item ? "Your correction counts as confirmed; the old wording is not learned again." : undefined}
      >
        {(id) => (
          <textarea
            id={id}
            className="textarea"
            rows={3}
            value={content}
            onChange={(e) => setContent(e.target.value)}
          />
        )}
      </Field>
      <Field label="Kind">
        {(id) => (
          <select id={id} className="select" value={kind} onChange={(e) => setKind(e.target.value)}>
            {Object.entries(KINDS).map(([k, label]) => (
              <option key={k} value={k}>
                {label}
              </option>
            ))}
          </select>
        )}
      </Field>
      {error && <Notice tone="danger">{error}</Notice>}
    </Dialog>
  );
}

function ExcludeDialog({ onClose }: { onClose: () => void }) {
  const [content, setContent] = useState("");
  return (
    <Dialog
      title="Exclude a subject"
      onClose={onClose}
      actions={
        <>
          <button className="btn" onClick={onClose}>
            Cancel
          </button>
          <button
            className="btn primary"
            disabled={!content.trim()}
            onClick={async () => {
              await op("exclusion.add", { content });
              onClose();
            }}
          >
            Exclude
          </button>
        </>
      }
    >
      <Field
        label="Subject"
        hint="For example: my salary, my ex. Anything already remembered about it is removed."
      >
        {(id) => (
          <input id={id} className="input" value={content} onChange={(e) => setContent(e.target.value)} />
        )}
      </Field>
    </Dialog>
  );
}
