// C07 Shortcuts and C08 Widgets.
import { Pencil, Play, Plus, Trash2 } from "lucide-react";
import { useState } from "react";
import { errorText, op, useEvent, useQuery } from "../core/api";
import { nav } from "../app/nav";
import { useModules } from "../core/modules";
import { useSetting } from "../core/state";
import { Confirm, Dialog, Field, HotkeyInput, Notice, Segmented, Setting, Toggle } from "../design/ui";

interface Shortcut {
  id: string;
  name: string;
  kind: "internal" | "launch" | "agent" | "automation";
  payload: { action?: string; target?: string; prompt?: string; rule_id?: string };
  hotkey: string | null;
  hotkey_error: string | null;
  in_wheel: boolean;
  enabled: boolean;
}

const KIND_LABEL = {
  internal: "Application action",
  launch: "Open on this computer",
  agent: "Ask the character",
  automation: "Run an automation rule",
};

export function Shortcuts() {
  const shortcuts = useQuery<Shortcut[]>("shortcut.list", null, ["shortcuts.changed", "hotkeys.changed"]);
  const [builtIn, setBuiltIn] = useSetting<{ wheel_hotkey: string; quick_hotkey: string }>("shortcuts");
  const [editing, setEditing] = useState<Shortcut | "new" | null>(null);
  const [deleting, setDeleting] = useState<Shortcut | null>(null);
  const [result, setResult] = useState<{ tone: "ok" | "danger"; text: string } | null>(null);
  const [keys, setKeys] = useState<{ wheel_hotkey: string; quick_hotkey: string } | null>(null);
  useEvent("shell.launch_failed", (p: { target: string; message: string }) =>
    setResult({ tone: "danger", text: `Could not open ${p.target}: ${p.message}` }),
  );
  if (!builtIn) return null;
  const shown = keys ?? builtIn;
  const keysDirty =
    keys !== null &&
    (keys.wheel_hotkey !== builtIn.wheel_hotkey || keys.quick_hotkey !== builtIn.quick_hotkey);

  const run = async (s: Shortcut) => {
    try {
      await op("shortcut.run", { id: s.id });
      setResult({ tone: "ok", text: `Ran "${s.name}".` });
    } catch (e) {
      setResult({ tone: "danger", text: errorText(e) });
    }
  };

  return (
    <>
      <div className="page-head">
        <div>
          <h1>Shortcuts</h1>
        </div>
        <button className="btn primary" onClick={() => setEditing("new")}>
          <Plus aria-hidden /> New shortcut
        </button>
      </div>
      {result && <Notice tone={result.tone}>{result.text}</Notice>}

      <section className="section">
        <h2>Shortcuts</h2>
        {(shortcuts.data ?? []).length === 0 && <p className="hint">No shortcuts yet.</p>}
        {(shortcuts.data ?? []).map((s) => (
          <div className="setting" key={s.id}>
            <div className="label">
              <div>{s.name}</div>
              <div className="hint">
                {KIND_LABEL[s.kind]}
                {s.kind === "launch"
                  ? `: ${s.payload.target}`
                  : s.kind === "agent"
                    ? `: "${s.payload.prompt}"`
                    : ""}
                {s.hotkey ? `. Key: ${s.hotkey}` : ""}
                {s.in_wheel ? ". In the wheel" : ""}
              </div>
              {s.hotkey_error && s.enabled && (
                <div className="hint" style={{ color: "var(--danger)" }}>
                  {s.hotkey_error}. Choose another combination.
                </div>
              )}
            </div>
            <div className="control">
              <Toggle
                label={`${s.name} enabled`}
                checked={s.enabled}
                onChange={(enabled) =>
                  op("shortcut.save", { ...s, enabled }).catch((e) =>
                    setResult({ tone: "danger", text: errorText(e) }),
                  )
                }
              />
              <button
                className="btn small icon"
                aria-label={`Run ${s.name} now`}
                title="Run now"
                onClick={() => run(s)}
              >
                <Play aria-hidden />
              </button>
              <button
                className="btn small icon"
                aria-label={`Edit ${s.name}`}
                title="Edit"
                onClick={() => setEditing(s)}
              >
                <Pencil aria-hidden />
              </button>
              <button
                className="btn small icon"
                aria-label={`Delete ${s.name}`}
                title="Delete"
                onClick={() => setDeleting(s)}
              >
                <Trash2 aria-hidden />
              </button>
            </div>
          </div>
        ))}
      </section>

      <section className="section" id="surface-keys">
        <h2>Wheel and quick interaction</h2>
        <p className="hint">
          Global key combinations. Click a field and press the keys, for example Ctrl+Alt+Space; Backspace
          clears it. Leave empty for none.
        </p>
        <Setting title="Open the shortcut wheel">
          <HotkeyInput
            label="Wheel key combination"
            width={170}
            value={shown.wheel_hotkey}
            onChange={(wheel_hotkey) => setKeys({ ...shown, wheel_hotkey })}
          />
          <button
            className="btn small"
            onClick={() => op("surface.show", { surface: "wheel", visible: true })}
          >
            Open now
          </button>
        </Setting>
        <Setting title="Open quick interaction">
          <HotkeyInput
            label="Quick interaction key combination"
            width={170}
            value={shown.quick_hotkey}
            onChange={(quick_hotkey) => setKeys({ ...shown, quick_hotkey })}
          />
          <button
            className="btn small"
            onClick={() => op("surface.show", { surface: "quick", visible: true })}
          >
            Open now
          </button>
        </Setting>
        <div className="row">
          <button
            className="btn primary"
            disabled={!keysDirty}
            onClick={async () => {
              await setBuiltIn(shown);
              setKeys(null);
            }}
          >
            Apply
          </button>
          {keysDirty && (
            <button className="btn" onClick={() => setKeys(null)}>
              Discard
            </button>
          )}
          {keysDirty && <span className="chip warning">Not applied</span>}
        </div>
      </section>
      {editing && (
        <ShortcutEditor shortcut={editing === "new" ? null : editing} onClose={() => setEditing(null)} />
      )}
      {deleting && (
        <Confirm
          title="Delete this shortcut?"
          confirmLabel="Delete"
          danger
          onClose={() => setDeleting(null)}
          onConfirm={() => {
            op("shortcut.delete", { id: deleting.id }).catch((e) =>
              setResult({ tone: "danger", text: errorText(e) }),
            );
            setDeleting(null);
          }}
        >
          "{deleting.name}" leaves the wheel{deleting.hotkey ? ` and ${deleting.hotkey} is released` : ""}.
          {deleting.kind === "automation" ? " The rule it runs is kept." : ""} To keep it for later, turn it
          off instead.
        </Confirm>
      )}
    </>
  );
}

