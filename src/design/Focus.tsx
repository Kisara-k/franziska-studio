// Focus timer controls. One component for the Tasks and Planner destinations, Today, the
// status bar and the timer widget: all act on the core's single session.
import { Pause, Play, Square, Timer } from "lucide-react";
import { useState } from "react";
import { errorText, op } from "../core/api";
import { clock, useFocus, type Task } from "../core/ext";
import { NumberField } from "../theme-kit/ui/NumberField";
import { Combobox } from "../theme-kit/ui/Combobox";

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
      {error && <div className="hint problem">{error}</div>}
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
        <Timer aria-hidden className="focus-icon" />
        <strong>Focus</strong>
        {PRESETS.map((m) => (
          <button key={m} className="chip" aria-pressed={minutes === m} onClick={() => setMinutes(m)}>
            {m} min
          </button>
        ))}
        <NumberField
          min={1}
          max={600}
          aria-label="Minutes"
          unit="min"
          value={minutes}
          onChange={(value) => setMinutes(value)}
        />
        {props.tasks && (
          <Combobox
            aria-label="Task to focus on"
            style={{ flex: "1 1 140px", maxWidth: 220 }}
            value={taskId}
            onChange={(value) => setTaskId(value)}
            options={[
              { value: "", label: "No task" },
              ...props.tasks.filter((t) => t.status === "open").map((t) => ({ value: t.id, label: t.title })),
            ]}
          />
        )}
        <button className="btn primary small" onClick={() => start(minutes)} disabled={!(minutes > 0)}>
          <Play aria-hidden /> Start
        </button>
      </div>
      {error && <div className="hint problem">{error}</div>}
    </div>
  );
}
