// C06 Notifications & Interruptions, C09 Modules & Tools, C10 Permissions & Context.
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
}

export function Notifications() {
  const [s, set] = useSetting<NotificationSetting>("notifications");
  if (!s) return null;
  return (
    <>
      <div className="page-head">
        <div>
          <h1>Notifications & Interruptions</h1>
          <p>
            How and when you are told things. This governs delivery only: timers still finish and reminders
            still come due, and each stays listed in the notifications panel.
          </p>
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
      </section>
      <section className="section" id="quiet">
        <h2>Quiet mode</h2>
        <p className="hint">
          Holds back output you did not ask for. Nothing held back is released in a burst afterwards.
        </p>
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
          hint="One short remark in the latest conversation, after the session was recorded and announced. Never in quiet mode, and only with a model configured."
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

const MODULES: [string, string, string][] = [
  ["memory", "Personal memory", "Remembering and recalling what you tell the character."],
  ["tasks", "Tasks", "Creating, changing and completing tasks."],
  ["focus", "Focus timer", "Starting, pausing and stopping focus sessions."],
  ["reminders", "Reminders", "Setting and cancelling reminders."],
  ["planner", "Planner", "Planning tasks onto days."],
  ["habits", "Habits", "Recording habit completions."],
  ["wellbeing", "Wellbeing", "Recording check-ins."],
  ["journal", "Journal", "Saving journal entries when you ask."],
  ["goals", "Goals", "Recording goals and aspirations."],
  ["reviews", "Reviews", "Reading your records to summarize them."],
  ["activity", "Activity history", "Reading the activity record."],
];

export function Modules() {
  const [modules, set] = useSetting<Record<string, boolean>>("modules");
  if (!modules) return null;
  return (
    <>
      <div className="page-head">
        <div>
          <h1>Modules & Tools</h1>
          <p>
            What the character can use. A module that is off is not offered to it at all; you can still use
            that feature yourself in the main workspace.
          </p>
        </div>
      </div>
      <section className="section">
        <h2>Available to the character</h2>
        {MODULES.filter(([key]) => key in modules).map(([key, title, hint]) => (
          <Setting key={key} title={title} hint={hint}>
            <span className={`chip ${modules[key] ? "ok" : ""}`}>{modules[key] ? "Available" : "Off"}</span>
            <Toggle label={title} checked={modules[key]} onChange={(v) => set({ [key]: v })} />
          </Setting>
        ))}
      </section>
      <Notice>How far the character may act with these is set in Permissions & Context.</Notice>
    </>
  );
}

interface PermissionSetting {
  agent_actions: "ask_consequential" | "ask_all" | "read_only";
  activity_context: boolean;
}

export function Permissions() {
  const [p, set] = useSetting<PermissionSetting>("permissions");
  if (!p) return null;
  return (
    <>
      <div className="page-head">
        <div>
          <h1>Permissions & Context</h1>
          <p>
            What the character may do on its own and which context it may see. Personality never changes this.
          </p>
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
      <section className="section" id="activity-context">
        <h2>Activity context</h2>
        <Setting
          title="Observe which application is in front"
          hint="Off by default. When on, the name of the active application and window title is recorded at intervals so the character can help you resume work. No screen content is captured. Pause and delete records in Activity History."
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
