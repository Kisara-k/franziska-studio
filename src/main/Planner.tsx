// P01 Today and P04 Planner. Today is the daily action hub; Planner allocates time over the
// day and week. Both read the same plan and the same tasks; neither keeps its own copy.
import { CalendarDays, ChevronLeft, ChevronRight, Plus, Sun, Trash2 } from "lucide-react";
import { useState } from "react";
import { nav, useView } from "../app/nav";
import { errorText, op, useQuery } from "../core/api";
import { addDays, dayLabel, todayDate, useFocus, useReminders, useTasks, type Task } from "../core/ext";
import { isOn, useModules } from "../core/modules";
import { useProviderStatus } from "../core/state";
import { FocusCard } from "../design/Focus";
import { Dialog, Empty, Field, Notice } from "../design/ui";
import { TaskEditor, TaskRow } from "./Tasks";
import { TodayExtras } from "./TodayExtras";

export interface PlanEvent {
  id: string;
  title: string;
  date: string;
  start_time: string;
  end_time: string;
  notes: string;
}

export interface DayPlan {
  date: string;
  events: PlanEvent[];
  planned: Task[];
  due_unplanned: Task[];
  available_minutes: number;
  committed_minutes: number;
  planned_minutes: number;
  free_minutes: number;
  unestimated_tasks: number;
}

export interface NextUp {
  now: string;
  next_event: PlanEvent | null;
  candidates: { task: Task; reason: string }[];
  free_minutes: number;
}

const PLAN_TOPICS = ["task.changed", "plan.changed", "settings.changed"];

export function useDayPlan(date: string) {
  return useQuery<DayPlan>("plan.day", { date }, PLAN_TOPICS);
}

export function useNextUp() {
  return useQuery<NextUp>("plan.next", null, [...PLAN_TOPICS, "focus.changed"]);
}

function hours(minutes: number): string {
  const sign = minutes < 0 ? "-" : "";
  const m = Math.abs(minutes);
  return `${sign}${Math.floor(m / 60)} h ${m % 60} min`;
}

function TimeBudget({ plan }: { plan: DayPlan }) {
  const over = plan.free_minutes < 0;
  return (
    <div className="record-meta" style={{ marginTop: 0 }}>
      <span className={`chip ${over ? "danger" : "ok"}`}>
        {over ? `Over by ${hours(-plan.free_minutes)}` : `${hours(plan.free_minutes)} free`}
      </span>
      <span>
        {hours(plan.planned_minutes)} planned, {hours(plan.committed_minutes)} committed, of{" "}
        {hours(plan.available_minutes)}
      </span>
      {plan.unestimated_tasks > 0 && <span>{plan.unestimated_tasks} planned without an estimate</span>}
    </div>
  );
}

function EventRow({ event, onEdit }: { event: PlanEvent; onEdit: (e: PlanEvent) => void }) {
  return (
    <div className="record">
      <span className="mono muted" style={{ width: 92, flex: "none" }}>
        {event.start_time} - {event.end_time}
      </span>
      <div className="grow">
        <div className="record-title">{event.title}</div>
        {event.notes && <div className="hint">{event.notes}</div>}
      </div>
      <div className="record-actions">
        <button className="btn quiet small" onClick={() => onEdit(event)}>
          Edit
        </button>
        <button
          className="btn quiet small icon"
          aria-label={`Remove ${event.title}`}
          onClick={() => op("plan.event_delete", { id: event.id })}
        >
          <Trash2 aria-hidden />
        </button>
      </div>
    </div>
  );
}

