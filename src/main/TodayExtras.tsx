// Compact personal context on Today: the day's habits and a quick check-in. The records
// live in their own destinations; these are the same operations.
import { useState } from "react";
import { nav } from "../app/nav";
import { useModule } from "../core/modules";
import { CheckinForm, HabitCheck, useHabits } from "./Personal";

export function TodayExtras() {
  const habits = (useHabits().data ?? []).filter((h) => h.scheduled_today);
  const [checking, setChecking] = useState(false);
  const habitsOn = useModule("personal");
  const wellbeingOn = useModule("wellbeing");
  if (!habitsOn && !wellbeingOn) return null;
  return (
    <div className="grid-2">
      {habitsOn && (
        <section className="section">
          <div className="row" style={{ justifyContent: "space-between" }}>
            <h2>Habits today</h2>
            <button className="btn quiet small" onClick={() => nav.openMain("P06")}>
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
      )}
      {wellbeingOn && (
        <section className="section">
          <div className="row" style={{ justifyContent: "space-between" }}>
            <h2>How are you?</h2>
            <button className="btn quiet small" onClick={() => nav.openMain("P07")}>
              History
            </button>
          </div>
          {checking ? (
            <CheckinForm compact onSaved={() => setChecking(false)} />
          ) : (
            <>
              <button className="btn" style={{ marginTop: 8 }} onClick={() => setChecking(true)}>
                Check in
              </button>
            </>
          )}
        </section>
      )}
    </div>
  );
}
