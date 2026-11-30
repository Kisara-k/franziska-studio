// Character Setup controls for rendered (3D) characters: sample downloads and how the
// model is framed and animated.
import { useState } from "react";
import { errorText, op, useQuery } from "../core/api";
import { type CharacterSample, useCharacter, useJobs } from "../core/state";
import { Notice, Segmented, Setting, Toggle } from "../design/ui";

export function CharacterSetupExtra() {
  const character = useCharacter().data;
  const samples = useQuery<CharacterSample[]>("character.samples", null, ["character.changed"]);
  const jobs = useJobs().data ?? [];
  const [error, setError] = useState<string | null>(null);
  if (!character) return null;
  const downloading = jobs.some((j) => j.kind === "character.install" && !j.finished_at);
  const isModel = character.pack.kind === "model";

  return (
    <>
      <section className="section" id="samples">
        <h2>Sample 3D characters</h2>
        <p className="hint">
          Rigged VRM models published as samples by the VRM Consortium. They are downloaded from the publisher
          when you ask, with their license note, and appear in the list above.
        </p>
        {(samples.data ?? []).map((s) => (
          <Setting key={s.id} title={s.name} hint={`${s.credit}. ${s.license}. About ${s.size_mb} MB.`}>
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
        {character.pack.license && (
          <p className="hint selectable" style={{ marginTop: 8, whiteSpace: "pre-wrap" }}>
            In use: {character.pack.license.trim()}
          </p>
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
        <Setting title="Follow the pointer" hint="Eyes and head turn toward the mouse pointer.">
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
