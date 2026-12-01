// C06 Notifications, C09 Modules, C10 Permissions.
import { useState } from "react";
import { nav } from "../app/nav";
import { errorText, op } from "../core/api";
import { activePreset, MODULE_SHOWS, presetChanges, PRESETS, setModule, useModules } from "../core/modules";
import { useSetting } from "../core/state";
import { Confirm, Notice, Segmented, Setting, Toggle } from "../design/ui";

interface NotificationSetting {
  enabled: boolean;
  focus: boolean;
  reminders: boolean;
  habits: boolean;
  quiet: boolean;
  quiet_schedule: boolean;
  quiet_from: string;
  quiet_to: string;
  quiet_allows_requested: boolean;
  missed_policy: "notify" | "silent";
  character_comment: boolean;
  automations: boolean;
}

export function Notifications() {
  const [s, set] = useSetting<NotificationSetting>("notifications");
  if (!s) return null;
  return (
    <>
      <div className="page-head">
        <div>
          <h1>Notifications</h1>
        </div>
      </div>
      <section className="section">
        <h2>System notifications</h2>
        <Setting
          title="Show system notifications"
          hint="When off, everything is still listed in the panel in the window."
        >
          <Toggle
            label="Show system notifications"
            checked={s.enabled}
            onChange={(enabled) => set({ enabled })}
          />
        </Setting>
        <Setting title="Focus session complete">
          <Toggle
            label="Focus session notifications"
            checked={s.focus}
            onChange={(focus) => set({ focus })}
          />
        </Setting>
        <Setting title="Reminders">
          <Toggle
            label="Reminder notifications"
            checked={s.reminders}
            onChange={(reminders) => set({ reminders })}
          />
        </Setting>
        <Setting title="Habit reminders">
          <Toggle label="Habit notifications" checked={s.habits} onChange={(habits) => set({ habits })} />
        </Setting>
        <Setting
          title="Automations"
          hint="What a rule reports. A rule's action runs either way; this only decides whether you are notified."
        >
          <Toggle
            label="Automation notifications"
            checked={s.automations}
            onChange={(automations) => set({ automations })}
          />
        </Setting>
      </section>
      <section className="section" id="quiet">
        <h2>Quiet mode</h2>
        <p className="hint">Holds back output you did not ask for.</p>
        <Setting title="Quiet mode now">
          <Toggle label="Quiet mode" checked={s.quiet} onChange={(quiet) => set({ quiet })} />
        </Setting>
        <Setting title="Quiet hours every day">
          <Toggle
            label="Quiet hours"
            checked={s.quiet_schedule}
            onChange={(quiet_schedule) => set({ quiet_schedule })}
          />
          <input
            className="input"
            type="time"
            aria-label="Quiet from"
            value={s.quiet_from}
            disabled={!s.quiet_schedule}
            onChange={(e) => set({ quiet_from: e.target.value })}
          />
          <span className="muted">to</span>
          <input
            className="input"
            type="time"
            aria-label="Quiet until"
            value={s.quiet_to}
            disabled={!s.quiet_schedule}
            onChange={(e) => set({ quiet_to: e.target.value })}
          />
        </Setting>
        <Setting
          title="Reminders and timers still notify in quiet mode"
          hint="They were asked for. When off, they are only listed in the panel while quiet mode is on."
        >
          <Toggle
            label="Requested notifications in quiet mode"
            checked={s.quiet_allows_requested}
            onChange={(quiet_allows_requested) => set({ quiet_allows_requested })}
          />
        </Setting>
      </section>
      <section className="section">
        <h2>Unsolicited output</h2>
        <Setting
          title="Let the character comment when a focus session completes"
          hint="One short remark in the latest conversation. Not in quiet mode."
        >
          <Toggle
            label="Character comment on completion"
            checked={s.character_comment}
            onChange={(character_comment) => set({ character_comment })}
          />
        </Setting>
      </section>
      <section className="section">
        <h2>Reminders missed while the application was not running</h2>
        <p className="hint">
          Nothing fires while the application is closed. At the next start each missed reminder is handled
          once.
        </p>
        <Setting title="At the next start">
          <Segmented
            label="Missed reminders"
            value={s.missed_policy}
            options={[
              { value: "notify", label: "Notify, marked as missed" },
              { value: "silent", label: "List without notifying" },
            ]}
            onChange={(missed_policy) => set({ missed_policy })}
          />
        </Setting>
      </section>
    </>
  );
}

