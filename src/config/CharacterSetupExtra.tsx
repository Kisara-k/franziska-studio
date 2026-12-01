// Character Setup controls for rendered (3D) characters: sample downloads and how the
// model is framed and animated.
import { useEffect, useState } from "react";
import { errorText, op, useQuery } from "../core/api";
import { type CharacterSample, useCharacter, useJobs } from "../core/state";
import { Notice, Segmented, Setting, Toggle } from "../design/ui";

/** Whether the system asks for less motion (Windows: animation effects off), kept current. */
function useReducedMotion(): boolean {
  const query = "(prefers-reduced-motion: reduce)";
  const [reduced, setReduced] = useState(() => window.matchMedia?.(query).matches ?? false);
  useEffect(() => {
    const list = window.matchMedia?.(query);
    if (!list) return;
    const onChange = () => setReduced(list.matches);
    list.addEventListener("change", onChange);
    return () => list.removeEventListener("change", onChange);
  }, []);
  return reduced;
}

export function CharacterSetupExtra() {
  const character = useCharacter().data;
  const samples = useQuery<CharacterSample[]>("character.samples", null, ["character.changed"]);
  const jobs = useJobs().data ?? [];
  const [error, setError] = useState<string | null>(null);
  const systemReducesMotion = useReducedMotion();
  if (!character) return null;
  const downloading = jobs.some((j) => j.kind === "character.install" && !j.finished_at);
  const isModel = character.pack.kind === "model";

  return (
    <>
      <section className="section" id="samples">
        <h2>Sample 3D characters</h2>
        {(samples.data ?? []).map((s) => (
          <Setting key={s.id} title={s.name} hint={`${s.credit}. About ${s.size_mb} MB.`}>
            {s.installed ? (
              <span className="chip ok">Downloaded</span>
            ) : (
              <button
                className="btn"
                disabled={downloading}
                onClick={async () => {
                  setError(null);
                  try {
                    await op("character.install_sample", { id: s.id });
                  } catch (e) {
                    setError(errorText(e));
                  }
                }}
              >
                {downloading ? "Downloading..." : "Download"}
              </button>
            )}
          </Setting>
        ))}
        {error && <Notice tone="danger">{error}</Notice>}
      </section>

      <section className="section">
        <h2>The orb</h2>
        <p className="hint">
          A small glowing sphere that shows what the character is doing: floating quietly while idle, drawing
          ripples in while listening, lit node by node while thinking, pulsing and sending ripples out with
          the voice, and flaring when the character acts.
        </p>
        <Setting title="Show the orb">
          <Segmented
            label="Show the orb"
            value={character.orb}
            options={[
              { value: "off", label: "Off" },
              { value: "with", label: "Beside" },
              { value: "only", label: "Alone" },
            ]}
            onChange={(orb) => op("character.set_rendering", { orb })}
          />
        </Setting>
        {character.orb !== "off" && (
          <Setting title="Brightness">
            <Segmented
              label="Orb brightness"
              value={String(character.orb_intensity)}
              options={[
                { value: "0.6", label: "Soft" },
                { value: "1", label: "Normal" },
                { value: "1.4", label: "Bright" },
              ]}
              onChange={(v) => op("character.set_rendering", { orb_intensity: Number(v) })}
            />
          </Setting>
        )}
        {character.orb !== "off" && (
          <Setting
            title="Motion"
            hint={
              character.orb_motion === "system"
                ? systemReducesMotion
                  ? "Windows animation effects are off, so it is still."
                  : "Follows Windows animation effects, which are on."
                : character.orb_motion === "still"
                  ? "A steady glow."
                  : "Moves even with Windows animation effects off."
            }
          >
            <Segmented
              label="Orb motion"
              value={character.orb_motion}
              options={[
                { value: "system", label: "System" },
                { value: "lively", label: "Lively" },
                { value: "gentle", label: "Gentle" },
                { value: "still", label: "Still" },
              ]}
              onChange={(orb_motion) => op("character.set_rendering", { orb_motion })}
            />
          </Setting>
        )}
      </section>

      <section className="section">
        <h2>Animation and interaction</h2>
        <p className="hint">
          {isModel
            ? "Applies to the 3D character. Motion is generated from what the character is doing; a .vrma file named after a state (idle, thinking, listening, speaking, wave) in the character's folder replaces it."
            : "These apply when a 3D character is in use."}
        </p>
        <Setting title="Framing">
          <Segmented
            label="Framing"
            value={character.framing}
            options={[
              { value: "upper", label: "Upper body" },
              { value: "full", label: "Full body" },
            ]}
            onChange={(framing) => op("character.set_rendering", { framing })}
          />
        </Setting>
        <Setting title="Follow the pointer">
          <Toggle
            label="Follow the pointer"
            checked={character.follow_cursor}
            onChange={(follow_cursor) => op("character.set_rendering", { follow_cursor })}
          />
        </Setting>
        <Setting
          title="Smoothness"
          hint="Higher uses more of the graphics processor while the character is visible."
        >
          <Segmented
            label="Frames per second"
            value={String(character.fps)}
            options={[
              { value: "15", label: "15" },
              { value: "30", label: "30" },
              { value: "60", label: "60" },
            ]}
            onChange={(fps) => op("character.set_rendering", { fps: Number(fps) })}
          />
        </Setting>
      </section>
    </>
  );
}
