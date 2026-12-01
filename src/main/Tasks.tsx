// P05 Tasks: the authoritative task list.
import { Check, ListTodo, Pencil, Play, Plus, Trash2 } from "lucide-react";
import { useState } from "react";
import { useView } from "../app/nav";
import { errorText, op } from "../core/api";
import { dayLabel, todayDate, useFocus, useTasks, type Task } from "../core/ext";
import { FocusCard } from "../design/Focus";
import { Confirm, Dialog, Empty, Field, Notice } from "../design/ui";

const PRIORITY = ["", "Low", "Medium", "High"];

export function TaskRow(props: {
  task: Task;
  onEdit?: (t: Task) => void;
  onDelete?: (t: Task) => void;
  showPlan?: boolean;
}) {
  const { task } = props;
  const { session } = useFocus();
  const done = task.status === "done";
  const overdue = !done && task.due_date != null && task.due_date < todayDate();
  return (
    <div className="record">
      <button
        className="check"
        role="checkbox"
        aria-checked={done}
        aria-label={done ? `Mark ${task.title} as not done` : `Complete ${task.title}`}
        onClick={() => op(done ? "task.reopen" : "task.complete", { id: task.id })}
      >
        {done && <Check aria-hidden />}
      </button>
      <div className="grow">
        <div className={`record-title ${done ? "done" : ""}`}>{task.title}</div>
        {(task.due_date || task.priority > 0 || task.project || task.estimate_minutes || task.notes) && (
          <div className="record-meta">
            {task.priority > 0 && (
              <span className={`chip ${task.priority === 3 ? "warning" : ""}`}>
                {PRIORITY[task.priority]}
              </span>
            )}
            {task.due_date && (
              <span className={`chip ${overdue ? "danger" : ""}`}>Due {dayLabel(task.due_date)}</span>
            )}
            {props.showPlan && task.planned_date && (
              <span className="chip info">Planned {dayLabel(task.planned_date)}</span>
            )}
            {task.project && <span className="chip">{task.project}</span>}
            {task.estimate_minutes ? <span>{task.estimate_minutes} min</span> : null}
            {task.notes && (
              <span className="truncate" style={{ maxWidth: 320 }}>
                {task.notes}
              </span>
            )}
          </div>
        )}
      </div>
      <div className="record-actions">
        {!done && !session && (
          <button
            className="btn quiet small icon"
            aria-label={`Start a focus session on ${task.title}`}
            title={`Focus on this for ${task.estimate_minutes ?? 25} minutes`}
            onClick={() =>
              op("focus.start", { minutes: task.estimate_minutes ?? 25, task_id: task.id }).catch(() => {})
            }
          >
            <Play aria-hidden />
          </button>
        )}
        {props.onEdit && (
          <button
            className="btn quiet small icon"
            aria-label={`Edit ${task.title}`}
            title="Edit"
            onClick={() => props.onEdit!(task)}
          >
            <Pencil aria-hidden />
          </button>
        )}
        {props.onDelete && (
          <button
            className="btn quiet small icon"
            aria-label={`Delete ${task.title}`}
            title="Delete"
            onClick={() => props.onDelete!(task)}
          >
            <Trash2 aria-hidden />
          </button>
        )}
      </div>
    </div>
  );
}

export function TaskEditor({
  task,
  onClose,
  defaults,
}: {
  task: Task | null;
  onClose: () => void;
  defaults?: Partial<Task>;
}) {
  const [form, setForm] = useState({
    title: task?.title ?? "",
    notes: task?.notes ?? "",
    priority: task?.priority ?? 0,
    due_date: task?.due_date ?? defaults?.due_date ?? "",
    planned_date: task?.planned_date ?? defaults?.planned_date ?? "",
    estimate_minutes: task?.estimate_minutes ?? "",
    project: task?.project ?? "",
  });
  const [error, setError] = useState<string | null>(null);
  const set = (patch: Partial<typeof form>) => setForm({ ...form, ...patch });
  const save = async () => {
    const input = {
      ...form,
      estimate_minutes: form.estimate_minutes === "" ? null : Number(form.estimate_minutes),
    };
    try {
      if (task) await op("task.update", { id: task.id, ...input });
      else await op("task.create", input);
      onClose();
    } catch (e) {
      setError(errorText(e));
    }
  };
  return (
    <Dialog
      title={task ? "Edit task" : "New task"}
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
      <Field label="Notes">
        {(id) => (
          <textarea
            id={id}
            className="textarea"
            rows={2}
            value={form.notes}
            onChange={(e) => set({ notes: e.target.value })}
          />
        )}
      </Field>
      <div className="grid-2">
        <Field label="Due">
          {(id) => (
            <input
              id={id}
              className="input"
              type="date"
              value={form.due_date}
              onChange={(e) => set({ due_date: e.target.value })}
            />
          )}
        </Field>
        <Field label="Planned for">
          {(id) => (
            <input
              id={id}
              className="input"
              type="date"
              value={form.planned_date}
              onChange={(e) => set({ planned_date: e.target.value })}
            />
          )}
        </Field>
        <Field label="Priority">
          {(id) => (
            <select
              id={id}
              className="select"
              value={form.priority}
              onChange={(e) => set({ priority: Number(e.target.value) })}
            >
              <option value={0}>None</option>
              <option value={1}>Low</option>
              <option value={2}>Medium</option>
              <option value={3}>High</option>
            </select>
          )}
        </Field>
        <Field label="Estimate (minutes)">
          {(id) => (
            <input
              id={id}
              className="input"
              type="number"
              min={0}
              value={form.estimate_minutes}
              onChange={(e) => set({ estimate_minutes: e.target.value })}
            />
          )}
        </Field>
      </div>
      <Field label="Project">
        {(id) => (
          <input
            id={id}
            className="input"
            value={form.project}
            onChange={(e) => set({ project: e.target.value })}
          />
        )}
      </Field>
      {error && <Notice tone="danger">{error}</Notice>}
    </Dialog>
  );
}

