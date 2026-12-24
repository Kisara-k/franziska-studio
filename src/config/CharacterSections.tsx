// C02 Character Setup and C03 Personality. Each is configured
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
  useSetting,
} from "../core/state";
import { Markdown } from "../design/Markdown";
import { Field, Notice, Setting, Toggle } from "../design/ui";
import { CharacterSetupExtra } from "./CharacterSetupExtra";
import "./config.css";
import { ToggleBar } from "../theme-kit/ui/ToggleBar";
import { Slider } from "../theme-kit/ui/Slider";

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
        </div>
      </div>

      <div className="setup-grid">
        <div className="col">
          <div className="setup-stage">
            <Avatar
              pack={shownPack}
              presentation={preview ?? actual}
              options={{
                framing: state.framing,
                followCursor: state.follow_cursor,
                fps: state.fps,
                orb: state.orb,
                orbIntensity: state.orb_intensity,
                orbMotion: state.orb_motion,
              }}
              onProblem={setError}
            />
            {pending && <span className="badge warn stage-chip">Preview, not applied</span>}
          </div>
          <Field label="Preview a state">
            {() => (
              <>
                <div className="chip-row">
                  {MODES.map((m) => (
                    <button
                      key={m}
                      className="chip"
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
                      className="chip"
                      aria-pressed={preview?.expression === x}
                      onClick={() => setPreview({ mode: preview?.mode ?? "idle", expression: x })}
                    >
                      {x}
                    </button>
                  ))}
                  {preview && (
                    <button className="btn small ghost" onClick={() => setPreview(null)}>
                      Follow live
                    </button>
                  )}
                </div>
              </>
            )}
          </Field>
        </div>

        <div className="col">
          <section className="section">
            <h2>Character</h2>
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
            </p>
          </section>

          <section className="section">
            <h2>Desktop presence</h2>
            <Setting title="Show the character on the desktop" id="visible">
              <Toggle
                label="Show the character on the desktop"
                checked={state.visible}
                onChange={(v) => op("character.set_visible", { visible: v })}
              />
            </Setting>
            <Setting title="Size">
              <Slider
                aria-label="Character size"
                min={60}
                max={200}
                step={10}
                unit="%"
                value={Math.round(state.scale * 100)}
                onChange={(size) => op("character.set_scale", { scale: size / 100 })}
              />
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
          <h1>Personality</h1>
        </div>
        <div className="row">
          {dirty && <span className="badge warn">Not applied</span>}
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
        <Setting title="Name">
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
          <ToggleBar
            aria-label="Communication style"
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
                className="input textarea"
                rows={2}
                style={{ width: "100%" }}
                value={draft.custom_style}
                maxLength={600}
                onChange={(e) => set({ custom_style: e.target.value })}
              />
            )}
          </Field>
        </div>
        <Setting title="Plain responses" hint="Neutral wording with no role play or expression.">
          <Toggle label="Plain responses" checked={draft.plain} onChange={(plain) => set({ plain })} />
        </Setting>
      </section>

      <section className="section">
        <h2>Support</h2>
        <Setting title="When you share something difficult">
          <ToggleBar
            aria-label="Listening versus advising"
            value={draft.support}
            options={[
              { value: "listen", label: "Listen" },
              { value: "balanced", label: "Balanced" },
              { value: "advise", label: "Advise" },
            ]}
            onChange={(support) => set({ support })}
          />
        </Setting>
        <Setting title="Initiative">
          <ToggleBar
            aria-label="Initiative"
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