function ShortcutEditor({ shortcut, onClose }: { shortcut: Shortcut | null; onClose: () => void }) {
  const actions = useQuery<{ id: string; label: string }[]>("shortcut.actions", null, []).data ?? [];
  // The rules are only listed here; they are made and changed in Automations.
  const rules =
    useQuery<{ id: string; name: string }[]>("automation.list", null, ["automation.changed"]).data ?? [];
  const [form, setForm] = useState({
    rule_id: shortcut?.payload.rule_id ?? "",
    name: shortcut?.name ?? "",
    kind: shortcut?.kind ?? ("internal" as Shortcut["kind"]),
    action: shortcut?.payload.action ?? "focus.start25",
    target: shortcut?.payload.target ?? "",
    prompt: shortcut?.payload.prompt ?? "",
    hotkey: shortcut?.hotkey ?? "",
    in_wheel: shortcut?.in_wheel ?? true,
  });
  const [error, setError] = useState<string | null>(null);
  const set = (patch: Partial<typeof form>) => setForm({ ...form, ...patch });
  const save = () => {
    const payload =
      form.kind === "internal"
        ? { action: form.action }
        : form.kind === "launch"
          ? { target: form.target }
          : form.kind === "automation"
            ? { rule_id: form.rule_id || rules[0]?.id || "" }
            : { prompt: form.prompt };
    const name =
      form.name.trim() ||
      (form.kind === "internal"
        ? (actions.find((a) => a.id === form.action)?.label ?? "")
        : form.kind === "automation"
          ? (rules.find((r) => r.id === payload.rule_id)?.name ?? "")
          : "");
    op("shortcut.save", {
      id: shortcut?.id,
      name,
      kind: form.kind,
      payload,
      hotkey: form.hotkey,
      in_wheel: form.in_wheel,
      enabled: shortcut?.enabled ?? true,
    }).then(onClose, (e) => setError(errorText(e)));
  };
  return (
    <Dialog
      title={shortcut ? "Edit shortcut" : "New shortcut"}
      onClose={onClose}
      actions={
        <>
          <button className="btn" onClick={onClose}>
            Cancel
          </button>
          <button className="btn primary" onClick={save}>
            Save
          </button>
        </>
      }
    >
      <Field label="What it does">
        {() => (
          <Segmented
            label="Kind"
            value={form.kind}
            options={[
              { value: "internal", label: "App action" },
              { value: "launch", label: "Open" },
              { value: "agent", label: "Ask character" },
              { value: "automation", label: "Run a rule" },
            ]}
            onChange={(kind) => set({ kind })}
          />
        )}
      </Field>
      {form.kind === "internal" && (
        <Field label="Action">
          {(id) => (
            <select
              id={id}
              className="select"
              value={form.action}
              onChange={(e) => set({ action: e.target.value })}
            >
              {actions.map((a) => (
                <option key={a.id} value={a.id}>
                  {a.label}
                </option>
              ))}
            </select>
          )}
        </Field>
      )}
      {form.kind === "launch" && (
        <Field
          label="Application, file, folder or address"
          hint="Exactly this is opened, with the program Windows uses for it. For example C:\Projects, notepad.exe or https://example.org."
        >
          {(id) => (
            <input
              id={id}
              className="input"
              value={form.target}
              onChange={(e) => set({ target: e.target.value })}
            />
          )}
        </Field>
      )}
      {form.kind === "agent" && (
        <Field label="What to say to the character" hint="Sent to the latest conversation. Needs a model.">
          {(id) => (
            <input
              id={id}
              className="input"
              value={form.prompt}
              onChange={(e) => set({ prompt: e.target.value })}
            />
          )}
        </Field>
      )}
      {form.kind === "automation" && (
        <Field
          label="Rule"
          hint="Runs the rule's action once, under the rule's own permissions and quiet mode. Rules are made and changed in Automations."
        >
          {(id) =>
            rules.length === 0 ? (
              <button className="btn small" onClick={() => nav.openMain("P12")}>
                Open Automations to make a rule
              </button>
            ) : (
              <select
                id={id}
                className="select"
                value={form.rule_id || rules[0].id}
                onChange={(e) => set({ rule_id: e.target.value })}
              >
                {rules.map((r) => (
                  <option key={r.id} value={r.id}>
                    {r.name}
                  </option>
                ))}
              </select>
            )
          }
        </Field>
      )}
      <Field label="Name">
        {(id) => (
          <input
            id={id}
            className="input"
            placeholder="Shown in the wheel"
            value={form.name}
            onChange={(e) => set({ name: e.target.value })}
          />
        )}
      </Field>
      <Field
        label="Key combination (optional)"
        hint="Press the keys, for example Ctrl+Alt+F; Backspace clears it. Works anywhere in Windows."
      >
        {(id) => <HotkeyInput id={id} value={form.hotkey} onChange={(hotkey) => set({ hotkey })} />}
      </Field>
      <Setting title="Show in the wheel">
        <Toggle
          label="Show in the wheel"
          checked={form.in_wheel}
          onChange={(in_wheel) => set({ in_wheel })}
        />
      </Setting>
      {error && <Notice tone="danger">{error}</Notice>}
    </Dialog>
  );
}

