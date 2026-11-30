// C02 Character Setup, C03 Personality & Behaviour, C05 AI Providers. Each is configured
// independently: changing one never changes another.
import { useEffect, useState } from "react";
import { Avatar } from "../avatar/Avatar";
import { errorText, op, useQuery } from "../core/api";
import {
  type CharacterPack,
  type Persona,
  type Presentation,
  useCharacter,
  usePresentation,
  useProviderStatus,
  useSetting,
} from "../core/state";
import { Markdown } from "../design/Markdown";
import { Field, Notice, Segmented, Setting, Toggle } from "../design/ui";
import { CharacterSetupExtra } from "./CharacterSetupExtra";
import "./config.css";

const MODES: Presentation["mode"][] = ["idle", "listening", "thinking", "speaking"];
const EXPRESSIONS: Presentation["expression"][] = [
  "neutral",
  "happy",
  "sad",
  "surprised",
  "angry",
  "relaxed",
];

export function CharacterSetup() {
  const character = useCharacter();
  const packs = useQuery<CharacterPack[]>("character.packs", null, ["character.changed"]);
  const actual = usePresentation();
  const [preview, setPreview] = useState<Presentation | null>(null);
  const [candidate, setCandidate] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const state = character.data;
  if (!state) return null;
  const shownPack = packs.data?.find((p) => p.id === (candidate ?? state.pack.id)) ?? state.pack;
  const pending = candidate !== null && candidate !== state.pack.id;

  return (
    <>
      <div className="page-head">
        <div>
          <h1>Character Setup</h1>
          <p>How the character looks and where it appears. Personality and voice are separate.</p>
        </div>
      </div>

      <div className="setup-grid">
        <div className="col">
          <div className="setup-stage">
            <Avatar
              pack={shownPack}
              presentation={preview ?? actual}
              options={{ framing: state.framing, followCursor: state.follow_cursor, fps: state.fps }}
              onProblem={setError}
            />
            {pending && <span className="chip warning stage-chip">Preview, not applied</span>}
          </div>
          <div className="field">
            <span className="field-label">Preview a state</span>
            <div className="chip-row">
              {MODES.map((m) => (
                <button
                  key={m}
                  className="btn small"
                  aria-pressed={preview?.mode === m}
                  onClick={() => setPreview({ mode: m, expression: preview?.expression ?? "neutral" })}
                >
                  {m}
                </button>
              ))}
            </div>
            <div className="chip-row">
              {EXPRESSIONS.map((x) => (
                <button
                  key={x}
                  className="btn small"
                  aria-pressed={preview?.expression === x}
                  onClick={() => setPreview({ mode: preview?.mode ?? "idle", expression: x })}
                >
                  {x}
                </button>
              ))}
              {preview && (
                <button className="btn small quiet" onClick={() => setPreview(null)}>
                  Follow live
                </button>
              )}
            </div>
          </div>
        </div>

        <div className="col">
          <section className="section">
            <h2>Character</h2>
            <p className="hint">
              Choose a character to preview it, then apply. Only the appearance changes; personality, voice
              and conversations stay as they are.
            </p>
            <div className="pack-list" role="radiogroup" aria-label="Character">
              {(packs.data ?? []).map((p) => (
                <button
                  key={p.id}
                  role="radio"
                  aria-checked={(candidate ?? state.pack.id) === p.id}
                  className="pack"
                  onClick={() => setCandidate(p.id)}
                >
                  <span className="truncate">{p.name}</span>
                  <span className="hint">
                    {p.kind === "builtin" ? "Built-in" : p.kind === "model" ? "3D model" : "Images"}
                    {state.pack.id === p.id ? ", in use" : ""}
                  </span>
                </button>
              ))}
            </div>
            <div className="row" style={{ marginTop: 8 }}>
              <button
                className="btn primary"
                disabled={!pending}
                onClick={async () => {
                  try {
                    await op("character.select", { pack: candidate });
                    setCandidate(null);
                    setError(null);
                  } catch (e) {
                    setError(errorText(e));
                  }
                }}
              >
                Apply
              </button>
              <button className="btn" disabled={!pending} onClick={() => setCandidate(null)}>
                Discard preview
              </button>
            </div>
            {(error || state.problem) && <Notice tone="warning">{error ?? state.problem}</Notice>}
            <p className="hint" style={{ marginTop: 8 }}>
              To add your own, create a folder in <span className="mono selectable">{state.folder}</span>{" "}
              holding a <span className="mono">.vrm</span> model, or images named after states (
              <span className="mono">idle</span>, <span className="mono">thinking</span>,{" "}
              <span className="mono">speaking</span>, <span className="mono">listening</span>) or expressions.
              Only use assets you have a license for.
            </p>
          </section>

          <section className="section">
            <h2>Desktop presence</h2>
            <Setting
              title="Show the character on the desktop"
              hint="Hiding it stops nothing: conversation and everything else continue."
              id="visible"
            >
              <Toggle
                label="Show the character on the desktop"
                checked={state.visible}
                onChange={(v) => op("character.set_visible", { visible: v })}
              />
            </Setting>
            <Setting title="Size">
              <input
                type="range"
                aria-label="Character size"
                min={0.6}
                max={2}
                step={0.1}
                value={state.scale}
                onChange={(e) => op("character.set_scale", { scale: Number(e.target.value) })}
              />
              <span className="mono" style={{ width: 36, textAlign: "right" }}>
                {Math.round(state.scale * 100)}%
              </span>
            </Setting>
            <Setting title="Placement" hint="Drag the character to move it; its place is remembered.">
              <button className="btn" onClick={() => op("character.reset_position")}>
                Reset to corner
              </button>
            </Setting>
          </section>
          <CharacterSetupExtra />
        </div>
      </div>
    </>
  );
}

