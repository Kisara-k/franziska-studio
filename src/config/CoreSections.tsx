// C01 General, C11 Data, C12 Diagnostics.
import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import { errorText, op, useQuery } from "../core/api";
import { useSetting } from "../core/state";
import { Confirm, Notice, Setting, Toggle, formatTime } from "../design/ui";

interface GeneralSetting {
  close_to_tray: boolean;
  show_window_on_start: boolean;
}

export function General() {
  const [general, setGeneral] = useSetting<GeneralSetting>("general");
  const [quitting, setQuitting] = useState(false);
  if (!general) return null;
  return (
    <>
      <div className="page-head">
        <div>
          <h1>General</h1>
        </div>
      </div>
      <section className="section">
        <h2>Window and background</h2>
        <Setting
          title="Keep running when the windows are closed"
          hint="The character, timers and reminders continue; the tray icon brings Franziska or Franziska Studio back. When off, closing the last of the two quits."
        >
          <Toggle
            label="Keep running when the windows are closed"
            checked={general.close_to_tray}
            onChange={(v) => setGeneral({ close_to_tray: v })}
          />
        </Setting>
        <Setting
          title="Show Franziska at start"
          hint="When off, Franziska starts in the tray. Starting Franziska Studio always opens Studio."
        >
          <Toggle
            label="Show Franziska at start"
            checked={general.show_window_on_start}
            onChange={(v) => setGeneral({ show_window_on_start: v })}
          />
        </Setting>
      </section>
      <section className="section">
        <h2>Quit</h2>
        <Setting
          title="Quit Franziska"
          hint="Stops everything and closes both windows. Nothing fires while the application is not running."
        >
          <button className="btn" onClick={() => setQuitting(true)}>
            Quit
          </button>
        </Setting>
      </section>
      {quitting && (
        <Confirm
          title="Quit Franziska?"
          confirmLabel="Quit"
          onClose={() => setQuitting(false)}
          onConfirm={() => op("shell.quit")}
        >
          The character disappears and nothing runs in the background until you start the application again.
        </Confirm>
      )}
    </>
  );
}

interface Backup {
  path: string;
  manifest: {
    created_at: string;
    app_version: string;
    summary: Record<string, number>;
    covers: string[];
    excludes: string[];
  };
}

interface Diag {
  version: string;
  profile: string;
  data_dir: string;
  schema_version: number;
  provider: { configured: boolean; base_url: string; model: string };
  counts: Record<string, number>;
  active_replies: number;
  operations: number;
  pid: number;
  [key: string]: unknown;
}

export function DataBackups() {
  const diag = useQuery<Diag>("diagnostics.get", null, ["backup.changed"]).data;
  const backups = useQuery<Backup[]>("backup.list", null, ["backup.changed"]);
  const [restore, setRestoreSetting] = useSetting<{ review_pending: boolean; kept_file: string | null }>(
    "restore",
  );
  const [location, setLocation] = useState("");
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<{ tone: "ok" | "danger"; text: string } | null>(null);
  const [restoring, setRestoring] = useState<Backup | null>(null);

  async function create() {
    setBusy(true);
    setMessage(null);
    try {
      const made = await op<Backup>("backup.create", { location: location.trim() || null });
      setMessage({ tone: "ok", text: `Backup created and verified: ${made.path}` });
    } catch (e) {
      setMessage({ tone: "danger", text: errorText(e) });
    } finally {
      setBusy(false);
    }
  }

  async function doRestore(b: Backup) {
    setRestoring(null);
    try {
      await op("backup.restore", { path: b.path });
      await invoke("app_restart");
    } catch (e) {
      setMessage({ tone: "danger", text: errorText(e) });
    }
  }

  return (
    <>
      <div className="page-head">
        <div>
          <h1>Data</h1>
        </div>
      </div>

      {restore?.review_pending && (
        <section className="section" id="restore-review">
          <h2>Review after restore</h2>
          <Notice
            tone="warning"
            action={
              <button
                className="btn small primary"
                onClick={() => setRestoreSetting({ review_pending: false })}
              >
                I have reviewed it
              </button>
            }
          >
            A backup was restored. Records created after that backup are not in it and nothing that was
            pending has been replayed. Scheduled and background work stays suspended until you confirm. The
            data that was replaced is kept at <span className="mono">{restore.kept_file}</span>.
          </Notice>
        </section>
      )}

      <section className="section">
        <h2>Data profile</h2>
        <Setting title="Active profile">
          <span className={`chip ${diag?.profile === "personal" ? "ok" : "warning"}`}>
            {diag?.profile ?? "..."}
          </span>
        </Setting>
        <Setting title="Location">
          <span className="mono selectable">{diag?.data_dir}</span>
        </Setting>
      </section>

      <section className="section">
        <h2>Create a backup</h2>
        <p className="hint">
          A backup holds the database (settings, conversations and every record) and the character folder. It
          does not hold credentials or downloaded speech models; enter the provider key again after restoring
          elsewhere.
        </p>
        <Setting title="Folder" hint="Leave empty to use the backups folder inside the profile.">
          <input
            className="input"
            style={{ width: 280 }}
            aria-label="Backup folder"
            placeholder="Default backups folder"
            value={location}
            onChange={(e) => setLocation(e.target.value)}
          />
          <button className="btn primary" onClick={create} disabled={busy}>
            {busy ? "Creating..." : "Create backup"}
          </button>
        </Setting>
        {message && <Notice tone={message.tone}>{message.text}</Notice>}
      </section>

      <section className="section">
        <h2>Backups in the profile</h2>
        {backups.data?.length === 0 && <p className="hint">No backups yet.</p>}
        {(backups.data ?? []).map((b) => (
          <Setting
            key={b.path}
            title={formatTime(b.manifest.created_at)}
            hint={
              <>
                {Object.entries(b.manifest.summary ?? {})
                  .filter(([k]) => k !== "schema_version")
                  .map(([k, v]) => `${v} ${k}`)
                  .join(", ")}
                <br />
                <span className="mono selectable">{b.path}</span>
              </>
            }
          >
            <button className="btn" onClick={() => setRestoring(b)}>
              Restore...
            </button>
          </Setting>
        ))}
      </section>

      {restoring && (
        <Confirm
          title="Restore this backup?"
          confirmLabel="Restore and restart"
          danger
          onClose={() => setRestoring(null)}
          onConfirm={() => doRestore(restoring)}
        >
          All current data in the {diag?.profile} profile is replaced by the backup from{" "}
          {formatTime(restoring.manifest.created_at)}. Anything created since then is not in it. The current
          database is kept beside the restored one, and the application restarts.
        </Confirm>
      )}
    </>
  );
}

