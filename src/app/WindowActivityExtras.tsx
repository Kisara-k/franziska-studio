// Status-bar items of the extensions: the active timer and the notifications and
// reminders panel (U6). Both stay visible in either workspace.
import { Bell, BellOff, Pause, Timer } from "lucide-react";
import { useState } from "react";
import { errorText, op, useQuery } from "../core/api";
import { clock, localDateTime, useFocus, useNotifications, useReminders, type Reminder } from "../core/ext";
import { FocusControls } from "../design/Focus";
import { Notice, formatTime } from "../design/ui";
import { nav } from "./nav";
import { Panel } from "./Panels";
import { DateField } from "../theme-kit/ui/DateField";
import { TimeField } from "../theme-kit/ui/TimeField";

export function WindowActivityExtras() {
  const { session, remainingMs } = useFocus();
  const reminders = useReminders().data ?? [];
  const notifications = useNotifications().data ?? [];
  const quiet = useQuery<{ quiet: boolean }>("settings.get", { key: "notifications" }, ["settings.changed"])
    .data?.quiet;
  const [panel, setPanel] = useState<"timer" | "notifications" | null>(null);
  const attention =
    reminders.filter((r) => r.status === "due").length + notifications.filter((n) => !n.read_at).length;
  return (
    <>
      {session && (
        <button
          className="activity-item live"
          aria-expanded={panel === "timer"}
          title="Focus timer"
          onClick={() => setPanel(panel === "timer" ? null : "timer")}
        >
          {session.status === "paused" ? <Pause aria-hidden /> : <Timer aria-hidden />}
          <span style={{ fontVariantNumeric: "tabular-nums" }}>{clock(remainingMs)}</span>
          {session.status === "paused" && <span>paused</span>}
        </button>
      )}
      <button
        className={`activity-item ${attention ? "attention" : ""}`}
        aria-label={`Notifications and reminders, ${attention} needing attention`}
        aria-expanded={panel === "notifications"}
        title={quiet ? "Notifications and reminders (quiet mode is on)" : "Notifications and reminders"}
        onClick={() => setPanel(panel === "notifications" ? null : "notifications")}
      >
        {quiet ? <BellOff aria-hidden /> : <Bell aria-hidden />}
        {attention > 0 && <span className="count">{attention}</span>}
      </button>
      {panel === "timer" && (
        <Panel title="Focus timer" onClose={() => setPanel(null)}>
          <div style={{ padding: 8 }}>
            {session ? <FocusControls /> : <p className="hint">No session is running.</p>}
          </div>
        </Panel>
      )}
      {panel === "notifications" && <NotificationsPanel onClose={() => setPanel(null)} />}
    </>
  );
}

function linkFor(kind: string | null, id: string | null): (() => void) | null {
  if (!kind) return null;
  if (kind === "task") return () => nav.openMain("P05", id ?? undefined);
  if (kind === "session") return () => nav.openMain("P04");
  if (kind === "habit") return () => nav.openMain("P06", id ?? undefined);
  if (kind === "rule") return () => nav.openMain("P12", id ?? undefined);
  return null;
}