const WIDGETS: [string, string, string][] = [
  ["timer", "Focus timer", "The running session with pause, resume and stop, or a quick start."],
  ["next", "Next task", "What the plan suggests next, with complete and focus."],
  ["habits", "Habits today", "Today's habits with a check for each."],
];

const WIDGET_MODULE: Record<string, string> = { habits: "personal" };

export function Widgets() {
  const [widgets] = useSetting<Record<string, boolean>>("widgets");
  const { list } = useModules();
  if (!widgets) return null;
  return (
    <>
      <div className="page-head">
        <div>
          <h1>Widgets</h1>
        </div>
      </div>
      <section className="section">
        <h2>Shown on the desktop</h2>
        {WIDGETS.map(([key, title, hint]) => {
          const module = list.find((m) => m.key === WIDGET_MODULE[key]);
          const off = module !== undefined && !module.enabled;
          return (
            <Setting key={key} title={title} hint={off ? `${module.name} is turned off in Modules.` : hint}>
              {off && (
                <button className="btn small" onClick={() => nav.openConfig("C09")}>
                  Modules
                </button>
              )}
              <Toggle
                label={title}
                checked={!!widgets[key] && !off}
                disabled={off}
                onChange={(visible) => op("surface.show", { surface: `widget-${key}`, visible })}
              />
            </Setting>
          );
        })}
      </section>
      <Notice>
        What a widget displays is configured where that feature lives, for example habits in Habits.
      </Notice>
    </>
  );
}
