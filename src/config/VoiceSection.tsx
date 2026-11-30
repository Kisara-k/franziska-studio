// C04 Voice: speech input and output. Independent of character and personality; text
// stays available without it.
import { useState } from "react";
import { errorText, op } from "../core/api";
import { useJobs, useSetting, useVoiceStatus, type VoiceSetting } from "../core/state";
import { Notice, Segmented, Setting, Toggle } from "../design/ui";

export function Voice() {
  const status = useVoiceStatus();
  const [setting, set] = useSetting<VoiceSetting>("voice");
  const jobs = useJobs().data ?? [];
  const [sample, setSample] = useState("Hello! This is how I sound. Shall we get started?");
  const [candidate, setCandidate] = useState<{ voice: number; speed: number } | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const s = status.data;
  if (!s || !setting) return null;
  const installJob = jobs.find((j) => j.kind === "voice.install" && !j.finished_at);
  const lastInstall = jobs.find((j) => j.kind === "voice.install" && j.finished_at);
  const installed = s.stt_installed && s.tts_installed;
  const shown = candidate ?? { voice: setting.voice, speed: setting.speed };
  const pending =
    candidate !== null && (candidate.voice !== setting.voice || candidate.speed !== setting.speed);

  async function run(name: string, input?: unknown) {
    setMessage(null);
    try {
      await op(name, input);
    } catch (e) {
      setMessage(errorText(e));
    }
  }

  return (
    <>
      <div className="page-head">
        <div>
          <h1>Voice</h1>
          <p>
            Speak to the character and hear it reply. Speech runs on this computer; text always keeps working.
          </p>
        </div>
        <span className={`chip ${installed ? "ok" : "warning"}`}>
          {installed ? "Ready" : "Not installed"}
        </span>
      </div>

      <section className="section" id="engines">
        <h2>Speech engines</h2>
        <p className="hint">
          Recognition uses Moonshine tiny and speech uses Kitten TTS nano, both small English models that run
          locally. They are downloaded once (about {s.download_size_mb} MB) into{" "}
          <span className="mono selectable">{s.models_dir}</span>.
        </p>
        <Setting title="Speech recognition" hint="Turns what you say into text for the same conversation.">
          <span className={`chip ${s.stt_installed ? "ok" : "warning"}`}>
            {s.stt_installed ? "Installed" : "Missing"}
          </span>
        </Setting>
        <Setting title="Speech output" hint="Reads the character's replies aloud.">
          <span className={`chip ${s.tts_installed ? "ok" : "warning"}`}>
            {s.tts_installed ? "Installed" : "Missing"}
          </span>
        </Setting>
        {!installed && (
          <Setting
            title={installJob ? installJob.detail || "Installing..." : "Install the speech models"}
            hint={
              installJob
                ? `${Math.round((installJob.progress ?? 0) * 100)}% done. You can keep using the application.`
                : "Needs an internet connection once."
            }
          >
            {installJob ? (
              <button className="btn" onClick={() => run("job.cancel", { id: installJob.id })}>
                Cancel
              </button>
            ) : (
              <button className="btn primary" onClick={() => run("voice.install")}>
                Download and install
              </button>
            )}
          </Setting>
        )}
        {!installed && !installJob && lastInstall && lastInstall.status !== "completed" && (
          <Notice tone={lastInstall.status === "failed" ? "danger" : "info"}>{lastInstall.detail}</Notice>
        )}
        {message && <Notice tone="danger">{message}</Notice>}
        {s.error && <Notice tone="warning">Last voice problem: {s.error}</Notice>}
      </section>

      <section className="section">
        <h2>Input</h2>
        <Setting
          title="Voice input"
          hint="Shows the microphone button in conversations and on the desktop character."
        >
          <Toggle
            label="Voice input"
            checked={setting.input_enabled}
            onChange={(v) => set({ input_enabled: v })}
          />
        </Setting>
        <Setting title="Microphone" hint="The system's default input device is used.">
          <span className="muted">{s.input_device ?? "None found"}</span>
        </Setting>
        <Setting
          title="Send when I stop talking"
          hint="When off, listening continues until you press the microphone button again."
        >
          <Toggle
            label="Send when I stop talking"
            checked={setting.auto_stop}
            onChange={(v) => set({ auto_stop: v })}
          />
        </Setting>
      </section>

      <section className="section">
        <h2>Output</h2>
        <Setting
          title="Spoken replies"
          hint="Starting to speak, or the stop button, interrupts the speech and nothing else."
        >
          <Toggle
            label="Spoken replies"
            checked={setting.output_enabled}
            onChange={(v) => set({ output_enabled: v })}
          />
        </Setting>
        <Setting title="Speak" hint="Which replies are read aloud.">
          <Segmented
            label="Which replies are spoken"
            value={setting.speak}
            options={[
              { value: "voice", label: "When I spoke" },
              { value: "always", label: "Always" },
              { value: "never", label: "Never" },
            ]}
            onChange={(speak) => set({ speak })}
          />
        </Setting>
        <Setting title="Speaker" hint="The system's default output device is used.">
          <span className="muted">{s.output_device ?? "None found"}</span>
        </Setting>
      </section>

      <section className="section">
        <div className="row" style={{ justifyContent: "space-between" }}>
          <h2>Voice</h2>
          {pending && <span className="chip warning">Preview, not applied</span>}
        </div>
        <p className="hint">Choose and preview, then apply. Character and personality are not affected.</p>
        <Setting title="Voice">
          <select
            className="select"
            aria-label="Voice"
            value={shown.voice}
            onChange={(e) => setCandidate({ ...shown, voice: Number(e.target.value) })}
          >
            {s.voices.map((name, i) => (
              <option key={name} value={i}>
                {name}
              </option>
            ))}
          </select>
        </Setting>
        <Setting title="Speed">
          <input
            type="range"
            aria-label="Speech speed"
            min={0.7}
            max={1.5}
            step={0.05}
            value={shown.speed}
            onChange={(e) => setCandidate({ ...shown, speed: Number(e.target.value) })}
          />
          <span className="mono" style={{ width: 40, textAlign: "right" }}>
            {shown.speed.toFixed(2)}x
          </span>
        </Setting>
        <div className="row" style={{ alignItems: "stretch", marginTop: 8 }}>
          <input
            className="input grow"
            aria-label="Preview text"
            value={sample}
            onChange={(e) => setSample(e.target.value)}
          />
          <button
            className="btn"
            disabled={!s.tts_installed || !sample.trim()}
            onClick={() => run("voice.say", { text: sample, voice: shown.voice, speed: shown.speed })}
          >
            {s.speaking ? "Playing..." : "Preview"}
          </button>
          {s.speaking && (
            <button className="btn" onClick={() => run("voice.stop_speaking")}>
              Stop
            </button>
          )}
        </div>
        <div className="row" style={{ marginTop: 8 }}>
          <button
            className="btn primary"
            disabled={!pending}
            onClick={async () => {
              await set(shown);
              setCandidate(null);
            }}
          >
            Apply
          </button>
          <button className="btn" disabled={!pending} onClick={() => setCandidate(null)}>
            Discard
          </button>
        </div>
      </section>
    </>
  );
}