export function Modules() {
  const { list, loaded } = useModules();
  const [error, setError] = useState<string | null>(null);
  const [note, setNote] = useState<string | null>(null);
  // Turning Focus off stops a running session, so that is asked first.
  const [stopFocus, setStopFocus] = useState(false);
  if (!loaded) return null;
  const nameOf = (key: string) => list.find((m) => m.key === key)?.name ?? key;

  const apply = async (changes: { module: string; enabled: boolean }[]) => {
    setError(null);
    setNote(null);
    try {
      const also: string[] = [];
      for (const change of changes) {
        const result = await setModule(change.module, change.enabled);
        also.push(...result.changed.filter((key) => !changes.some((c) => c.module === key)));
      }
      if (also.length > 0 && changes.length === 1) {
        const verb = changes[0].enabled ? "turned on as well, because it is needed" : "turned off as well";
        setNote(`${[...new Set(also)].map(nameOf).join(", ")} ${verb}.`);
      }
    } catch (e) {
      setError(errorText(e));
    }
  };
  const toggle = async (key: string, enabled: boolean) => {
    if (key === "focus" && !enabled && (await op("focus.current").catch(() => null))) {
      setStopFocus(true);
      return;
    }
    await apply([{ module: key, enabled }]);
  };
  const current = activePreset(list);

  return (
    <>
      <div className="page-head">
        <div>
          <h1>Modules</h1>
          <p>
            A module that is off leaves the interface, the character's tools and the schedule. Its records are
            kept and return when you turn it on.
          </p>
        </div>
      </div>
      {error && <Notice tone="danger">{error}</Notice>}
      {note && <Notice>{note}</Notice>}
      <section className="section">
        <h2>Presets</h2>
        <div className="row" style={{ flexWrap: "wrap", marginTop: 6 }}>
          {PRESETS.map((preset) => (
            <button
              key={preset.id}
              className={`btn ${current === preset.id ? "primary" : ""}`}
              aria-pressed={current === preset.id}
              title={preset.hint}
              onClick={() => apply(presetChanges(preset, list))}
            >
              {preset.label}
            </button>
          ))}
        </div>
        <p className="hint">
          A preset only sets the switches below. The character and conversation are always on.
        </p>
      </section>
      <section className="section">
        <h2>Modules</h2>
        {list.map((m) => (
          <Setting
            key={m.key}
            title={m.name}
            hint={
              <>
                {m.summary} Shows: {MODULE_SHOWS[m.key] ?? m.name}.
                {m.needs.length > 0 && ` Needs ${m.needs.map(nameOf).join(", ")}.`}
              </>
            }
          >
            <span className={`chip ${m.enabled ? "ok" : ""}`}>{m.enabled ? "On" : "Off"}</span>
            <Toggle label={m.name} checked={m.enabled} onChange={(v) => toggle(m.key, v)} />
          </Setting>
        ))}
      </section>
      {stopFocus && (
        <Confirm
          title="Turn off Focus?"
          confirmLabel="Stop the session and turn off"
          onClose={() => setStopFocus(false)}
          onConfirm={() => {
            setStopFocus(false);
            void apply([{ module: "focus", enabled: false }]);
          }}
        >
          A focus session is running. Turning Focus off stops it; the time so far is kept.
        </Confirm>
      )}
      <Notice
        action={
          <button className="btn small" onClick={() => nav.openConfig("C10")}>
            Open
          </button>
        }
      >
        How far the character may act with these is set in Permissions.
      </Notice>
    </>
  );
}

interface PermissionSetting {
  agent_actions: "ask_consequential" | "ask_all" | "read_only";
  activity_context: boolean;
  unattended_actions: boolean;
}

export function Permissions() {
  const [p, set] = useSetting<PermissionSetting>("permissions");
  if (!p) return null;
  return (
    <>
      <div className="page-head">
        <div>
          <h1>Permissions</h1>
        </div>
      </div>
      <section className="section" id="agent-actions">
        <h2>Actions by the character</h2>
        <Setting
          title="When the character wants to change something"
          hint={
            p.agent_actions === "read_only"
              ? "It can look things up and answer, but changes nothing. You make changes yourself."
              : p.agent_actions === "ask_all"
                ? "Every change waits for your approval in the conversation."
                : "Everyday changes you asked for (a task, a timer, a reminder) happen directly. Deleting and saving several items at once wait for your approval."
          }
        >
          <Segmented
            label="Confirmation policy"
            value={p.agent_actions}
            options={[
              { value: "ask_consequential", label: "Ask for consequential" },
              { value: "ask_all", label: "Ask for every change" },
              { value: "read_only", label: "Read only" },
            ]}
            onChange={(agent_actions) => set({ agent_actions })}
          />
        </Setting>
        <p className="hint">
          An approval covers exactly the action shown, expires after five minutes, and lapses if the item
          changes before it runs.
        </p>
      </section>
      <section className="section" id="unattended-actions">
        <h2>Actions by automation rules</h2>
        <Setting
          title="Let rules act while you are not asked"
          hint="A rule can start or stop a focus session, create a task, set a reminder, or show or hide the character, exactly as you saved it. When off, rules still notify and suggest, and each action they skip is listed in Automations."
        >
          <Toggle
            label="Unattended actions by rules"
            checked={p.unattended_actions}
            onChange={(unattended_actions) => set({ unattended_actions })}
          />
        </Setting>
      </section>
      <section className="section" id="activity-context">
        <h2>Activity context</h2>
        <Setting
          title="Observe which application is in front"
          hint="Off by default. When on, the name of the active application and window title is recorded at intervals so the character can help you resume work. Pause and delete records in Activity History."
        >
          <Toggle
            label="Observe the active application"
            checked={p.activity_context}
            onChange={(activity_context) => set({ activity_context })}
          />
        </Setting>
      </section>
    </>
  );
}
