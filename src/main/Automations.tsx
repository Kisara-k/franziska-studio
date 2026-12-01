// P12 Automations: the rules the user configured, what each is waiting for, and what each
// run actually did. Rules are saved here and nowhere else; the character cannot change them.
import { Pencil, Play, Plus, Trash2, Zap } from "lucide-react";
import { useState } from "react";
import { nav } from "../app/nav";
import { errorText, op, useQuery } from "../core/api";
import { Confirm, Dialog, Empty, Field, Notice, Toggle, formatTime } from "../design/ui";

type Trigger =
  | { kind: "time"; at: string; days: number[] }
  | { kind: "day_start" }
  | { kind: "focus_completed" }
  | { kind: "task_completed" }
  | { kind: "activity"; minutes: number }
  | { kind: "topic_idle"; days: number };

type Action =
  | { kind: "notify"; title: string; body: string }
  | { kind: "operation"; op: string; input: Record<string, unknown> }
  | { kind: "overview" }
  | { kind: "review" }
  | { kind: "break_suggestion" }
  | { kind: "resume_suggestion" }
  | { kind: "follow_up" };

type Condition = { kind: "open_tasks" } | { kind: "no_focus_session" };

interface Run {
  id: string;
  rule_id: string;
  rule_name: string;
  due_at: string;
  status: "running" | "completed" | "failed" | "skipped" | "missed" | "interrupted";
  detail: string;
  spoke: boolean;
}

interface Draft {
  id?: string;
  name: string;
  trigger: Trigger;
  conditions: Condition[];
  action: Action;
  notify: boolean;
  speak: boolean;
}

interface Rule extends Draft {
  id: string;
  enabled: boolean;
  blocked: string | null;
  next_at: string | null;
  last_run: Run | null;
}

interface Template extends Draft {
  key: string;
  about: string;
}

interface Catalogue {
  templates: Template[];
  operations: { op: string; label: string }[];
}

const WEEKDAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const TOPICS = ["automation.changed", "settings.changed"];

const TRIGGERS: { kind: Trigger["kind"]; label: string }[] = [
  { kind: "time", label: "At a time of day" },
  { kind: "day_start", label: "When the day starts" },
  { kind: "focus_completed", label: "When a focus session completes" },
  { kind: "task_completed", label: "When a task is completed" },
  { kind: "activity", label: "After a long stretch of activity" },
  { kind: "topic_idle", label: "When an ongoing topic has been quiet, or a remembered day arrives" },
];

const ACTIONS: { kind: Action["kind"]; label: string }[] = [
  { kind: "notify", label: "Notify me" },
  { kind: "operation", label: "Do something" },
  { kind: "overview", label: "Show the day's overview" },
  { kind: "review", label: "Invite me to review the day" },
  { kind: "resume_suggestion", label: "Suggest what to pick up" },
  { kind: "break_suggestion", label: "Suggest a break" },
  { kind: "follow_up", label: "Follow up on the topic" },
];

/** The actions that make sense for a trigger. The core enforces the same pairs. */
function actionsFor(trigger: Trigger["kind"]): Action["kind"][] {
  if (trigger === "topic_idle") return ["follow_up"];
  const general: Action["kind"][] = ["notify", "operation", "overview", "review", "resume_suggestion"];
  return trigger === "activity" ? ["break_suggestion", "notify"] : general;
}

const canSpeak = (kind: Action["kind"]) => kind !== "notify" && kind !== "operation";

function newTrigger(kind: Trigger["kind"]): Trigger {
  if (kind === "time") return { kind, at: "08:30", days: [0, 1, 2, 3, 4] };
  if (kind === "activity") return { kind, minutes: 90 };
  if (kind === "topic_idle") return { kind, days: 3 };
  return { kind };
}

function newAction(kind: Action["kind"]): Action {
  if (kind === "notify") return { kind, title: "", body: "" };
  if (kind === "operation") return { kind, op: "focus.start", input: { minutes: 25 } };
  return { kind };
}

