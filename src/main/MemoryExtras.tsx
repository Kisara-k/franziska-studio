// The two parts of Personal Memory that are about how memory is kept, not single items:
// the short profile that accompanies every message, and background learning.
import { Pencil, RefreshCw } from "lucide-react";
import { useState } from "react";
import { nav } from "../app/nav";
import { errorText, op, useQuery } from "../core/api";
import { useLearningStatus } from "../core/state";
import { Dialog, Field, Notice, formatTime } from "../design/ui";

interface Profile {
  content: string;
  edited_by_user: boolean;
  updated_at: string;
}

/** How an item came to be remembered: the two write paths, or the user's own entry. */
export function originLabel(origin: string): string {
  if (origin === "user") return "Entered by you";
  if (origin === "background") return "Learned from a conversation";
  return "Saved during the chat";
}

export function ProfileSection() {
  const profile = useQuery<Profile | null>("memory.profile", null, ["memory.changed"]).data;
  const learning = useLearningStatus().data;
  const [editing, setEditing] = useState(false);
  return (
    <section className="section">
      <div className="row" style={{ justifyContent: "space-between" }}>
        <h2>Profile</h2>
        <button className="btn small" onClick={() => setEditing(true)}>
          <Pencil aria-hidden /> {profile ? "Edit" : "Write"}
        </button>
      </div>
      {profile ? (
        <>
          <p className="selectable" style={{ margin: "6px 0" }}>
            {profile.content}
          </p>
          <p className="hint">
            {profile.edited_by_user
              ? "Written by you; background learning leaves it as it is."
              : "Written from what is remembered, and rewritten as that changes."}{" "}
            Updated {formatTime(profile.updated_at)}. It accompanies every message.
          </p>
        </>
      ) : learning?.enabled && learning.waiting_profile ? (
        <p className="hint">
          There is no profile right now. Correcting or removing a memory clears it, so that the old wording is
          not used again. Background learning writes it again from what is remembered now; Learn now does it
          at once.
        </p>
      ) : (
        <p className="hint">
          A few sentences about who you are that accompany every message. Background learning writes it once
          there is something to go on, or you can write it yourself.
        </p>
      )}
      {editing && <ProfileEditor profile={profile ?? null} onClose={() => setEditing(false)} />}
    </section>
  );
}

function ProfileEditor({ profile, onClose }: { profile: Profile | null; onClose: () => void }) {
  const [content, setContent] = useState(profile?.content ?? "");
  const [error, setError] = useState<string | null>(null);
  const save = (text: string) =>
    op("memory.set_profile", { content: text }).then(onClose, (e) => setError(errorText(e)));
  return (
    <Dialog
      title="Profile"
      onClose={onClose}
      actions={
        <>
          {profile && (
            <button
              className="btn"
              title="Clears it; background learning writes it again"
              onClick={() => save("")}
            >
              Clear
            </button>
          )}
          <button className="btn" onClick={onClose}>
            Cancel
          </button>
          <button className="btn primary" disabled={!content.trim()} onClick={() => save(content)}>
            Save
          </button>
        </>
      }
    >
      <Field
        label="Who you are, in short"
        hint="What you save here is kept as you wrote it. Clear it to let it be written from what is remembered again."
      >
        {(id) => (
          <textarea
            id={id}
            className="input"
            rows={5}
            value={content}
            onChange={(e) => setContent(e.target.value)}
          />
        )}
      </Field>
      {error && <Notice tone="danger">{error}</Notice>}
    </Dialog>
  );
}

export function LearningSection() {
  const status = useLearningStatus().data;
  const [error, setError] = useState<string | null>(null);
  if (!status) return null;
  const count = (n: number, one: string, many: string) => (n === 0 ? [] : [`${n} ${n === 1 ? one : many}`]);
  const waiting = [
    ...count(status.waiting, "conversation", "conversations"),
    ...count(status.waiting_entries, "journal entry", "journal entries"),
  ];
  const state = !status.enabled
    ? "Off"
    : status.running
      ? "Running now"
      : status.stopped
        ? "Stopped after three failed runs"
        : "On";
  return (
    <section className="section">
      <div className="row" style={{ justifyContent: "space-between" }}>
        <h2>Learning from conversations and the journal</h2>
        <span className="row">
          <button className="btn ghost small" onClick={() => nav.openConfig("C14", "memory")}>
            Settings
          </button>
          {status.enabled && (
            <button
              className="btn small"
              disabled={
                status.running || (waiting.length === 0 && !status.waiting_profile && !status.stopped)
              }
              onClick={() => {
                setError(null);
                op("memory.learn_now").catch((e) => setError(errorText(e)));
              }}
            >
              <RefreshCw aria-hidden /> {status.stopped ? "Retry" : "Learn now"}
            </button>
          )}
        </span>
      </div>
      <div className="record-meta" style={{ marginTop: 6 }}>
        <span className={`badge ${status.stopped ? "danger" : status.enabled ? "good" : ""}`}>{state}</span>
        {status.enabled && (
          <span>
            {waiting.length > 0
              ? `Something new in ${waiting.join(" and ")}`
              : status.waiting_profile
                ? "The profile is to be written again"
                : "Nothing new to read"}
          </span>
        )}
        {status.last_run_at && <span>Last run {formatTime(status.last_run_at)}</span>}
      </div>
      {status.last_result && <p className="hint selectable">{status.last_result}</p>}
      <p className="hint">
        Memory is updated in two ways: the character saves something during a chat, and, when this is on, a
        chat that has been quiet for {status.idle_minutes} minutes is read once for what was not saved. A
        journal entry you typed is read the same way, and again when you change its text; an entry saved from
        a conversation is not. Private chats and chats with Memory off are never read.
      </p>
      {error && <Notice tone="danger">{error}</Notice>}
    </section>
  );
}