export function TasksPage() {
  const tasks = useTasks();
  const [view, setView] = useView("P05", { show: "open", project: "" });
  const [quick, setQuick] = useState("");
  const [editing, setEditing] = useState<Task | "new" | null>(null);
  const [deleting, setDeleting] = useState<Task | null>(null);
  const [error, setError] = useState<string | null>(null);
  const all = tasks.data ?? [];
  const projects = [...new Set(all.map((t) => t.project).filter(Boolean))].sort();
  const [filter, setFilter] = useState("");
  const needle = filter.trim().toLowerCase();
  const shown = all.filter(
    (t) =>
      (view.show === "all" || t.status === view.show) &&
      (!view.project || t.project === view.project) &&
      (!needle || `${t.title}\n${t.notes ?? ""}`.toLowerCase().includes(needle)),
  );
  const openCount = all.filter((t) => t.status === "open").length;

  const add = async () => {
    if (!quick.trim()) return;
    try {
      await op("task.create", { title: quick, project: view.project });
      setQuick("");
      setError(null);
    } catch (e) {
      setError(errorText(e));
    }
  };

  return (
    <div className="page">
      <div className="page-inner">
        <div className="page-head">
          <div>
            <h1>Tasks</h1>
            <p>{openCount === 0 ? "Nothing open." : `${openCount} open.`}</p>
          </div>
          <button className="btn" onClick={() => setEditing("new")}>
            <Plus aria-hidden /> New task with details
          </button>
        </div>
        <section className="section">
          <FocusCard tasks={all} />
        </section>
        <div className="inline-add">
          <input
            className="input"
            aria-label="New task"
            placeholder="Add a task and press Enter"
            value={quick}
            onChange={(e) => setQuick(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && add()}
          />
          <button className="btn primary" onClick={add} disabled={!quick.trim()}>
            Add
          </button>
        </div>
        {error && <Notice tone="danger">{error}</Notice>}
        <div className="toolbar">
          <div className="segmented" role="radiogroup" aria-label="Show">
            {[
              ["open", "Open"],
              ["done", "Done"],
              ["all", "All"],
            ].map(([value, label]) => (
              <button
                key={value}
                role="radio"
                aria-checked={view.show === value}
                onClick={() => setView({ show: value })}
              >
                {label}
              </button>
            ))}
          </div>
          {projects.length > 0 && (
            <select
              className="select"
              aria-label="Project"
              value={view.project}
              onChange={(e) => setView({ project: e.target.value })}
            >
              <option value="">All projects</option>
              {projects.map((p) => (
                <option key={p} value={p}>
                  {p}
                </option>
              ))}
            </select>
          )}
          {all.length > 5 && (
            <input
              className="input"
              type="search"
              aria-label="Filter tasks"
              placeholder="Filter by title or notes"
              value={filter}
              onChange={(e) => setFilter(e.target.value)}
              style={{ flex: 1, minWidth: 160 }}
            />
          )}
        </div>
        {shown.length === 0 ? (
          <Empty
            icon={<ListTodo aria-hidden />}
            title={
              needle
                ? `No task matches "${filter.trim()}"`
                : view.show === "done"
                  ? "Nothing completed yet"
                  : "No tasks here"
            }
          >
            {needle ? "Change or clear the filter." : "Add one above, or ask the character to."}
          </Empty>
        ) : (
          <div className="records">
            {shown.map((t) => (
              <TaskRow key={t.id} task={t} onEdit={setEditing} onDelete={setDeleting} showPlan />
            ))}
          </div>
        )}
      </div>
      {editing && <TaskEditor task={editing === "new" ? null : editing} onClose={() => setEditing(null)} />}
      {deleting && (
        <Confirm
          title="Delete this task?"
          confirmLabel="Delete"
          danger
          onClose={() => setDeleting(null)}
          onConfirm={() => {
            void op("task.delete", { id: deleting.id });
            setDeleting(null);
          }}
        >
          "{deleting.title}" is removed for good. Focus sessions recorded for it are kept without the link.
        </Confirm>
      )}
    </div>
  );
}