function defaultInput(operation: string): Record<string, unknown> {
  if (operation === "focus.start") return { minutes: 25 };
  if (operation === "task.create") return { title: "" };
  if (operation === "reminder.create") return { text: "", in_minutes: 30 };
  if (operation === "character.set_visible") return { visible: true };
  return {};
}

function triggerText(t: Trigger): string {
  switch (t.kind) {
    case "time": {
      const days =
        t.days.length === 7
          ? "every day"
          : t.days.join() === "0,1,2,3,4"
            ? "on weekdays"
            : `on ${t.days.map((d) => WEEKDAYS[d]).join(", ")}`;
      return `At ${t.at} ${days}`;
    }
    case "day_start":
      return "When the day starts";
    case "focus_completed":
      return "When a focus session completes";
    case "task_completed":
      return "When a task is completed";
    case "activity":
      return `After ${t.minutes} minutes of activity`;
    case "topic_idle":
      return `When a topic is quiet for ${t.days} ${t.days === 1 ? "day" : "days"}`;
  }
}

function actionText(a: Action, operations: Catalogue["operations"]): string {
  if (a.kind === "notify") return `Notify: ${a.title}`;
  if (a.kind === "operation") return operations.find((o) => o.op === a.op)?.label ?? a.op;
  return ACTIONS.find((x) => x.kind === a.kind)?.label ?? a.kind;
}

const STATUS: Record<Run["status"], { label: string; tone: string }> = {
  running: { label: "Running", tone: "info" },
  completed: { label: "Done", tone: "ok" },
  failed: { label: "Failed", tone: "danger" },
  skipped: { label: "Skipped", tone: "" },
  missed: { label: "Missed", tone: "warning" },
  interrupted: { label: "Interrupted", tone: "warning" },
};

function StatusChip({ run }: { run: Run }) {
  const s = STATUS[run.status];
  return <span className={`chip ${s.tone}`}>{s.label}</span>;
}

function OperationFields(props: {
  action: Extract<Action, { kind: "operation" }>;
  onChange: (a: Action) => void;
}) {
  const { action, onChange } = props;
  const input = action.input ?? {};
  const set = (patch: Record<string, unknown>) => onChange({ ...action, input: { ...input, ...patch } });
  const number = (key: string, label: string, min: number, max: number) => (
    <Field label={label}>
      {(id) => (
        <input
          id={id}
          className="input"
          type="number"
          min={min}
          max={max}
          style={{ width: "9ch" }}
          value={Number(input[key] ?? min)}
          onChange={(e) => set({ [key]: Number(e.target.value) })}
        />
      )}
    </Field>
  );
  const text = (key: string, label: string) => (
    <Field label={label}>
      {(id) => (
        <input
          id={id}
          className="input"
          value={String(input[key] ?? "")}
          onChange={(e) => set({ [key]: e.target.value })}
        />
      )}
    </Field>
  );
  switch (action.op) {
    case "focus.start":
      return number("minutes", "Minutes", 1, 600);
    case "task.create":
      return text("title", "Task title");
    case "reminder.create":
      return (
        <>
          {text("text", "Reminder text")}
          {number("in_minutes", "Minutes after the rule runs", 1, 1440)}
        </>
      );
    case "character.set_visible":
      return (
        <Field label="Character">
          {(id) => (
            <select
              id={id}
              className="select"
              value={input.visible === false ? "hide" : "show"}
              onChange={(e) => set({ visible: e.target.value === "show" })}
            >
              <option value="show">Show</option>
              <option value="hide">Hide</option>
            </select>
          )}
        </Field>
      );
    default:
      return null;
  }
}