const STYLES = [
  { value: "warm", label: "Warm" },
  { value: "playful", label: "Playful" },
  { value: "calm", label: "Calm" },
  { value: "dry", label: "Dry" },
  { value: "formal", label: "Formal" },
];

export function Personality() {
  const [saved, save] = useSetting<Persona>("persona");
  const [draft, setDraft] = useState<Persona | null>(null);
  const [sample, setSample] = useState("I had a rough day and I am not sure what to do with my evening.");
  const [preview, setPreview] = useState<{ text?: string; error?: string; busy?: boolean }>({});
  useEffect(() => {
    if (saved && !draft) setDraft(saved);
  }, [saved, draft]);
  if (!saved || !draft) return null;
  const dirty = JSON.stringify(saved) !== JSON.stringify(draft);
  const set = (patch: Partial<Persona>) => setDraft({ ...draft, ...patch });

  async function runPreview() {
    setPreview({ busy: true });
    try {
      const out = await op<{ text: string }>("persona.preview", { persona: draft, text: sample });
      setPreview({ text: out.text });
    } catch (e) {
      setPreview({ error: errorText(e) });
    }
  }

  return (
    <>
      <div className="page-head">
        <div>
          <h1>Personality & Behaviour</h1>
          <p>How the character talks and supports you. This never changes what it is allowed to do.</p>
        </div>
        <div className="row">
          {dirty && <span className="chip warning">Not applied</span>}
          <button className="btn" disabled={!dirty} onClick={() => setDraft(saved)}>
            Discard
          </button>
          <button className="btn primary" disabled={!dirty} onClick={() => save(draft)}>
            Apply
          </button>
        </div>
      </div>

      <section className="section">
        <h2>Manner</h2>
        <Setting title="Name" hint="What the character calls itself.">
          <input
            className="input"
            style={{ width: 180 }}
            aria-label="Character name"
            value={draft.name}
            maxLength={40}
            onChange={(e) => set({ name: e.target.value })}
          />
        </Setting>
        <Setting title="Communication style">
          <Segmented
            label="Communication style"
            value={draft.style}
            options={STYLES}
            onChange={(style) => set({ style })}
          />
        </Setting>
        <div className="setting" style={{ alignItems: "flex-start" }}>
          <Field
            label="In your own words (optional)"
            hint="Added to the style above, for example: uses dry humour, calls me by my nickname."
          >
            {(id) => (
              <textarea
                id={id}
                className="textarea"
                rows={2}
                style={{ width: "100%" }}
                value={draft.custom_style}
                maxLength={600}
                onChange={(e) => set({ custom_style: e.target.value })}
              />
            )}
          </Field>
        </div>
        <Setting
          title="Plain responses"
          hint="Neutral wording with no role play or expression. Everything else works the same."
        >
          <Toggle label="Plain responses" checked={draft.plain} onChange={(plain) => set({ plain })} />
        </Setting>
      </section>

      <section className="section">
        <h2>Support</h2>
        <Setting
          title="When you share something difficult"
          hint="Whether the character mostly listens or offers advice."
        >
          <Segmented
            label="Listening versus advising"
            value={draft.support}
            options={[
              { value: "listen", label: "Listen" },
              { value: "balanced", label: "Balanced" },
              { value: "advise", label: "Advise" },
            ]}
            onChange={(support) => set({ support })}
          />
        </Setting>
        <Setting
          title="Initiative"
          hint="How readily it asks follow-up questions and offers ideas within a conversation."
        >
          <Segmented
            label="Initiative"
            value={draft.initiative}
            options={[
              { value: "off", label: "Off" },
              { value: "low", label: "Low" },
              { value: "medium", label: "Medium" },
              { value: "high", label: "High" },
            ]}
            onChange={(initiative) => set({ initiative })}
          />
        </Setting>
      </section>

      <section className="section">
        <h2>Preview</h2>
        <p className="hint">
          Try the settings above on a sample message before applying. The preview is not saved to any
          conversation.
        </p>
        <div className="row" style={{ alignItems: "stretch" }}>
          <input
            className="input grow"
            aria-label="Sample message"
            value={sample}
            onChange={(e) => setSample(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && runPreview()}
          />
          <button className="btn" onClick={runPreview} disabled={preview.busy || !sample.trim()}>
            {preview.busy ? "Asking..." : "Preview"}
          </button>
        </div>
        {preview.text && <Markdown text={preview.text} className="preview-reply" />}
        {preview.error && <Notice tone="danger">{preview.error}</Notice>}
      </section>
    </>
  );
}

export function Providers() {
  const status = useProviderStatus();
  const [saved, save] = useSetting<{ base_url: string; model: string }>("provider");
  const [draft, setDraft] = useState<{ base_url: string; model: string } | null>(null);
  const [key, setKey] = useState("");
  const [models, setModels] = useState<string[]>([]);
  const [result, setResult] = useState<{ ok: boolean; message: string } | null>(null);
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    if (saved && !draft) setDraft(saved);
  }, [saved, draft]);
  if (!saved || !draft || !status.data) return null;
  const dirty = draft.base_url !== saved.base_url || draft.model !== saved.model;

  async function test() {
    setBusy(true);
    setResult(null);
    try {
      if (dirty) await save(draft!);
      const out = await op<{ ok: boolean; message: string; models?: string[] }>("provider.test");
      setResult(out);
      setModels(out.models ?? []);
    } catch (e) {
      setResult({ ok: false, message: errorText(e) });
    } finally {
      setBusy(false);
    }
  }

  return (
    <>
      <div className="page-head">
        <div>
          <h1>AI Providers</h1>
          <p>The model the character thinks with. Any OpenAI-compatible endpoint works, local or remote.</p>
        </div>
        <span className={`chip ${status.data.configured ? "ok" : "warning"}`}>
          {status.data.configured ? "Configured" : "Not configured"}
        </span>
      </div>

      <section className="section">
        <h2>Connection</h2>
        <div className="col" style={{ marginTop: 8 }}>
          <Field
            label="Address"
            hint="The base address of the endpoint, for example http://127.0.0.1:8317 or https://api.openai.com/v1."
          >
            {(id) => (
              <input
                id={id}
                className="input"
                placeholder="http://127.0.0.1:8317"
                value={draft.base_url}
                onChange={(e) => setDraft({ ...draft, base_url: e.target.value })}
              />
            )}
          </Field>
          <Field
            label="Model"
            hint={
              models.length
                ? `${models.length} models offered by this endpoint.`
                : "The model name as the endpoint expects it."
            }
          >
            {(id) => (
              <>
                <input
                  id={id}
                  className="input"
                  list="provider-models"
                  placeholder="model name"
                  value={draft.model}
                  onChange={(e) => setDraft({ ...draft, model: e.target.value })}
                />
                <datalist id="provider-models">
                  {models.map((m) => (
                    <option key={m} value={m} />
                  ))}
                </datalist>
              </>
            )}
          </Field>
          <div className="row">
            <button className="btn primary" disabled={!dirty} onClick={() => save(draft)}>
              Save
            </button>
            <button className="btn" onClick={test} disabled={busy || !draft.base_url.trim()}>
              {busy ? "Checking..." : dirty ? "Save and test" : "Test connection"}
            </button>
            {dirty && <span className="chip warning">Not saved</span>}
          </div>
          {result && <Notice tone={result.ok ? "ok" : "danger"}>{result.message}</Notice>}
        </div>
      </section>

      <section className="section" id="api-key">
        <h2>Key</h2>
        <p className="hint">
          Stored in the Windows credential store, never in the database or in backups, and never shown again
          after saving. Leave it out for a local endpoint that needs none.
        </p>
        <Setting title={status.data.has_key ? "A key is stored" : "No key stored"}>
          <input
            className="input"
            type="password"
            autoComplete="off"
            aria-label="Provider key"
            placeholder={status.data.has_key ? "Replace the key" : "Enter a key"}
            style={{ width: 240 }}
            value={key}
            onChange={(e) => setKey(e.target.value)}
          />
          <button
            className="btn primary"
            disabled={!key.trim()}
            onClick={async () => {
              try {
                await op("provider.set_key", { key });
                setKey("");
                setResult(null);
              } catch (e) {
                setResult({ ok: false, message: errorText(e) });
              }
            }}
          >
            Store
          </button>
          <button className="btn" disabled={!status.data.has_key} onClick={() => op("provider.clear_key")}>
            Remove
          </button>
        </Setting>
      </section>
    </>
  );
}