export function Diagnostics() {
  const diag = useQuery<Diag>("diagnostics.get", null, [
    "conversation.changed",
    "settings.changed",
    "agent.finished",
  ]);
  const [test, setTest] = useState<{ ok: boolean; message: string } | null>(null);
  const [testing, setTesting] = useState(false);
  const d = diag.data;
  if (!d) return null;
  const rows: [string, React.ReactNode][] = [
    ["Version", d.version],
    ["Data profile", d.profile],
    ["Data location", <span className="mono selectable">{d.data_dir}</span>],
    ["Database schema", String(d.schema_version)],
    ["Conversations", `${d.counts.conversations} with ${d.counts.messages} items`],
    ["Replies in progress", String(d.active_replies)],
    ["Operations registered", String(d.operations)],
    ["Process", `PID ${d.pid}`],
  ];
  return (
    <>
      <div className="page-head">
        <div>
          <h1>Diagnostics</h1>
        </div>
        <button className="btn" onClick={diag.reload}>
          Refresh
        </button>
      </div>
      <section className="section">
        <h2>Application</h2>
        {rows.map(([k, v]) => (
          <Setting key={k} title={k}>
            {v}
          </Setting>
        ))}
      </section>
      <section className="section">
        <h2>Model connection</h2>
        <Setting
          title={d.provider.configured ? d.provider.model : "Not configured"}
          hint={d.provider.configured ? d.provider.base_url : "Set a provider in AI Providers."}
        >
          <button
            className="btn"
            disabled={testing || !d.provider.configured}
            onClick={async () => {
              setTesting(true);
              try {
                setTest(await op("provider.test"));
              } catch (e) {
                setTest({ ok: false, message: errorText(e) });
              } finally {
                setTesting(false);
              }
            }}
          >
            {testing ? "Checking..." : "Check now"}
          </button>
        </Setting>
        {test && <Notice tone={test.ok ? "ok" : "danger"}>{test.message}</Notice>}
      </section>
      <DiagnosticsExtra data={d} />
      <Notes />
    </>
  );
}

const NOTES: [string, string[]][] = [
  [
    "Data and backups",
    [
      "A backup holds the database and the character folder. It does not hold the provider key or downloaded speech models.",
      "Deleting something here does not remove it from backups made earlier, or from a model provider that already processed it.",
      "After a restore, records created since that backup are gone and scheduled work waits for your review.",
      "Development and test profiles keep their own data, key and notifications.",
    ],
  ],
  [
    "The character",
    [
      "Nothing runs while the application is closed. Reminders missed in that time are handled at the next start.",
      "An approval covers exactly the action shown, expires after five minutes, and lapses if the item changes first.",
      "Personality changes wording only, never what the character may do.",
      "A tentative memory is the character's own guess until you confirm it. Removed or excluded items are not learned again.",
    ],
  ],
  [
    "Wellbeing and reviews",
    [
      "Check-ins are your own reports of a moment. Nothing here is a medical assessment.",
      "Reviews count what was recorded in this application, not everything you did. Averages from a few reports are not a trend.",
    ],
  ],
  [
    "Activity, voice and character models",
    [
      "Activity history records only the name and window title of the application in front, only after you turn it on, for 30 days.",
      "Speech runs on this computer with small English models.",
      "Sample 3D characters are downloaded from the VRM Consortium under the VRM Public License 1.0. Use only assets you have a license for.",
    ],
  ],
];

/** Everything the interface would otherwise repeat on its pages, kept in one closed place. */
function Notes() {
  return (
    <details className="notes">
      <summary>Notes and limits</summary>
      {NOTES.map(([title, items]) => (
        <div key={title}>
          <h3>{title}</h3>
          <ul>
            {items.map((item) => (
              <li key={item}>{item}</li>
            ))}
          </ul>
        </div>
      ))}
    </details>
  );
}

/** Health rows added by later capabilities (speech engines, renderer, scheduler). */
function DiagnosticsExtra({ data }: { data: Diag }) {
  const extra = (data.health ?? []) as { name: string; status: string; ok: boolean; detail?: string }[];
  if (!extra.length) return null;
  return (
    <section className="section">
      <h2>Components</h2>
      {extra.map((h) => (
        <Setting key={h.name} title={h.name} hint={h.detail}>
          <span className={`chip ${h.ok ? "ok" : "warning"}`}>{h.status}</span>
        </Setting>
      ))}
    </section>
  );
}
