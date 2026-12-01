// P06 Habits, P07 Reflection, P08 Goals, P09 Reviews, P10 Activity History.
// The user's own records, usable with no model.
import { Check, Pause, Pencil, Play, Plus, Trash2 } from "lucide-react";
import { useEffect, useState } from "react";
import { nav, useView } from "../app/nav";
import { errorText, op, useQuery } from "../core/api";
import { addDays, dayLabel, minutesText, todayDate, type FocusSession } from "../core/ext";
import { useModule } from "../core/modules";
import { Confirm, Dialog, Empty, Field, Notice, formatTime } from "../design/ui";

export interface Habit {
  id: string;
  name: string;
  days: number[];
  remind_time: string | null;
  status: "active" | "paused";
  pause_note: string;
  scheduled_today: boolean;
  done_today: boolean;
  done_last_7: number;
  done_last_28: number;
  recent: string[];
}

export const useHabits = () => useQuery<Habit[]>("habit.list", null, ["habit.changed"]);
const WEEKDAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

export function HabitCheck({ habit }: { habit: Habit }) {
  return (
    <button
      className="check"
      role="checkbox"
      aria-checked={habit.done_today}
      aria-label={
        habit.done_today ? `Mark ${habit.name} as not done today` : `Mark ${habit.name} as done today`
      }
      onClick={() => op("habit.log", { id: habit.id, done: !habit.done_today })}
    >
      {habit.done_today && <Check aria-hidden />}
    </button>
  );
}

function HabitEditor({ habit, onClose }: { habit: Habit | null; onClose: () => void }) {
  const [name, setName] = useState(habit?.name ?? "");
  const [days, setDays] = useState<number[]>(habit?.days ?? [0, 1, 2, 3, 4, 5, 6]);
  const [remind, setRemind] = useState(habit?.remind_time ?? "");
  const [error, setError] = useState<string | null>(null);
  const save = () =>
    op("habit.save", { id: habit?.id, name, days, remind_time: remind }).then(onClose, (e) =>
      setError(errorText(e)),
    );
  return (
    <Dialog
      title={habit ? "Edit habit" : "New habit"}
      onClose={onClose}
      actions={
        <>
          <button className="btn" onClick={onClose}>
            Cancel
          </button>
          <button className="btn primary" disabled={!name.trim()} onClick={save}>
            Save
          </button>
        </>
      }
    >
      <Field label="Name">
        {(id) => <input id={id} className="input" value={name} onChange={(e) => setName(e.target.value)} />}
      </Field>
      <Field label="Days">
        {() => (
          <div className="row" style={{ flexWrap: "wrap" }}>
            {WEEKDAYS.map((d, i) => (
              <button
                key={d}
                className="btn small"
                aria-pressed={days.includes(i)}
                onClick={() => setDays(days.includes(i) ? days.filter((x) => x !== i) : [...days, i].sort())}
              >
                {d}
              </button>
            ))}
          </div>
        )}
      </Field>
      <Field
        label="Reminder time (optional)"
        hint="One notification on a day it is meant for, only while it is not done."
      >
        {(id) => (
          <input
            id={id}
            className="input"
            type="time"
            value={remind}
            onChange={(e) => setRemind(e.target.value)}
          />
        )}
      </Field>
      {error && <Notice tone="danger">{error}</Notice>}
    </Dialog>
  );
}

