// Focus timer controls. One component for the Tasks and Planner destinations, Today, the
// status bar and the timer widget: all act on the core's single session.
import { Pause, Play, Square, Timer } from "lucide-react";
import { useState } from "react";
import { errorText, op } from "../core/api";
import { clock, useFocus, type Task } from "../core/ext";

export function FocusControls(props: { compact?: boolean }) {
  const { session, remainingMs } = useFocus();
  const [error, setError] = useState<string | null>(null);
  const run = (name: string) =>
    op(name).then(
      () => setError(null),
      (e) => setError(errorText(e)),
    );
  if (!session) return null;
  const paused = session.status === "paused";
  return (
    <div className="focus-live" data-paused={paused}>
      <div className="grow">
        <div className="big-number" aria-live="off">
          {clock(remainingMs)}
        </div>
        <div className="hint truncate">
          {paused ? "Paused" : "Focusing"}
          {session.task_title ? ` on ${session.task_title}` : session.label ? `: ${session.label}` : ""}
        </div>
      </div>
      <div className="row">
        {paused ? (
          <button
            className="btn primary"
            aria-label="Resume the focus session"
            title="Resume"
            onClick={() => run("focus.resume")}
          >
            <Play aria-hidden /> {!props.compact && "Resume"}
          </button>
        ) : (
          <button
            className="btn"
            aria-label="Pause the focus session"
            title="Pause"
            onClick={() => run("focus.pause")}
          >
            <Pause aria-hidden /> {!props.compact && "Pause"}
          </button>
        )}
        <button
          className="btn"
          aria-label="Stop the focus session"
          onClick={() => run("focus.stop")}
          title="Stop the session now. The time focused so far is recorded."
        >
          <Square aria-hidden /> {!props.compact && "Stop"}
        </button>
      </div>
      {error && <div className="hint">{error}</div>}
    </div>
  );
}

const PRESETS = [15, 25, 50];

/** Start a session, optionally for a task. Shows the live timer when one is active. */
export function FocusCard(props: { tasks?: Task[]; defaultTaskId?: string | null }) {
  const { session } = useFocus();
  const [minutes, setMinutes] = useState(25);
  const [taskId, setTaskId] = useState<string>(props.defaultTaskId ?? "");
  const [error, setError] = useState<string | null>(null);
  if (session) return <FocusControls />;
  const start = (m: number) =>
    op("focus.start", { minutes: m, task_id: taskId || null }).then(
      () => setError(null),
      (e) => setError(errorText(e)),
    );
  return (
    <div className="focus-start">
      <div className="row" style={{ flexWrap: "wrap" }}>
        <Timer aria-hidden style={{ width: 16, height: 16, color: "var(--accent)" }} />
        <strong>Focus</strong>
        {PRESETS.map((m) => (
          <button key={m} className="btn small" aria-pressed={minutes === m} onClick={() => setMinutes(m)}>
            {m} min
          </button>
        ))}
        <input
          className="input"
          type="number"
          min={1}
          max={600}
          aria-label="Minutes"
          style={{ width: 62, height: 24 }}
          value={minutes}
          onChange={(e) => setMinutes(Number(e.target.value))}
        />
        {props.tasks && (
          <select
            className="select"
            aria-label="Task to focus on"
            style={{ height: 24, maxWidth: 220 }}
            value={taskId}
            onChange={(e) => setTaskId(e.target.value)}
          >
            <option value="">No task</option>
            {props.tasks
              .filter((t) => t.status === "open")
              .map((t) => (
                <option key={t.id} value={t.id}>
                  {t.title}
                </option>
              ))}
          </select>
        )}
        <button className="btn primary small" onClick={() => start(minutes)} disabled={!(minutes > 0)}>
          <Play aria-hidden /> Start
        </button>
      </div>
      {error && <div className="hint">{error}</div>}
    </div>
  );
}