/** U6: what needs attention now, what is scheduled, and the history. */
function NotificationsPanel({ onClose }: { onClose: () => void }) {
  const reminders = useReminders().data ?? [];
  const notifications = useNotifications().data ?? [];
  const [text, setText] = useState("");
  const [when, setWhen] = useState(localDateTime(60));
  const [editing, setEditing] = useState<Reminder | null>(null);
  const [error, setError] = useState<string | null>(null);
  /** Resolves to whether the operation succeeded; a failure is shown in the panel. */
  const run = (name: string, input?: unknown) =>
    op(name, input).then(
      () => {
        setError(null);
        return true;
      },
      (e) => {
        setError(errorText(e));
        return false;
      },
    );
  const due = reminders.filter((r) => r.status === "due");
  const scheduled = reminders.filter((r) => r.status === "scheduled");
  const unread = notifications.filter((n) => !n.read_at && n.kind !== "reminder");
  const history = notifications.filter((n) => n.read_at || n.kind === "reminder").slice(0, 30);

  const save = async () => {
    if (!text.trim()) return;
    const saved = editing
      ? await run("reminder.update", { id: editing.id, text, due_at: when })
      : await run("reminder.create", { text, due_at: when });
    // A refused reminder (a time already passed) keeps what was typed.
    if (!saved) return;
    setText("");
    setEditing(null);
  };

  return (
    <Panel
      title="Notifications and reminders"
      onClose={onClose}
      actions={
        <button
          className="btn small ghost"
          onClick={() => {
            nav.openConfig("C06");
            onClose();
          }}
        >
          Settings
        </button>
      }
    >
      <div className="panel-row" style={{ flexDirection: "column", gap: 6 }}>
        <div className="title">{editing ? "Edit reminder" : "New reminder"}</div>
        <input
          className="input"
          aria-label="Reminder text"
          placeholder="Remind me to..."
          value={text}
          onChange={(e) => setText(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && save()}
          style={{ width: "100%" }}
        />
        <div className="row" style={{ width: "100%" }}>
          <DateField
            label="Day"
            value={when.slice(0, 10)}
            onChange={(day) => day && setWhen(`${day}T${when.slice(11)}`)}
          />
          <TimeField
            aria-label="Time"
            value={when.slice(11)}
            onChange={(time) => time && setWhen(`${when.slice(0, 10)}T${time}`)}
          />
          <span className="spacer" />
          <button className="btn primary" disabled={!text.trim()} onClick={save}>
            {editing ? "Save" : "Set"}
          </button>
          {editing && (
            <button
              className="btn"
              onClick={() => {
                setEditing(null);
                setText("");
              }}
            >
              Cancel edit
            </button>
          )}
        </div>
        {error && <Notice tone="danger">{error}</Notice>}
      </div>

      {(due.length > 0 || unread.length > 0) && <div className="panel-section">Needs attention</div>}
      {due.map((r) => (
        <div className="panel-row status-failed" key={r.id}>
          <Bell aria-hidden />
          <div className="grow">
            <div className="title selectable">{r.text}</div>
            <div className="hint">
              Due {formatTime(r.due_at)}
              {r.missed ? " (missed)" : ""}
            </div>
            <div className="row" style={{ marginTop: 6, flexWrap: "wrap" }}>
              <button className="btn small primary" onClick={() => run("reminder.dismiss", { id: r.id })}>
                Dismiss
              </button>
              {[10, 60].map((m) => (
                <button
                  key={m}
                  className="btn small"
                  onClick={() => run("reminder.snooze", { id: r.id, minutes: m })}
                >
                  Snooze {m === 60 ? "1 h" : `${m} min`}
                </button>
              ))}
              {linkFor(r.link_kind, r.link_id) && (
                <button className="btn small ghost" onClick={linkFor(r.link_kind, r.link_id)!}>
                  Open
                </button>
              )}
            </div>
          </div>
        </div>
      ))}
      {unread.map((n) => (
        <div className="panel-row status-completed" key={n.id}>
          <Bell aria-hidden />
          <div className="grow">
            <div className="title">{n.title}</div>
            {n.body && <div className="detail selectable">{n.body}</div>}
            <div className="hint">{formatTime(n.created_at)}</div>
            <div className="row" style={{ marginTop: 6 }}>
              <button className="btn small" onClick={() => run("notification.mark_read", { id: n.id })}>
                Mark as seen
              </button>
              {linkFor(n.link_kind, n.link_id) && (
                <button className="btn small ghost" onClick={linkFor(n.link_kind, n.link_id)!}>
                  {n.link_kind === "rule" ? "Open Automations" : "Open"}
                </button>
              )}
            </div>
          </div>
        </div>
      ))}

      <div className="panel-section">Scheduled</div>
      {scheduled.length === 0 && (
        <div className="hint" style={{ padding: "0 8px 4px" }}>
          No reminders are scheduled.
        </div>
      )}
      {scheduled.map((r) => (
        <div className="panel-row" key={r.id}>
          <Timer aria-hidden />
          <div className="grow">
            <div className="title selectable">{r.text}</div>
            <div className="hint">{formatTime(r.due_at)}</div>
          </div>
          <button
            className="btn small ghost"
            onClick={() => {
              setEditing(r);
              setText(r.text);
              const d = new Date(r.due_at);
              setWhen(localDateTime((d.getTime() - Date.now()) / 60000));
            }}
          >
            Edit
          </button>
          <button className="btn small ghost" onClick={() => run("reminder.cancel", { id: r.id })}>
            Cancel
          </button>
        </div>
      ))}

      <div className="row" style={{ justifyContent: "space-between" }}>
        <div className="panel-section">History</div>
        {history.some((n) => n.read_at) && (
          <button className="btn small ghost" onClick={() => run("notification.clear")}>
            Clear
          </button>
        )}
      </div>
      {history.length === 0 && (
        <div className="hint" style={{ padding: "0 8px 8px" }}>
          Nothing yet.
        </div>
      )}
      {history.map((n) => (
        <div className="panel-row" key={n.id}>
          <Bell aria-hidden />
          <div className="grow">
            <div>{n.title}</div>
            {n.body && <div className="detail selectable">{n.body}</div>}
            <div className="hint">
              {formatTime(n.created_at)}
              {n.delivered ? "" : `, not shown: ${n.suppressed ?? "not delivered"}`}
            </div>
          </div>
        </div>
      ))}
    </Panel>
  );
}