function EventEditor({
  event,
  date,
  onClose,
}: {
  event: PlanEvent | null;
  date: string;
  onClose: () => void;
}) {
  const [form, setForm] = useState({
    title: event?.title ?? "",
    date: event?.date ?? date,
    start_time: event?.start_time ?? "10:00",
    end_time: event?.end_time ?? "11:00",
    notes: event?.notes ?? "",
  });
  const [error, setError] = useState<string | null>(null);
  const set = (patch: Partial<typeof form>) => setForm({ ...form, ...patch });
  const save = () =>
    op("plan.event_save", { id: event?.id, ...form }).then(onClose, (e) => setError(errorText(e)));
  return (
    <Dialog
      title={event ? "Edit commitment" : "New commitment"}
      onClose={onClose}
      actions={
        <>
          <button className="btn" onClick={onClose}>
            Cancel
          </button>
          <button className="btn primary" disabled={!form.title.trim()} onClick={save}>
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
      <Field label="Day">
        {(id) => (
          <input
            id={id}
            className="input"
            type="date"
            value={form.date}
            onChange={(e) => set({ date: e.target.value })}
          />
        )}
      </Field>
      <div className="grid-2">
        <Field label="From">
          {(id) => (
            <input
              id={id}
              className="input"
              type="time"
              value={form.start_time}
              onChange={(e) => set({ start_time: e.target.value })}
            />
          )}
        </Field>
        <Field label="Until">
          {(id) => (
            <input
              id={id}
              className="input"
              type="time"
              value={form.end_time}
              onChange={(e) => set({ end_time: e.target.value })}
            />
          )}
        </Field>
      </div>
      <Field label="Notes">
        {(id) => (
          <input
            id={id}
            className="input"
            value={form.notes}
            onChange={(e) => set({ notes: e.target.value })}
          />
        )}
      </Field>
      {error && <Notice tone="danger">{error}</Notice>}
    </Dialog>
  );
}

/** Controls that plan one task onto a day and time, or take it off the plan. */
function PlanControl({ task, date }: { task: Task & { planned_time?: string | null }; date: string }) {
  const move = (planned_date: string, planned_time?: string | null) =>
    op("plan.move", {
      changes: [{ task_id: task.id, planned_date, planned_time: planned_time ?? null }],
    }).catch(() => {});
  if (task.planned_date === date) {
    return (
      <>
        <input
          className="input"
          type="time"
          aria-label={`Time for ${task.title}`}
          style={{ height: 24, width: 104 }}
          value={task.planned_time ?? ""}
          onChange={(e) => move(date, e.target.value)}
        />
        <button
          className="btn small quiet"
          onClick={() => move(addDays(date, 1), null)}
          title="Move to the next day"
        >
          Next day
        </button>
        <button className="btn small quiet" onClick={() => move("")} title="Take it off the plan">
          Unplan
        </button>
      </>
    );
  }
  return (
    <button className="btn small" onClick={() => move(date)}>
      Plan for {dayLabel(date).toLowerCase()}
    </button>
  );
}

function DayView({ date }: { date: string }) {
  const plan = useDayPlan(date).data;
  const tasks = useTasks().data ?? [];
  const [editingEvent, setEditingEvent] = useState<PlanEvent | "new" | null>(null);
  const [editingTask, setEditingTask] = useState<Task | "new" | null>(null);
  if (!plan) return null;
  const backlog = tasks.filter(
    (t) => t.status === "open" && !t.planned_date && !plan.due_unplanned.some((d) => d.id === t.id),
  );
  return (
    <>
      <TimeBudget plan={plan} />
      <section className="section">
        <div className="row" style={{ justifyContent: "space-between" }}>
          <h2>Commitments</h2>
          <button className="btn small" onClick={() => setEditingEvent("new")}>
            <Plus aria-hidden /> Add
          </button>
        </div>
        {plan.events.length === 0 ? (
          <p className="hint">Nothing fixed on this day.</p>
        ) : (
          <div className="records">
            {plan.events.map((e) => (
              <EventRow key={e.id} event={e} onEdit={setEditingEvent} />
            ))}
          </div>
        )}
      </section>
      <section className="section">
        <div className="row" style={{ justifyContent: "space-between" }}>
          <h2>Planned tasks</h2>
          <button className="btn small" onClick={() => setEditingTask("new")}>
            <Plus aria-hidden /> New task
          </button>
        </div>
        {plan.planned.length === 0 ? (
          <p className="hint">No tasks are planned for this day. Plan some from the lists below.</p>
        ) : (
          <div className="records">
            {plan.planned.map((t) => (
              <div key={t.id}>
                <TaskRow task={t} onEdit={setEditingTask} />
                <div className="row" style={{ padding: "2px 0 6px 42px", flexWrap: "wrap" }}>
                  <PlanControl task={t} date={date} />
                </div>
              </div>
            ))}
          </div>
        )}
      </section>
      {plan.due_unplanned.length > 0 && (
        <section className="section">
          <h2>Due or overdue, not planned</h2>
          <div className="records">
            {plan.due_unplanned.map((t) => (
              <div key={t.id}>
                <TaskRow task={t} onEdit={setEditingTask} />
                <div className="row" style={{ padding: "2px 0 6px 42px" }}>
                  <PlanControl task={t} date={date} />
                </div>
              </div>
            ))}
          </div>
        </section>
      )}
      {backlog.length > 0 && (
        <section className="section">
          <h2>Not planned yet</h2>
          <div className="records">
            {backlog.slice(0, 12).map((t) => (
              <div className="record" key={t.id}>
                <div className="grow record-title">{t.title}</div>
                <div className="record-actions">
                  <PlanControl task={t} date={date} />
                </div>
              </div>
            ))}
          </div>
          {backlog.length > 12 && (
            <button className="linkbtn" onClick={() => nav.openMain("P05")}>
              {backlog.length - 12} more in Tasks
            </button>
          )}
        </section>
      )}
      {editingEvent && (
        <EventEditor
          event={editingEvent === "new" ? null : editingEvent}
          date={date}
          onClose={() => setEditingEvent(null)}
        />
      )}
      {editingTask && (
        <TaskEditor
          task={editingTask === "new" ? null : editingTask}
          defaults={{ planned_date: date }}
          onClose={() => setEditingTask(null)}
        />
      )}
    </>
  );
}

function WeekView({ from, onPick }: { from: string; onPick: (date: string) => void }) {
  const week = useQuery<DayPlan[]>("plan.week", { from }, PLAN_TOPICS).data ?? [];
  return (
    <div className="week">
      {week.map((day) => (
        <button
          key={day.date}
          className="week-day"
          data-today={day.date === todayDate()}
          onClick={() => onPick(day.date)}
        >
          <div className="week-head">{dayLabel(day.date)}</div>
          <div className={`chip ${day.free_minutes < 0 ? "danger" : ""}`}>
            {day.free_minutes < 0 ? `Over ${hours(-day.free_minutes)}` : `${hours(day.free_minutes)} free`}
          </div>
          {day.events.map((e) => (
            <div key={e.id} className="week-item event truncate">
              {e.start_time} {e.title}
            </div>
          ))}
          {day.planned.map((t) => (
            <div key={t.id} className={`week-item truncate ${t.status === "done" ? "done" : ""}`}>
              {t.title}
            </div>
          ))}
          {day.due_unplanned.length > 0 && (
            <div className="hint">{day.due_unplanned.length} due, unplanned</div>
          )}
        </button>
      ))}
    </div>
  );
}

export function PlannerPage() {
  const [view, setView] = useView("P04", { date: todayDate(), mode: "day" });
  const tasks = useTasks().data ?? [];
  const step = view.mode === "week" ? 7 : 1;
  return (
    <div className="page">
      <div className="page-inner" style={{ maxWidth: view.mode === "week" ? 1100 : 760 }}>
        <div className="page-head">
          <div>
            <h1>Planner</h1>
          </div>
          <div className="segmented" role="radiogroup" aria-label="View">
            <button role="radio" aria-checked={view.mode === "day"} onClick={() => setView({ mode: "day" })}>
              Day
            </button>
            <button
              role="radio"
              aria-checked={view.mode === "week"}
              onClick={() => setView({ mode: "week" })}
            >
              Week
            </button>
          </div>
        </div>
        <div className="toolbar">
          <button
            className="btn icon"
            aria-label="Earlier"
            onClick={() => setView({ date: addDays(view.date, -step) })}
          >
            <ChevronLeft aria-hidden />
          </button>
          <button className="btn" onClick={() => setView({ date: todayDate() })}>
            Today
          </button>
          <button
            className="btn icon"
            aria-label="Later"
            onClick={() => setView({ date: addDays(view.date, step) })}
          >
            <ChevronRight aria-hidden />
          </button>
          <input
            className="input"
            type="date"
            aria-label="Day"
            value={view.date}
            onChange={(e) => e.target.value && setView({ date: e.target.value })}
          />
          <strong>{view.mode === "week" ? `Week from ${dayLabel(view.date)}` : dayLabel(view.date)}</strong>
        </div>
        <section className="section">
          <FocusCard tasks={tasks} />
        </section>
        {view.mode === "day" ? (
          <DayView date={view.date} />
        ) : (
          <WeekView from={view.date} onPick={(date) => setView({ date, mode: "day" })} />
        )}
      </div>
    </div>
  );
}

export function TodayPage() {
  const date = todayDate();
  const plan = useDayPlan(date).data;
  const next = useNextUp().data;
  const tasks = useTasks().data ?? [];
  const reminders = (useReminders().data ?? []).filter(
    (r) =>
      r.status === "due" ||
      (r.status === "scheduled" &&
        r.due_at.slice(0, 10) <= new Date(Date.now() + 86400000).toISOString().slice(0, 10)),
  );
  const { session } = useFocus();
  const provider = useProviderStatus().data;
  const [quick, setQuick] = useState("");
  const [ask, setAsk] = useState("");
  const [editing, setEditing] = useState<Task | null>(null);
  const [error, setError] = useState<string | null>(null);
  const top = next?.candidates[0];
  // Each part of Today belongs to a module and leaves with it.
  const { enabled } = useModules();
  const on = (key: string) => isOn(enabled, key);

  const addTask = () =>
    quick.trim() &&
    op("task.create", { title: quick, planned_date: date }).then(
      () => setQuick(""),
      (e) => setError(errorText(e)),
    );
  const askCharacter = async () => {
    if (!ask.trim()) return;
    try {
      const sent = await op<{ thread_id: string }>("conversation.send", { text: ask });
      setAsk("");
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
            <h1>Today</h1>
            <p>{new Date().toLocaleDateString([], { weekday: "long", month: "long", day: "numeric" })}</p>
          </div>
          {on("planner") && (
            <button className="btn" onClick={() => nav.openMain("P04")}>
              <CalendarDays aria-hidden /> Plan the day
            </button>
          )}
        </div>
        {error && <Notice tone="danger">{error}</Notice>}

        <div className="grid-2">
          {on("tasks") && (
            <section className="section">
              <h2>Next</h2>
              {top ? (
                <>
                  <div className="record-title" style={{ fontSize: "var(--text-lg)", marginTop: 4 }}>
                    {top.task.title}
                  </div>
                  <div className="hint">{top.reason}</div>
                  {!session && on("focus") && (
                    <button
                      className="btn primary small"
                      style={{ marginTop: 8 }}
                      onClick={() =>
                        op("focus.start", {
                          minutes: top.task.estimate_minutes ?? 25,
                          task_id: top.task.id,
                        }).catch((e) => setError(errorText(e)))
                      }
                    >
                      Focus on it
                    </button>
                  )}
                </>
              ) : (
                <p className="hint">Nothing is planned, due or marked important.</p>
              )}
              {next?.next_event && (
                <div className="hint" style={{ marginTop: 8 }}>
                  Next commitment: {next.next_event.start_time} {next.next_event.title}
                </div>
              )}
            </section>
          )}
          {(on("focus") || on("planner")) && (
            <section className="section">
              {on("focus") && <FocusCard tasks={tasks} />}
              {plan && on("planner") && (
                <div style={{ marginTop: 10 }}>
                  <TimeBudget plan={plan} />
                </div>
              )}
            </section>
          )}
        </div>

        {(on("tasks") || on("planner")) && (
          <section className="section">
            <h2>
              {on("tasks") && on("planner") ? "Schedule and tasks" : on("tasks") ? "Tasks" : "Schedule"}
            </h2>
            {plan && plan.events.length + plan.planned.length + plan.due_unplanned.length === 0 ? (
              <Empty icon={<Sun aria-hidden />} title="An open day">
                Add a task below, or plan the day in Planner.
              </Empty>
            ) : (
              <div className="records">
                {plan?.events.map((e) => (
                  <div className="record" key={e.id}>
                    <span className="mono muted" style={{ width: 92, flex: "none" }}>
                      {e.start_time} - {e.end_time}
                    </span>
                    <div className="grow record-title">{e.title}</div>
                  </div>
                ))}
                {plan?.planned.map((t) => (
                  <TaskRow key={t.id} task={t} onEdit={setEditing} />
                ))}
                {plan?.due_unplanned.map((t) => (
                  <TaskRow key={t.id} task={t} onEdit={setEditing} />
                ))}
              </div>
            )}
            {on("tasks") && (
              <div className="inline-add" style={{ marginTop: 8 }}>
                <input
                  className="input"
                  aria-label="New task for today"
                  placeholder="Add a task for today"
                  value={quick}
                  onChange={(e) => setQuick(e.target.value)}
                  onKeyDown={(e) => e.key === "Enter" && addTask()}
                />
                <button className="btn" onClick={addTask} disabled={!quick.trim()}>
                  Add
                </button>
              </div>
            )}
          </section>
        )}

        {on("reminders") && reminders.length > 0 && (
          <section className="section">
            <h2>Reminders</h2>
            <div className="records">
              {reminders.slice(0, 6).map((r) => (
                <div className="record" key={r.id}>
                  <div className="grow">
                    <div className="record-title">{r.text}</div>
                    <div className="record-meta">
                      <span className={`chip ${r.status === "due" ? "warning" : ""}`}>
                        {r.status === "due"
                          ? "Due now"
                          : new Date(r.due_at).toLocaleString([], {
                              weekday: "short",
                              hour: "2-digit",
                              minute: "2-digit",
                            })}
                      </span>
                    </div>
                  </div>
                  {r.status === "due" && (
                    <div className="record-actions">
                      <button className="btn small" onClick={() => op("reminder.dismiss", { id: r.id })}>
                        Dismiss
                      </button>
                      <button
                        className="btn small"
                        onClick={() => op("reminder.snooze", { id: r.id, minutes: 30 })}
                      >
                        Snooze 30 min
                      </button>
                    </div>
                  )}
                </div>
              ))}
            </div>
          </section>
        )}

        <TodayExtras />

        <section className="section">
          <h2>Ask the character</h2>
          {provider && !provider.configured ? (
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
          ) : (
            <div className="inline-add" style={{ marginTop: 6 }}>
              <input
                className="input"
                aria-label="Ask the character"
                placeholder="What should I do next? Plan my afternoon..."
                value={ask}
                onChange={(e) => setAsk(e.target.value)}
                onKeyDown={(e) => e.key === "Enter" && askCharacter()}
              />
              <button className="btn primary" onClick={askCharacter} disabled={!ask.trim()}>
                Ask
              </button>
            </div>
          )}
        </section>
      </div>
      {editing && <TaskEditor task={editing} onClose={() => setEditing(null)} />}
    </div>
  );
}