function RuleEditor(props: { draft: Draft; operations: Catalogue["operations"]; onClose: () => void }) {
  const [d, setD] = useState<Draft>(props.draft);
  const [error, setError] = useState<string | null>(null);
  const allowed = actionsFor(d.trigger.kind);
  const has = (kind: Condition["kind"]) => d.conditions.some((c) => c.kind === kind);
  const toggleCondition = (kind: Condition["kind"]) =>
    setD({
      ...d,
      conditions: has(kind) ? d.conditions.filter((c) => c.kind !== kind) : [...d.conditions, { kind }],
    });
  const setTrigger = (kind: Trigger["kind"]) => {
    const trigger = newTrigger(kind);
    const fits = actionsFor(kind);
    const action = fits.includes(d.action.kind) ? d.action : newAction(fits[0]);
    setD({ ...d, trigger, action, speak: d.speak && canSpeak(action.kind) });
  };
  const setAction = (action: Action) => setD({ ...d, action, speak: d.speak && canSpeak(action.kind) });
  const save = () =>
    op("automation.save", { ...d, enabled: d.id ? undefined : true }).then(props.onClose, (e) =>
      setError(errorText(e)),
    );
  const t = d.trigger;
  const a = d.action;
  return (
    <Dialog
      title={d.id ? "Edit rule" : "New rule"}
      onClose={props.onClose}
      actions={
        <>
          <button className="btn" onClick={props.onClose}>
            Cancel
          </button>
          <button className="btn primary" disabled={!d.name.trim()} onClick={save}>
            {d.id ? "Save" : "Save and turn on"}
          </button>
        </>
      }
    >
      <Field label="Name">
        {(id) => (
          <input
            id={id}
            className="input"
            value={d.name}
            onChange={(e) => setD({ ...d, name: e.target.value })}
          />
        )}
      </Field>
      <Field label="When">
        {(id) => (
          <select
            id={id}
            className="select"
            value={t.kind}
            onChange={(e) => setTrigger(e.target.value as Trigger["kind"])}
          >
            {TRIGGERS.map((x) => (
              <option key={x.kind} value={x.kind}>
                {x.label}
              </option>
            ))}
          </select>
        )}
      </Field>
      {t.kind === "time" && (
        <>
          <Field
            label="Time"
            hint="Found up to three hours late, it still runs. Later than that, it is listed as missed."
          >
            {(id) => (
              <input
                id={id}
                className="input"
                type="time"
                style={{ width: "16ch" }}
                value={t.at}
                onChange={(e) => setD({ ...d, trigger: { ...t, at: e.target.value } })}
              />
            )}
          </Field>
          <Field label="Days">
            {() => (
              <div className="row" style={{ flexWrap: "wrap" }}>
                {WEEKDAYS.map((day, i) => (
                  <button
                    key={day}
                    className="btn small"
                    aria-pressed={t.days.includes(i)}
                    onClick={() =>
                      setD({
                        ...d,
                        trigger: {
                          ...t,
                          days: t.days.includes(i) ? t.days.filter((x) => x !== i) : [...t.days, i].sort(),
                        },
                      })
                    }
                  >
                    {day}
                  </button>
                ))}
              </div>
            )}
          </Field>
        </>
      )}
      {t.kind === "activity" && (
        <Field
          label="Minutes of continuous activity"
          hint="Uses Activity History. Suggested at most once an hour."
        >
          {(id) => (
            <input
              id={id}
              className="input"
              type="number"
              min={10}
              max={600}
              style={{ width: "9ch" }}
              value={t.minutes}
              onChange={(e) => setD({ ...d, trigger: { ...t, minutes: Number(e.target.value) } })}
            />
          )}
        </Field>
      )}
      {t.kind === "topic_idle" && (
        <Field
          label="Days without a word about it"
          hint="Each topic is followed up once, at most one a day. Something remembered about a particular day is followed up on that day or the day after, whatever this number is."
        >
          {(id) => (
            <input
              id={id}
              className="input"
              type="number"
              min={1}
              max={90}
              style={{ width: "9ch" }}
              value={t.days}
              onChange={(e) => setD({ ...d, trigger: { ...t, days: Number(e.target.value) } })}
            />
          )}
        </Field>
      )}
      <Field label="Only if">
        {() => (
          <div className="row" style={{ flexWrap: "wrap" }}>
            <button
              className="btn small"
              aria-pressed={has("open_tasks")}
              onClick={() => toggleCondition("open_tasks")}
            >
              A task is open
            </button>
            <button
              className="btn small"
              aria-pressed={has("no_focus_session")}
              onClick={() => toggleCondition("no_focus_session")}
            >
              No focus session is running
            </button>
          </div>
        )}
      </Field>
      <Field label="Then">
        {(id) => (
          <select
            id={id}
            className="select"
            value={a.kind}
            onChange={(e) => setAction(newAction(e.target.value as Action["kind"]))}
          >
            {ACTIONS.filter((x) => allowed.includes(x.kind)).map((x) => (
              <option key={x.kind} value={x.kind}>
                {x.label}
              </option>
            ))}
          </select>
        )}
      </Field>
      {a.kind === "notify" && (
        <>
          <Field label="Title">
            {(id) => (
              <input
                id={id}
                className="input"
                value={a.title}
                onChange={(e) => setAction({ ...a, title: e.target.value })}
              />
            )}
          </Field>
          <Field label="Text (optional)">
            {(id) => (
              <input
                id={id}
                className="input"
                value={a.body}
                onChange={(e) => setAction({ ...a, body: e.target.value })}
              />
            )}
          </Field>
        </>
      )}
      {a.kind === "operation" && (
        <>
          <Field
            label="Action"
            hint="Runs exactly as saved here, also in quiet mode. Permissions can turn all such actions off."
          >
            {(id) => (
              <select
                id={id}
                className="select"
                value={a.op}
                onChange={(e) => setAction({ ...a, op: e.target.value, input: defaultInput(e.target.value) })}
              >
                {props.operations.map((o) => (
                  <option key={o.op} value={o.op}>
                    {o.label}
                  </option>
                ))}
              </select>
            )}
          </Field>
          <OperationFields action={a} onChange={setAction} />
        </>
      )}
      {a.kind === "operation" && (
        <div className="setting">
          <div className="label">
            <div>Notify me when it ran</div>
            <div className="hint">A failure is always reported.</div>
          </div>
          <div className="control">
            <Toggle
              label="Notify me when it ran"
              checked={d.notify}
              onChange={(notify) => setD({ ...d, notify })}
            />
          </div>
        </div>
      )}
      {canSpeak(a.kind) && (
        <div className="setting">
          <div className="label">
            <div>Let the character say something about it</div>
            <div className="hint">
              One short remark in the latest conversation, using only what the notification says. Never in
              quiet mode, and never with the character's initiative off.
            </div>
          </div>
          <div className="control">
            <Toggle
              label="Let the character speak"
              checked={d.speak}
              onChange={(speak) => setD({ ...d, speak })}
            />
          </div>
        </div>
      )}
      {error && <Notice tone="danger">{error}</Notice>}
    </Dialog>
  );
}

