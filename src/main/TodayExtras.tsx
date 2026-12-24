// Compact personal context on Today: the day's habits. The records live in their own
// destination; these are the same operations.
import { nav } from "../app/nav";
import { useModule } from "../core/modules";
import { HabitCheck, useHabits } from "./Personal";

export function TodayExtras() {
  const habits = (useHabits().data ?? []).filter((h) => h.scheduled_today);
  if (!useModule("personal")) return null;
  return (
    <section className="section">
      <div className="row" style={{ justifyContent: "space-between" }}>
        <h2>Habits today</h2>
        <button className="btn ghost small" onClick={() => nav.openMain("P06")}>
          All habits
        </button>
      </div>
      {habits.length === 0 ? (
        <p className="hint">No habits are planned for today.</p>
      ) : (
        <div className="records">
          {habits.map((h) => (
            <div className="record" key={h.id}>
              <HabitCheck habit={h} />
              <div className={`grow record-title ${h.done_today ? "done" : ""}`}>{h.name}</div>
            </div>
          ))}
        </div>
      )}
    </section>
  );
}
