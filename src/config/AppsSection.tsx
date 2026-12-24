// The user's other applications: where each was found, and whether Franziska may use it.
// Both choices are the user's alone; the character cannot see or change them.
import { useState } from "react";
import { errorText, useQuery } from "../core/api";
import { useSetting } from "../core/state";
import { Notice, Setting, Toggle } from "../design/ui";

interface Choice {
  /** Set by hand; null means where the program found it. */
  location: string | null;
  /** Null means on when the application is found. */
  enabled: boolean | null;
}

interface AppStatus {
  name: string;
  title: string;
  path: string | null;
  running: boolean;
}

export function Applications() {
  const [settings, save] = useSetting<Record<string, Choice>>("apps");
  const status = useQuery<AppStatus[]>("apps.status", null, ["settings.changed"]);
  const [error, setError] = useState<string | null>(null);

  const change = (name: string, choice: Choice) => {
    setError(null);
    save({ [name]: choice }).catch((e) => setError(errorText(e)));
  };

  return (
    <>
      <div className="page-head">
        <div>
          <h1>Applications</h1>
          <p>
            Your other applications that Franziska can read and hand work to. She starts one that is closed
            when she needs it. She cannot see or change anything on this page.
          </p>
        </div>
        <button className="btn small" onClick={status.reload}>
          Check again
        </button>
      </div>
      {error && <Notice tone="danger">{error}</Notice>}
      {status.error && <Notice tone="danger">{status.error}</Notice>}
      {settings &&
        status.data?.map((app) => (
          <Application
            key={app.name}
            app={app}
            choice={settings[app.name]}
            onChange={(choice) => change(app.name, choice)}
          />
        ))}
    </>
  );
}

function Application({
  app,
  choice,
  onChange,
}: {
  app: AppStatus;
  choice: Choice;
  onChange: (next: Choice) => void;
}) {
  const [draft, setDraft] = useState<string | null>(null);
  const found = app.path !== null;

  const keep = () => {
    if (draft === null) return;
    const location = draft.trim().replace(/^"|"$/g, "") || null;
    setDraft(null);
    if (location !== choice.location) onChange({ ...choice, location });
  };

  return (
    <section className="section" id={`app-${app.name}`}>
      <h2>{app.title}</h2>
      <Setting
        title={found ? "Found" : "Not found on this computer"}
        hint={
          app.path ??
          (choice.location
            ? "There is no program (.exe) at the location you set."
            : `Start ${app.title} once so it can be found, or set its location below.`)
        }
      >
        <span className={`badge ${app.running ? "good" : ""}`}>
          {app.running ? "Running" : "Not running"}
        </span>
      </Setting>
      <Setting
        title="Location"
        hint="Leave empty to use the location the application reports. To set it by hand, enter the full path of its program."
      >
        <input
          className="input"
          aria-label={`Location of ${app.title}`}
          placeholder="Automatic"
          spellCheck={false}
          style={{ width: 280 }}
          value={draft ?? choice.location ?? ""}
          onChange={(e) => setDraft(e.target.value)}
          onBlur={keep}
          onKeyDown={(e) => e.key === "Enter" && keep()}
        />
        <button
          className="btn small"
          disabled={choice.location === null}
          onClick={() => {
            setDraft(null);
            onChange({ ...choice, location: null });
          }}
        >
          Clear
        </button>
      </Setting>
      <Setting
        title="Franziska can use this"
        hint={
          found
            ? "When off, she is not told about it and cannot start, read or change it."
            : "Nothing is offered to her until the application is found."
        }
      >
        <Toggle
          label={`Franziska can use ${app.title}`}
          checked={choice.enabled ?? found}
          onChange={(enabled) => onChange({ ...choice, enabled })}
        />
      </Setting>
    </section>
  );
}