export function AutomationsPage() {
  const rules = useQuery<Rule[]>("automation.list", null, TOPICS).data;
  const catalogue = useQuery<Catalogue>("automation.templates", null, []).data;
  const runs = useQuery<Run[]>("automation.runs", null, ["automation.changed"]).data ?? [];
  const [editing, setEditing] = useState<Draft | null>(null);
  const [deleting, setDeleting] = useState<Rule | null>(null);
  const [error, setError] = useState<string | null>(null);
  if (!rules || !catalogue) return null;
  const operations = catalogue.operations;
  const blank: Draft = {
    name: "",
    trigger: newTrigger("time"),
    conditions: [],
    action: newAction("notify"),
    notify: true,
    speak: false,
  };
  const fail = (e: unknown) => setError(errorText(e));
  const fromTemplate = (t: Template): Draft => ({
    name: t.name,
    trigger: t.trigger,
    conditions: t.conditions,
    action: t.action,
    notify: t.notify,
    speak: t.speak,
  });
  return (
    <div className="page">
      <div className="page-inner">
        <div className="page-head">
          <div>
            <h1>Automations</h1>
            <p>Rules that act or suggest at a time or after an event. Each does only what you saved.</p>
          </div>
          <button className="btn primary" onClick={() => setEditing(blank)}>
            <Plus aria-hidden /> New rule
          </button>
        </div>
        {error && <Notice tone="danger">{error}</Notice>}
        {rules.length === 0 ? (
          <Empty icon={<Zap aria-hidden />} title="No rules yet">
            Start from one of the ready-made rules below, or make your own.
          </Empty>
        ) : (
          <div className="records">
            {rules.map((r) => (
              <div className="record" key={r.id}>
                <Toggle
                  label={`${r.name}: on or off`}
                  checked={r.enabled}
                  onChange={(enabled) => op("automation.set_enabled", { id: r.id, enabled }).catch(fail)}
                />
                <div className="grow">
                  <div className="record-title">{r.name}</div>
                  <div className="record-meta">
                    <span>{triggerText(r.trigger)}</span>
                    <span>{actionText(r.action, operations)}</span>
                    {r.speak && <span className="chip">Character may speak</span>}
                    {r.enabled && r.next_at && <span>Next {formatTime(r.next_at)}</span>}
                    {r.last_run && (
                      <span className="row" style={{ gap: 6 }}>
                        <StatusChip run={r.last_run} /> {formatTime(r.last_run.due_at)}
                      </span>
                    )}
                  </div>
                  {r.blocked && r.enabled && (
                    <div className="record-meta">
                      <span className="chip warning">Waiting</span>
                      <span>{r.blocked}</span>
                      <button
                        className="btn quiet small"
                        onClick={() => nav.openConfig(r.blocked?.includes("Permissions") ? "C10" : "C09")}
                      >
                        {r.blocked.includes("Permissions") ? "Open Permissions" : "Open Modules"}
                      </button>
                    </div>
                  )}
                </div>
                <div className="record-actions">
                  <button
                    className="btn small"
                    title="Run its action once, now. The trigger and conditions are skipped; quiet mode and permissions still apply."
                    onClick={() => op("automation.run_now", { id: r.id }).catch(fail)}
                  >
                    <Play aria-hidden /> Run now
                  </button>
                  <button
                    className="btn quiet small icon"
                    aria-label={`Edit ${r.name}`}
                    onClick={() => setEditing(r)}
                  >
                    <Pencil aria-hidden />
                  </button>
                  <button
                    className="btn quiet small icon"
                    aria-label={`Delete ${r.name}`}
                    onClick={() => setDeleting(r)}
                  >
                    <Trash2 aria-hidden />
                  </button>
                </div>
              </div>
            ))}
          </div>
        )}
        <section className="section">
          <h2>Ready-made rules</h2>
          <div className="records">
            {catalogue.templates.map((t) => (
              <div className="record" key={t.key}>
                <div className="grow">
                  <div className="record-title">{t.name}</div>
                  <div className="record-meta">
                    <span>{t.about}</span>
                  </div>
                </div>
                <div className="record-actions">
                  <button
                    className="btn small"
                    aria-label={`Use ${t.name}`}
                    onClick={() => setEditing(fromTemplate(t))}
                  >
                    <Plus aria-hidden /> Use
                  </button>
                </div>
              </div>
            ))}
          </div>
        </section>
        <section className="section">
          <h2>Recent runs</h2>
          {runs.length === 0 ? (
            <p className="hint">Nothing has run yet.</p>
          ) : (
            <div className="records">
              {runs.map((run) => (
                <div className="record" key={run.id}>
                  <div className="grow">
                    <div className="record-meta">
                      <StatusChip run={run} />
                      <span className="record-title">{run.rule_name}</span>
                      <span>{formatTime(run.due_at)}</span>
                      {run.spoke && <span className="chip">Character spoke</span>}
                    </div>
                    {run.detail && (
                      <div className="muted selectable" style={{ whiteSpace: "pre-wrap", marginTop: 2 }}>
                        {run.detail}
                      </div>
                    )}
                  </div>
                </div>
              ))}
            </div>
          )}
        </section>
      </div>
      {editing && <RuleEditor draft={editing} operations={operations} onClose={() => setEditing(null)} />}
      {deleting && (
        <Confirm
          title="Delete this rule?"
          confirmLabel="Delete"
          danger
          onClose={() => setDeleting(null)}
          onConfirm={() => {
            op("automation.delete", { id: deleting.id }).catch(fail);
            setDeleting(null);
          }}
        >
          "{deleting.name}" stops running. Its past runs stay listed, and nothing it already did is undone.
        </Confirm>
      )}
    </div>
  );
}
