// C06 Notifications, C09 Modules, C10 Permissions.
import { useState } from "react";
import { nav } from "../app/nav";
import { errorText, op } from "../core/api";
import { MODULE_SHOWS, setModule, useModules } from "../core/modules";
import { useSetting } from "../core/state";
import { Notice, Segmented, Setting, Toggle } from "../design/ui";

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
  if (!loaded) return null;
  const toggle = (key: string, enabled: boolean) => {
    setError(null);
    setModule(key, enabled).catch((e) => setError(errorText(e)));
  };

  return (
    <>
      <div className="page-head">
        <div>
          <h1>Modules</h1>
          <p>
            Optional parts of the application. One that is off leaves the interface, the character's tools and
            the schedule; its records are kept and you can still delete them. Tasks, the planner, focus,
            reminders, memory, shortcuts and automations are always on.
          </p>
        </div>
      </div>
      {error && <Notice tone="danger">{error}</Notice>}
      <section className="section">
        {list.map((m) => (
          <Setting key={m.key} title={m.name} hint={`${m.summary} Shows: ${MODULE_SHOWS[m.key] ?? m.name}.`}>
            <span className={`chip ${m.enabled ? "ok" : ""}`}>{m.enabled ? "On" : "Off"}</span>
            <Toggle label={m.name} checked={m.enabled} onChange={(v) => toggle(m.key, v)} />
          </Setting>
        ))}
      </section>
      {list.some((m) => m.key === "endroll" && m.enabled) && <EndrollProgram />}
      <Notice
        action={
          <button className="btn small" onClick={() => nav.openConfig("C10")}>
            Open
          </button>
        }
      >
        How far the character may act is set in Permissions.
      </Notice>
    </>
  );
}

interface EndrollStatus {
  timers: { owner: string; project: string | null; description: string | null; duration: string | null }[];
  recorder_running: boolean | null;
}

/** Where Endroll's agent program is, and whether it answers. Shown while the module is on. */
function EndrollProgram() {
  const [s, set] = useSetting<{ cli_path: string }>("endroll");
  const [draft, setDraft] = useState<string | null>(null);
  const [check, setCheck] = useState<{ ok: boolean; text: string } | "running" | null>(null);
  if (!s) return null;

  const save = () => {
    if (draft === null) return;
    const next = draft.trim();
    setDraft(null);
    setCheck(null);
    if (next !== s.cli_path)
      set({ cli_path: next }).catch((e) => setCheck({ ok: false, text: errorText(e) }));
  };
  const run = () => {
    setCheck("running");
    op<EndrollStatus>("endroll.status")
      .then((status) => {
        const mine = status.timers.find((t) => t.owner === "user");
        const timer = mine
          ? `Your timer has been running for ${mine.duration ?? "an unknown time"}${mine.project ? ` on ${mine.project}` : ""}.`
          : "No timer of yours is running.";
        const recorder = status.recorder_running
          ? ""
          : " Endroll itself is not running, so countdowns are unavailable.";
        setCheck({ ok: true, text: `Endroll answered. ${timer}${recorder}` });
      })
      .catch((e) => setCheck({ ok: false, text: errorText(e) }));
  };

  return (
    <section className="section" id="endroll">
      <h2>Endroll</h2>
      <Setting
        title="Agent program"
        hint="The full path of endroll-cli.exe. The character reads and changes your time record only by running this program."
      >
        <input
          className="input"
          aria-label="Path of Endroll's agent program"
          spellCheck={false}
          style={{ width: 280 }}
          value={draft ?? s.cli_path}
          onChange={(e) => setDraft(e.target.value)}
          onBlur={save}
          onKeyDown={(e) => e.key === "Enter" && save()}
        />
        <button className="btn small" disabled={check === "running"} onClick={run}>
          Check
        </button>
      </Setting>
      {check && check !== "running" && <Notice tone={check.ok ? "ok" : "danger"}>{check.text}</Notice>}
    </section>
  );
}

interface PermissionSetting {
  agent_actions: "ask_consequential" | "ask_all" | "read_only";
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
    </>
  );
}
