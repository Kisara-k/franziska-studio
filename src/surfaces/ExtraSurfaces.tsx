// Surfaces added by later extensions, by window label.
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Check, Settings, X } from "lucide-react";
import { type ReactNode, useEffect } from "react";
import { op, useQuery } from "../core/api";
import "./surfaces.css";

interface Habit {
  id: string;
  name: string;
  scheduled_today: boolean;
  done_today: boolean;
}

/** U5 habit widget: today's habits with a check for each. */
function HabitsWidget() {
  useEffect(() => {
    document.body.classList.add("surface-transparent");
  }, []);
  const habits = (useQuery<Habit[]>("habit.list", null, ["habit.changed"]).data ?? []).filter(
    (h) => h.scheduled_today,
  );
  const open = (workspace: string, target: string) => op("shell.open", { workspace, target }).catch(() => {});
  return (
    <div
      className="surface-frame widget"
      onPointerDown={(e) => {
        if (e.button === 0 && !(e.target as HTMLElement).closest("button"))
          void getCurrentWindow().startDragging();
      }}
      onContextMenu={(e) => e.preventDefault()}
    >
      <div className="surface-head">
        <button
          className="surface-title linkish"
          onClick={() => open("main", "P06")}
          title="Open Habits & Routines"
        >
          Habits today
        </button>
        <span className="grow" />
        <button className="surface-icon" aria-label="Widget settings" onClick={() => open("config", "C08")}>
          <Settings aria-hidden />
        </button>
        <button
          className="surface-icon"
          aria-label="Hide this widget"
          onClick={() => op("surface.show", { surface: "widget-habits", visible: false })}
        >
          <X aria-hidden />
        </button>
      </div>
      <div style={{ overflowY: "auto", display: "flex", flexDirection: "column", gap: 4, cursor: "default" }}>
        {habits.length === 0 && <div className="hint">Nothing planned for today.</div>}
        {habits.map((h) => (
          <div className="row" key={h.id}>
            <button
              className="check"
              role="checkbox"
              aria-checked={h.done_today}
              aria-label={`${h.name}: ${h.done_today ? "done" : "not done"}`}
              onClick={() => op("habit.log", { id: h.id, done: !h.done_today })}
            >
              {h.done_today && <Check aria-hidden />}
            </button>
            <span className="truncate" style={h.done_today ? { color: "var(--text-3)" } : undefined}>
              {h.name}
            </span>
          </div>
        ))}
      </div>
    </div>
  );
}

export const ExtraSurfaces: Record<string, () => ReactNode> = {
  "widget-habits": () => <HabitsWidget />,
};