export function HabitsPage() {
  const habits = useHabits().data ?? [];
  const [editing, setEditing] = useState<Habit | "new" | null>(null);
  const [deleting, setDeleting] = useState<Habit | null>(null);
  const today = todayDate();
  const last14 = Array.from({ length: 14 }, (_, i) => addDays(today, i - 13));
  return (
    <div className="page">
      <div className="page-inner">
        <div className="page-head">
          <div>
            <h1>Habits</h1>
          </div>
          <button className="btn primary" onClick={() => setEditing("new")}>
            <Plus aria-hidden /> New habit
          </button>
        </div>
        {habits.length === 0 ? (
          <Empty icon={<Check aria-hidden />} title="No habits yet">
            Add one you would like to keep track of.
          </Empty>
        ) : (
          <div className="records">
            {habits.map((h) => (
              <div className="record" key={h.id}>
                {h.status === "active" ? (
                  <HabitCheck habit={h} />
                ) : (
                  <Pause aria-hidden style={{ width: 18, height: 18, color: "var(--text-3)" }} />
                )}
                <div className="grow">
                  <div className="record-title">{h.name}</div>
                  <div className="record-meta">
                    {h.status === "paused" ? (
                      <span className="chip">Paused{h.pause_note ? `: ${h.pause_note}` : ""}</span>
                    ) : (
                      <span className={`chip ${h.done_today ? "ok" : ""}`}>
                        {h.done_today ? "Done today" : h.scheduled_today ? "Open today" : "Not planned today"}
                      </span>
                    )}
                    <span>
                      {h.done_last_7} of the last 7 days, {h.done_last_28} of the last 28
                    </span>
                    <span>
                      {h.days.length === 7 ? "Every day" : h.days.map((d) => WEEKDAYS[d]).join(", ")}
                    </span>
                    {h.remind_time && <span>Reminder {h.remind_time}</span>}
                  </div>
                  <div className="dots" aria-label="Last 14 days">
                    {last14.map((d) => (
                      <button
                        key={d}
                        className="dot"
                        data-done={h.recent.includes(d)}
                        title={`${dayLabel(d)}: ${h.recent.includes(d) ? "done" : "not recorded"}. Click to change.`}
                        aria-label={`${dayLabel(d)}: ${h.recent.includes(d) ? "done" : "not recorded"}`}
                        onClick={() => op("habit.log", { id: h.id, date: d, done: !h.recent.includes(d) })}
                      />
                    ))}
                  </div>
                </div>
                <div className="record-actions">
                  {h.status === "active" ? (
                    <button
                      className="btn small"
                      onClick={() => op("habit.pause", { id: h.id })}
                      title="Pause on purpose. History is kept."
                    >
                      <Pause aria-hidden /> Pause
                    </button>
                  ) : (
                    <button className="btn small" onClick={() => op("habit.resume", { id: h.id })}>
                      <Play aria-hidden /> Resume
                    </button>
                  )}
                  <button
                    className="btn quiet small icon"
                    aria-label={`Edit ${h.name}`}
                    onClick={() => setEditing(h)}
                  >
                    <Pencil aria-hidden />
                  </button>
                  <button
                    className="btn quiet small icon"
                    aria-label={`Delete ${h.name}`}
                    onClick={() => setDeleting(h)}
                  >
                    <Trash2 aria-hidden />
                  </button>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
      {editing && <HabitEditor habit={editing === "new" ? null : editing} onClose={() => setEditing(null)} />}
      {deleting && (
        <Confirm
          title="Delete this habit?"
          confirmLabel="Delete"
          danger
          onClose={() => setDeleting(null)}
          onConfirm={() => {
            void op("habit.delete", { id: deleting.id });
            setDeleting(null);
          }}
        >
          "{deleting.name}" and its whole history are removed. To take a break without losing the history,
          pause it instead.
        </Confirm>
      )}
    </div>
  );
}

// ---- P07 Reflection ------------------------------------------------------------------

interface Checkin {
  id: string;
  at: string;
  mood: number | null;
  energy: number | null;
  stress: number | null;
  sleep_hours: number | null;
  note: string;
  source: string;
}
interface JournalEntry {
  id: string;
  date: string;
  title: string;
  body: string;
  source: string;
  thread_id: string | null;
}
interface Outcome {
  id: string;
  date: string;
  activity: string;
  situation: string;
  result: string;
  helped: boolean | null;
  source: string;
}

function Scale(props: {
  label: string;
  value: number | null;
  onChange: (v: number | null) => void;
  low: string;
  high: string;
}) {
  return (
    <div className="setting">
      <div className="label">
        <div>{props.label}</div>
        <div className="hint">
          1 {props.low}, 5 {props.high}
        </div>
      </div>
      <div className="control" role="radiogroup" aria-label={props.label}>
        {[1, 2, 3, 4, 5].map((n) => (
          <button
            key={n}
            className="btn small"
            role="radio"
            aria-checked={props.value === n}
            aria-pressed={props.value === n}
            onClick={() => props.onChange(props.value === n ? null : n)}
          >
            {n}
          </button>
        ))}
      </div>
    </div>
  );
}

export function CheckinForm({ compact, onSaved }: { compact?: boolean; onSaved?: () => void }) {
  const empty = {
    mood: null as number | null,
    energy: null as number | null,
    stress: null as number | null,
    sleep: "",
    note: "",
  };
  const [form, setForm] = useState(empty);
  const [message, setMessage] = useState<{ tone: "ok" | "danger"; text: string } | null>(null);
  const save = async () => {
    try {
      await op("checkin.add", {
        mood: form.mood,
        energy: form.energy,
        stress: form.stress,
        sleep_hours: form.sleep === "" ? null : Number(form.sleep),
        note: form.note,
      });
      setForm(empty);
      setMessage({ tone: "ok", text: "Check-in saved." });
      onSaved?.();
    } catch (e) {
      setMessage({ tone: "danger", text: errorText(e) });
    }
  };
  return (
    <>
      <Scale
        label="Mood"
        low="very low"
        high="very good"
        value={form.mood}
        onChange={(mood) => setForm({ ...form, mood })}
      />
      <Scale
        label="Energy"
        low="drained"
        high="full"
        value={form.energy}
        onChange={(energy) => setForm({ ...form, energy })}
      />
      {!compact && (
        <Scale
          label="Stress"
          low="calm"
          high="very stressed"
          value={form.stress}
          onChange={(stress) => setForm({ ...form, stress })}
        />
      )}
      <div className="row" style={{ marginTop: 8, flexWrap: "wrap" }}>
        {!compact && (
          <input
            className="input"
            type="number"
            min={0}
            max={24}
            step={0.5}
            aria-label="Hours slept"
            placeholder="Hours slept"
            style={{ width: 120 }}
            value={form.sleep}
            onChange={(e) => setForm({ ...form, sleep: e.target.value })}
          />
        )}
        <input
          className="input grow"
          aria-label="Note"
          placeholder="A note, if you like"
          value={form.note}
          onChange={(e) => setForm({ ...form, note: e.target.value })}
        />
        <button className="btn primary" onClick={save}>
          Save check-in
        </button>
      </div>
      {message && <Notice tone={message.tone}>{message.text}</Notice>}
    </>
  );
}

function JournalEditor({ entry, onClose }: { entry: JournalEntry | null; onClose: () => void }) {
  const [title, setTitle] = useState(entry?.title ?? "");
  const [body, setBody] = useState(entry?.body ?? "");
  const [date, setDate] = useState(entry?.date ?? todayDate());
  const [error, setError] = useState<string | null>(null);
  return (
    <Dialog
      title={entry ? "Edit entry" : "New entry"}
      onClose={onClose}
      actions={
        <>
          <button className="btn" onClick={onClose}>
            Cancel
          </button>
          <button
            className="btn primary"
            disabled={!body.trim()}
            onClick={() =>
              op("journal.save", { id: entry?.id, title, body, date }).then(onClose, (e) =>
                setError(errorText(e)),
              )
            }
          >
            Save
          </button>
        </>
      }
    >
      <div className="grid-2">
        <Field label="Title (optional)">
          {(id) => (
            <input id={id} className="input" value={title} onChange={(e) => setTitle(e.target.value)} />
          )}
        </Field>
        <Field label="Day">
          {(id) => (
            <input
              id={id}
              className="input"
              type="date"
              value={date}
              onChange={(e) => setDate(e.target.value)}
            />
          )}
        </Field>
      </div>
      <Field label="Entry">
        {(id) => (
          <textarea
            id={id}
            className="textarea"
            rows={8}
            value={body}
            onChange={(e) => setBody(e.target.value)}
          />
        )}
      </Field>
      {error && <Notice tone="danger">{error}</Notice>}
    </Dialog>
  );
}

export function JournalWellbeingPage() {
  // `item` is a journal entry to show, set when Personal Memory opens the source of an item.
  const [stored, setView] = useView("P07", { tab: "journal", item: null as string | null });
  // The journal is always here; check-ins and what helped only while wellbeing tracking is
  // on, and then they are not even read.
  const wellbeingOn = useModule("wellbeing");
  const tabs = [
    ["journal", "Journal"],
    ...(wellbeingOn
      ? [
          ["wellbeing", "Wellbeing"],
          ["helped", "What helped"],
        ]
      : []),
  ];
  const view = { tab: tabs.some(([key]) => key === stored.tab) ? stored.tab : (tabs[0]?.[0] ?? "") };
  const journal = useQuery<JournalEntry[]>("journal.list", null, ["journal.changed"]).data ?? [];
  const loaded = journal.length > 0;
  useEffect(() => {
    if (!stored.item) return;
    if (stored.tab !== "journal") nav.patchView("P07", { tab: "journal" });
    else if (loaded) document.getElementById(`journal-${stored.item}`)?.scrollIntoView({ block: "center" });
  }, [stored.item, stored.tab, loaded]);
  const checkins =
    useQuery<Checkin[]>(wellbeingOn ? "checkin.list" : null, { days: 60 }, ["checkin.changed"]).data ?? [];
  const outcomes =
    useQuery<{ outcomes: Outcome[] }>(wellbeingOn ? "checkin.what_helped" : null, null, ["outcome.changed"])
      .data?.outcomes ?? [];
  const [editing, setEditing] = useState<JournalEntry | "new" | null>(null);
  const [deletingEntry, setDeletingEntry] = useState<JournalEntry | null>(null);
  const [outcome, setOutcome] = useState({ activity: "", result: "", helped: null as boolean | null });
  const [removing, setRemoving] = useState<{ op: string; id: string; title: string; text: string } | null>(
    null,
  );
  const value = (label: string, v: number | null, unit = "/5") =>
    v == null ? null : <span className="chip">{`${label} ${v}${unit}`}</span>;
  return (
    <div className="page">
      <div className="page-inner">
        <div className="page-head">
          <div>
            <h1>Reflection</h1>
          </div>
          {view.tab === "journal" && (
            <button className="btn primary" onClick={() => setEditing("new")}>
              <Plus aria-hidden /> New entry
            </button>
          )}
        </div>
        <div className="tabs" role="tablist">
          {tabs.map(([key, label]) => (
            <button
              key={key}
              role="tab"
              aria-selected={view.tab === key}
              onClick={() => setView({ tab: key, item: null })}
            >
              {label}
            </button>
          ))}
        </div>

        {view.tab === "journal" &&
          (journal.length === 0 ? (
            <Empty title="No entries yet">
              Write one, or ask the character to save something you talked about.
            </Empty>
          ) : (
            <div className="records">
              {journal.map((j) => (
                <div
                  className="record"
                  key={j.id}
                  id={`journal-${j.id}`}
                  aria-current={stored.item === j.id ? "true" : undefined}
                >
                  <div className="grow">
                    <div className="record-title">{j.title || dayLabel(j.date)}</div>
                    <div className="selectable" style={{ whiteSpace: "pre-wrap", marginTop: 2 }}>
                      {j.body}
                    </div>
                    <div className="record-meta">
                      {/* Without a title the heading is the day already. */}
                      {j.title && <span>{dayLabel(j.date)}</span>}
                      <span>
                        {j.source === "conversation" ? "Saved from a conversation" : "Written by you"}
                      </span>
                      {j.thread_id && (
                        <button className="linkbtn" onClick={() => nav.openMain("P03", j.thread_id)}>
                          Open conversation
                        </button>
                      )}
                    </div>
                  </div>
                  <div className="record-actions">
                    <button
                      className="btn quiet small icon"
                      aria-label="Edit entry"
                      onClick={() => setEditing(j)}
                    >
                      <Pencil aria-hidden />
                    </button>
                    <button
                      className="btn quiet small icon"
                      aria-label="Delete entry"
                      onClick={() => setDeletingEntry(j)}
                    >
                      <Trash2 aria-hidden />
                    </button>
                  </div>
                </div>
              ))}
            </div>
          ))}

        {view.tab === "wellbeing" && (
          <>
            <section className="section">
              <h2>Check in</h2>
              <CheckinForm />
            </section>
            <section className="section">
              <h2>History</h2>
              {checkins.length === 0 && <p className="hint">No check-ins in the last 60 days.</p>}
              <div className="records">
                {checkins.map((c) => (
                  <div className="record" key={c.id}>
                    <div className="grow">
                      <div className="record-meta" style={{ marginTop: 0 }}>
                        <strong style={{ color: "var(--text)" }}>{formatTime(c.at)}</strong>
                        {value("Mood", c.mood)}
                        {value("Energy", c.energy)}
                        {value("Stress", c.stress)}
                        {value("Slept", c.sleep_hours, " h")}
                        <span>
                          {c.source === "conversation" ? "Told to the character" : "Entered by you"}
                        </span>
                      </div>
                      {c.note && <div className="selectable">{c.note}</div>}
                    </div>
                    <button
                      className="btn quiet small icon"
                      aria-label={`Delete the check-in of ${formatTime(c.at)}`}
                      onClick={() =>
                        setRemoving({
                          op: "checkin.delete",
                          id: c.id,
                          title: "Delete this check-in?",
                          text: `The check-in of ${formatTime(c.at)} is removed from the history and from reviews. This cannot be undone.`,
                        })
                      }
                    >
                      <Trash2 aria-hidden />
                    </button>
                  </div>
                ))}
              </div>
            </section>
          </>
        )}

        {view.tab === "helped" && (
          <>
            <section className="section">
              <h2>Record something you tried</h2>
              <div className="row" style={{ flexWrap: "wrap", marginTop: 6 }}>
                <input
                  className="input grow"
                  aria-label="What you tried"
                  placeholder="What you tried"
                  value={outcome.activity}
                  onChange={(e) => setOutcome({ ...outcome, activity: e.target.value })}
                />
                <input
                  className="input grow"
                  aria-label="How it went"
                  placeholder="How it went"
                  value={outcome.result}
                  onChange={(e) => setOutcome({ ...outcome, result: e.target.value })}
                />
                <select
                  className="select"
                  aria-label="Did it help"
                  value={String(outcome.helped)}
                  onChange={(e) =>
                    setOutcome({
                      ...outcome,
                      helped: e.target.value === "null" ? null : e.target.value === "true",
                    })
                  }
                >
                  <option value="null">Not sure</option>
                  <option value="true">It helped</option>
                  <option value="false">It did not help</option>
                </select>
                <button
                  className="btn primary"
                  disabled={!outcome.activity.trim()}
                  onClick={() =>
                    op("outcome.add", outcome).then(() =>
                      setOutcome({ activity: "", result: "", helped: null }),
                    )
                  }
                >
                  Save
                </button>
              </div>
            </section>
            <section className="section">
              <h2>What you reported before</h2>
              {outcomes.length === 0 && <p className="hint">Nothing recorded yet.</p>}
              <div className="records">
                {outcomes.map((o) => (
                  <div className="record" key={o.id}>
                    <div className="grow">
                      <div className="record-title">{o.activity}</div>
                      {(o.situation || o.result) && (
                        <div className="muted selectable">
                          {[o.situation, o.result].filter(Boolean).join(": ")}
                        </div>
                      )}
                      <div className="record-meta">
                        <span className={`chip ${o.helped === true ? "ok" : ""}`}>
                          {o.helped === true ? "Helped" : o.helped === false ? "Did not help" : "Not sure"}
                        </span>
                        <span>{dayLabel(o.date)}</span>
                      </div>
                    </div>
                    <button
                      className="btn quiet small icon"
                      aria-label={`Delete ${o.activity}`}
                      onClick={() =>
                        setRemoving({
                          op: "outcome.delete",
                          id: o.id,
                          title: "Delete this record?",
                          text: `"${o.activity}" is removed from what you tried, and the character no longer offers it. This cannot be undone.`,
                        })
                      }
                    >
                      <Trash2 aria-hidden />
                    </button>
                  </div>
                ))}
              </div>
            </section>
          </>
        )}
      </div>
      {editing && (
        <JournalEditor entry={editing === "new" ? null : editing} onClose={() => setEditing(null)} />
      )}
      {deletingEntry && (
        <Confirm
          title="Delete this journal entry?"
          confirmLabel="Delete entry"
          danger
          onClose={() => setDeletingEntry(null)}
          onConfirm={() => {
            void op("journal.delete", { id: deletingEntry.id });
            setDeletingEntry(null);
          }}
        >
          This entry ({deletingEntry.title || dayLabel(deletingEntry.date)}) is deleted and cannot be brought
          back. What the character remembered from it stays; to remove that as well, use Delete source in
          Personal Memory.
        </Confirm>
      )}
      {removing && (
        <Confirm
          title={removing.title}
          confirmLabel="Delete"
          danger
          onClose={() => setRemoving(null)}
          onConfirm={() => {
            void op(removing.op, { id: removing.id });
            setRemoving(null);
          }}
        >
          {removing.text}
        </Confirm>
      )}
    </div>
  );
}

// ---- P08 Goals -----------------------------------------------------------------------

interface Goal {
  id: string;
  title: string;
  notes: string;
  kind: "goal" | "aspiration";
  status: "active" | "achieved" | "dropped";
  target_date: string | null;
  progress: number;
  linked_tasks: number;
  linked_done: number;
}

function GoalEditor({ goal, onClose }: { goal: Goal | null; onClose: () => void }) {
  const [form, setForm] = useState({
    title: goal?.title ?? "",
    notes: goal?.notes ?? "",
    kind: goal?.kind ?? "goal",
    status: goal?.status ?? "active",
    target_date: goal?.target_date ?? "",
    progress: goal?.progress ?? 0,
  });
  const [error, setError] = useState<string | null>(null);
  const set = (patch: Partial<typeof form>) => setForm({ ...form, ...patch });
  return (
    <Dialog
      title={goal ? "Edit" : "New goal or aspiration"}
      onClose={onClose}
      actions={
        <>
          <button className="btn" onClick={onClose}>
            Cancel
          </button>
          <button
            className="btn primary"
            disabled={!form.title.trim()}
            onClick={() =>
              op("goal.save", { id: goal?.id, ...form }).then(onClose, (e) => setError(errorText(e)))
            }
          >
            Save
          </button>
        </>
      }
    >
      <Field label="Title">
        {(id) => (
          <input
            id={id}
            className="input"
            value={form.title}
            onChange={(e) => set({ title: e.target.value })}
          />
        )}
      </Field>
      <Field
        label="Kind"
        hint="An aspiration is a hope you hold. It is kept as it is and never turned into tasks unless you do that."
      >
        {(id) => (
          <select
            id={id}
            className="select"
            value={form.kind}
            onChange={(e) => set({ kind: e.target.value as Goal["kind"] })}
          >
            <option value="goal">Goal: something I am working toward</option>
            <option value="aspiration">Aspiration: something I hope for</option>
          </select>
        )}
      </Field>
      <Field label="Notes">
        {(id) => (
          <textarea
            id={id}
            className="textarea"
            rows={3}
            value={form.notes}
            onChange={(e) => set({ notes: e.target.value })}
          />
        )}
      </Field>
      <div className="grid-2">
        <Field label="Target date (optional)">
          {(id) => (
            <input
              id={id}
              className="input"
              type="date"
              value={form.target_date}
              onChange={(e) => set({ target_date: e.target.value })}
            />
          )}
        </Field>
        <Field label="Status">
          {(id) => (
            <select
              id={id}
              className="select"
              value={form.status}
              onChange={(e) => set({ status: e.target.value as Goal["status"] })}
            >
              <option value="active">Active</option>
              <option value="achieved">Achieved</option>
              <option value="dropped">Let go</option>
            </select>
          )}
        </Field>
      </div>
      {form.kind === "goal" && (
        <Field label={`Progress: ${form.progress}%`}>
          {(id) => (
            <input
              id={id}
              type="range"
              min={0}
              max={100}
              step={5}
              value={form.progress}
              onChange={(e) => set({ progress: Number(e.target.value) })}
            />
          )}
        </Field>
      )}
      {error && <Notice tone="danger">{error}</Notice>}
    </Dialog>
  );
}

export function GoalsPage() {
  const goals = useQuery<Goal[]>("goal.list", null, ["goal.changed", "task.changed"]).data ?? [];
  const [editing, setEditing] = useState<Goal | "new" | null>(null);
  const [linking, setLinking] = useState<Goal | null>(null);
  const [deleting, setDeleting] = useState<Goal | null>(null);
  const [taskTitle, setTaskTitle] = useState("");
  const group = (kind: string) => goals.filter((g) => g.kind === kind);
  const row = (g: Goal) => (
    <div className="record" key={g.id}>
      <div className="grow">
        <div className={`record-title ${g.status !== "active" ? "done" : ""}`}>{g.title}</div>
        {g.notes && <div className="muted selectable">{g.notes}</div>}
        <div className="record-meta">
          {g.status !== "active" && (
            <span className="chip">{g.status === "achieved" ? "Achieved" : "Let go"}</span>
          )}
          {g.kind === "goal" && <span>{g.progress}% by your estimate</span>}
          {g.target_date && <span>Target {dayLabel(g.target_date)}</span>}
          {g.linked_tasks > 0 && (
            <span>
              {g.linked_done} of {g.linked_tasks} linked tasks done
            </span>
          )}
        </div>
        {g.kind === "goal" && g.status === "active" && (
          <div className="progress" style={{ maxWidth: 260 }}>
            <div style={{ width: `${g.progress}%` }} />
          </div>
        )}
      </div>
      <div className="record-actions">
        {g.kind === "goal" && g.status === "active" && (
          <button className="btn small" onClick={() => setLinking(g)}>
            Add a task
          </button>
        )}
        <button className="btn quiet small icon" aria-label={`Edit ${g.title}`} onClick={() => setEditing(g)}>
          <Pencil aria-hidden />
        </button>
        <button
          className="btn quiet small icon"
          aria-label={`Delete ${g.title}`}
          onClick={() => setDeleting(g)}
        >
          <Trash2 aria-hidden />
        </button>
      </div>
    </div>
  );
  return (
    <div className="page">
      <div className="page-inner">
        <div className="page-head">
          <div>
            <h1>Goals</h1>
          </div>
          <button className="btn primary" onClick={() => setEditing("new")}>
            <Plus aria-hidden /> New
          </button>
        </div>
        <section className="section">
          <h2>Goals</h2>
          {group("goal").length === 0 ? (
            <p className="hint">No goals yet.</p>
          ) : (
            <div className="records">{group("goal").map(row)}</div>
          )}
        </section>
        <section className="section">
          <h2>Aspirations</h2>
          {group("aspiration").length === 0 ? (
            <p className="hint">
              Nothing here yet. When you mention a hope to the character, it can keep it here.
            </p>
          ) : (
            <div className="records">{group("aspiration").map(row)}</div>
          )}
        </section>
      </div>
      {editing && <GoalEditor goal={editing === "new" ? null : editing} onClose={() => setEditing(null)} />}
      {deleting && (
        <Confirm
          title={deleting.kind === "goal" ? "Delete this goal?" : "Delete this aspiration?"}
          confirmLabel="Delete"
          danger
          onClose={() => setDeleting(null)}
          onConfirm={() => {
            void op("goal.delete", { id: deleting.id });
            setDeleting(null);
          }}
        >
          "{deleting.title}" is removed for good.
          {deleting.linked_tasks > 0 ? " Its linked tasks are kept, without the link." : ""} To keep it on
          record, set its status to Achieved or Let go instead.
        </Confirm>
      )}
      {linking && (
        <Dialog
          title={`A task for "${linking.title}"`}
          onClose={() => setLinking(null)}
          actions={
            <>
              <button className="btn" onClick={() => setLinking(null)}>
                Cancel
              </button>
              <button
                className="btn primary"
                disabled={!taskTitle.trim()}
                onClick={async () => {
                  await op("task.create", { title: taskTitle, goal_id: linking.id });
                  setTaskTitle("");
                  setLinking(null);
                }}
              >
                Create task
              </button>
            </>
          }
        >
          <Field label="Task">
            {(id) => (
              <input
                id={id}
                className="input"
                value={taskTitle}
                onChange={(e) => setTaskTitle(e.target.value)}
              />
            )}
          </Field>
        </Dialog>
      )}
    </div>
  );
}

// ---- P09 Reviews ---------------------------------------------------------------------

interface Review {
  period: { days: number; from: string; to: string };
  /** A module that is off contributes no field: its part of the page is not drawn. */
  measured: {
    tasks_completed?: number;
    tasks_created?: number;
    tasks_open_now?: number;
    focus_sessions?: number;
    focus_sessions_completed?: number;
    focus_minutes?: number;
    focus_by_task?: { name: string; minutes: number }[];
    habits?: { name: string; status: string; days_done: number }[];
    journal_entries?: number;
  };
  self_reported?: {
    checkins: number;
    mood: { average: number | null; reports: number };
    energy: { average: number | null; reports: number };
    stress: { average: number | null; reports: number };
    sleep_hours: { average: number | null; reports: number };
  };
  caveats: string[];
}

export function ReviewsPage() {
  const [view, setView] = useView("P09", { days: 7 });
  const review = useQuery<Review>("review.summary", { days: view.days }, [
    "task.changed",
    "focus.changed",
    "habit.changed",
    "checkin.changed",
    "journal.changed",
    // A module switch changes which sections the review holds.
    "settings.changed",
  ]).data;
  const [error, setError] = useState<string | null>(null);
  if (!review) return null;
  const m = review.measured;
  const s = review.self_reported;
  const reported = (label: string, v: { average: number | null; reports: number }, unit = "/5") => (
    <div className="setting">
      <div className="label">{label}</div>
      <div className="control">
        {v.average == null ? (
          <span className="muted">No reports</span>
        ) : (
          <span>{`${v.average}${unit} on average, from ${v.reports} ${v.reports === 1 ? "report" : "reports"}`}</span>
        )}
      </div>
    </div>
  );
  const reflect = async () => {
    try {
      const sent = await op<{ thread_id: string }>("conversation.send", {
        text: `Please look at my last ${view.days} days and reflect on them with me.`,
      });
      nav.openMain("P03", sent.thread_id);
    } catch (e) {
      setError(errorText(e));
    }
  };
  return (
    <div className="page">
      <div className="page-inner">
        <div className="page-head">
          <div>
            <h1>Reviews</h1>
            <p>
              What your records show for {dayLabel(review.period.from)} to {dayLabel(review.period.to)}.
            </p>
          </div>
          <div className="segmented" role="radiogroup" aria-label="Period">
            {[7, 30, 90].map((d) => (
              <button
                key={d}
                role="radio"
                aria-checked={view.days === d}
                onClick={() => setView({ days: d })}
              >
                {d} days
              </button>
            ))}
          </div>
        </div>
        {error && <Notice tone="danger">{error}</Notice>}
        <div className="grid-2">
          {(m.tasks_completed != null || m.focus_minutes != null || m.journal_entries != null) && (
            <section className="section">
              <h3>Recorded</h3>
              <h2>Work and records</h2>
              {m.tasks_completed != null && (
                <div className="setting">
                  <div className="label">Tasks completed</div>
                  <div className="control">
                    {m.tasks_completed} ({m.tasks_created} created, {m.tasks_open_now} open now)
                  </div>
                </div>
              )}
              {m.focus_minutes != null && (
                <div className="setting">
                  <div className="label">Focus time</div>
                  <div className="control">
                    {minutesText(m.focus_minutes * 60000)} in {m.focus_sessions}{" "}
                    {m.focus_sessions === 1 ? "session" : "sessions"}
                  </div>
                </div>
              )}
              {(m.focus_by_task ?? []).map((t) => (
                <div className="setting" key={t.name}>
                  <div className="label muted truncate">{t.name}</div>
                  <div className="control">{minutesText(t.minutes * 60000)}</div>
                </div>
              ))}
              {m.journal_entries != null && (
                <div className="setting">
                  <div className="label">Journal entries</div>
                  <div className="control">{m.journal_entries}</div>
                </div>
              )}
            </section>
          )}
          {m.habits && (
            <section className="section">
              <h3>Recorded</h3>
              <h2>Habits</h2>
              {m.habits.length === 0 && <p className="hint">No habits.</p>}
              {m.habits.map((h) => (
                <div className="setting" key={h.name}>
                  <div className="label">{h.name}</div>
                  <div className="control">
                    {h.status === "paused"
                      ? "Paused"
                      : `${h.days_done} ${h.days_done === 1 ? "day" : "days"}`}
                  </div>
                </div>
              ))}
            </section>
          )}
        </div>
        {s && (
          <section className="section">
            <h3>Reported by you</h3>
            <h2>Wellbeing</h2>
            {reported("Mood", s.mood)}
            {reported("Energy", s.energy)}
            {reported("Stress", s.stress)}
            {reported("Sleep", s.sleep_hours, " h")}
          </section>
        )}
        <section className="section">
          <h3>What these numbers cannot tell</h3>
          {review.caveats.map((c) => (
            <p key={c} className="muted" style={{ marginTop: 4 }}>
              {c}
            </p>
          ))}
        </section>
        <section className="section">
          <h2>Interpretation</h2>
          <p className="hint">
            The application computes none. The character can reflect on these records with you; what it says
            is its reading, separate from the records above.
          </p>
          <button className="btn" style={{ marginTop: 8 }} onClick={reflect}>
            Reflect with the character
          </button>
        </section>
      </div>
    </div>
  );
}

// ---- P10 Activity History -------------------------------------------------------------

interface ActivityRecord {
  id: string;
  started_at: string;
  ended_at: string;
  app: string;
  title: string;
}

export function ActivityPage() {
  const [view, setView] = useView("P10", { date: todayDate() });
  const status = useQuery<{ enabled: boolean; paused: boolean; records: number; retention_days: number }>(
    "activity.status",
    null,
    ["activity.changed", "settings.changed"],
  ).data;
  const day = useQuery<{ records: ActivityRecord[] }>("activity.list", { date: view.date }, [
    "activity.changed",
  ]).data;
  const sessions = (
    useQuery<FocusSession[]>("focus.history", { days: 60 }, ["focus.changed"]).data ?? []
  ).filter((s) => new Date(s.started_at).toLocaleDateString("sv") === view.date);
  const [clearing, setClearing] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const time = (iso: string) => new Date(iso).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  const duration = (r: ActivityRecord) =>
    Math.max(1, Math.round((new Date(r.ended_at).getTime() - new Date(r.started_at).getTime()) / 60000));
  return (
    <div className="page">
      <div className="page-inner">
        <div className="page-head">
          <div>
            <h1>Activity History</h1>
          </div>
        </div>
        <section className="section">
          <h2>Capture</h2>
          {!status?.enabled ? (
            <Notice
              action={
                <button className="btn small" onClick={() => nav.openConfig("C09")}>
                  Open Modules
                </button>
              }
            >
              Activity is not observed. Focus sessions are still listed here. Turning observation on is a
              switch in Modules.
            </Notice>
          ) : (
            <div className="setting">
              <div className="label">
                <div>{status.paused ? "Capture is paused" : "The active application is being recorded"}</div>
                <div className="hint">
                  {status.records} records stored, kept for {status.retention_days} days.
                </div>
              </div>
              <div className="control">
                <button className="btn" onClick={() => op("activity.pause", { paused: !status.paused })}>
                  {status.paused ? "Resume" : "Pause"}
                </button>
                <button className="btn" disabled={!status.records} onClick={() => setClearing(true)}>
                  Delete all
                </button>
              </div>
            </div>
          )}
          {notice && <Notice tone="ok">{notice}</Notice>}
        </section>
        <div className="toolbar">
          <button className="btn" onClick={() => setView({ date: addDays(view.date, -1) })}>
            Earlier
          </button>
          <input
            className="input"
            type="date"
            aria-label="Day"
            value={view.date}
            onChange={(e) => e.target.value && setView({ date: e.target.value })}
          />
          <button
            className="btn"
            disabled={view.date >= todayDate()}
            onClick={() => setView({ date: addDays(view.date, 1) })}
          >
            Later
          </button>
          <strong>{dayLabel(view.date)}</strong>
        </div>
        <section className="section">
          <h2>Focus sessions</h2>
          {sessions.length === 0 && <p className="hint">None on this day.</p>}
          <div className="records">
            {sessions.map((s) => (
              <div className="record" key={s.id}>
                <span className="mono muted" style={{ width: 52, flex: "none" }}>
                  {time(s.started_at)}
                </span>
                <div className="grow">
                  <div className="record-title">{s.task_title ?? (s.label || "Focus session")}</div>
                  <div className="record-meta">
                    <span className={`chip ${s.status === "completed" ? "ok" : ""}`}>
                      {s.status === "completed" ? "Completed" : "Stopped early"}
                    </span>
                    <span>
                      {minutesText(s.focused_ms)} focused of {minutesText(s.planned_ms)}
                    </span>
                  </div>
                </div>
                {s.task_id && (
                  <button className="btn small quiet" onClick={() => nav.openMain("P05")}>
                    Open tasks
                  </button>
                )}
              </div>
            ))}
          </div>
        </section>
        {status?.enabled && (
          <section className="section">
            <h2>Applications in front</h2>
            {(day?.records ?? []).length === 0 && <p className="hint">Nothing recorded on this day.</p>}
            <div className="records">
              {(day?.records ?? []).map((r) => (
                <div className="record" key={r.id}>
                  <span className="mono muted" style={{ width: 52, flex: "none" }}>
                    {time(r.started_at)}
                  </span>
                  <div className="grow">
                    <div className="record-title">{r.app}</div>
                    <div className="hint truncate selectable">{r.title}</div>
                  </div>
                  <span className="hint">{duration(r)} min</span>
                  <button
                    className="btn quiet small icon"
                    aria-label="Delete this record"
                    onClick={() => op("activity.delete", { id: r.id })}
                  >
                    <Trash2 aria-hidden />
                  </button>
                </div>
              ))}
            </div>
          </section>
        )}
      </div>
      {clearing && (
        <Confirm
          title="Delete all activity records?"
          confirmLabel="Delete all"
          danger
          onClose={() => setClearing(false)}
          onConfirm={async () => {
            setClearing(false);
            const out = await op<{ scope: string }>("activity.delete", {});
            setNotice(out.scope);
          }}
        >
          Every record of which application was in front is removed here. Focus sessions are kept.
        </Confirm>
      )}
    </div>
  );
}
