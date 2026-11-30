// P02 Character: the character's home. Its current state and presence, a way into
// conversation, and recent interactions. Appearance is configured in Character Setup.
import { Eye, EyeOff, MessagesSquare, Palette, SlidersHorizontal } from "lucide-react";
import { useState } from "react";
import { nav } from "../app/nav";
import { Avatar } from "../avatar/Avatar";
import { errorText, op, useQuery } from "../core/api";
import {
  type Persona,
  type ThreadSummary,
  useCharacter,
  usePresentation,
  useProviderStatus,
  useSetting,
} from "../core/state";
import { Notice, formatTime } from "../design/ui";
import { HomeExtras } from "./HomeExtras";
import "./main.css";

const modeText = {
  idle: "Here with you",
  listening: "Listening",
  thinking: "Thinking",
  speaking: "Talking",
};

export function CharacterHome() {
  const presentation = usePresentation();
  const character = useCharacter().data;
  const [persona] = useSetting<Persona>("persona");
  const provider = useProviderStatus().data;
  const threads = useQuery<ThreadSummary[]>("thread.list", null, ["conversation.changed"]).data ?? [];
  const [text, setText] = useState("");
  const [error, setError] = useState<string | null>(null);

  async function say() {
    if (!text.trim()) return;
    setError(null);
    try {
      const result = await op<{ thread_id: string }>("conversation.send", { text });
      setText("");
      nav.openMain("P03", result.thread_id);
    } catch (e) {
      setError(errorText(e));
    }
  }

  return (
    <div className="page">
      <div className="home">
        <div className="col">
          <div className="home-stage">
            {character && (
              <Avatar
                pack={character.pack}
                presentation={presentation}
                options={{
                  framing: character.framing,
                  followCursor: character.follow_cursor,
                  fps: character.fps,
                }}
              />
            )}
            <span className="chip ok state">{modeText[presentation.mode]}</span>
          </div>
          <div className="row" style={{ flexWrap: "wrap" }}>
            <button
              className="btn"
              onClick={() => op("character.set_visible", { visible: !character?.visible })}
              title="Only the desktop character's visibility changes"
            >
              {character?.visible ? <EyeOff aria-hidden /> : <Eye aria-hidden />}
              {character?.visible ? "Hide from desktop" : "Show on desktop"}
            </button>
            <button className="btn quiet" onClick={() => nav.openConfig("C02")}>
              <Palette aria-hidden /> Appearance
            </button>
          </div>
          {character?.problem && <Notice tone="warning">{character.problem}</Notice>}
        </div>

        <div className="home-side">
          <div>
            <h1>{persona?.name ?? "Franziska"}</h1>
            <p className="muted">
              {persona?.plain ? "Plain responses" : `${capitalize(persona?.style ?? "warm")} manner`},{" "}
              {supportText(persona?.support)}.{" "}
              <button className="linkbtn" onClick={() => nav.openConfig("C03")}>
                Change
              </button>
            </p>
          </div>

          {provider && !provider.configured ? (
            <Notice
              tone="warning"
              action={
                <button className="btn small" onClick={() => nav.openConfig("C05")}>
                  Open AI Providers
                </button>
              }
            >
              {persona?.name ?? "The character"} cannot reply yet: no model is configured.
            </Notice>
          ) : (
            <div className="quick-say">
              <input
                className="input"
                aria-label="Say something to the character"
                placeholder={`Say something to ${persona?.name ?? "the character"}...`}
                value={text}
                onChange={(e) => setText(e.target.value)}
                onKeyDown={(e) => e.key === "Enter" && say()}
              />
              <button className="btn primary" onClick={say} disabled={!text.trim()}>
                Talk
              </button>
            </div>
          )}
          {error && <Notice tone="danger">{error}</Notice>}

          <HomeExtras />

          <section className="section">
            <div className="row" style={{ justifyContent: "space-between" }}>
              <h2>Recent conversations</h2>
              <button className="btn quiet small" onClick={() => nav.openMain("P03")}>
                <MessagesSquare aria-hidden /> All
              </button>
            </div>
            {threads.length === 0 ? (
              <p className="hint">Nothing yet. Your conversations will appear here.</p>
            ) : (
              <div className="recent-list">
                {threads.slice(0, 5).map((t) => (
                  <button key={t.id} onClick={() => nav.openMain("P03", t.id)}>
                    <span className="truncate">{t.title}</span>
                    <span className="when">{formatTime(t.updated_at)}</span>
                  </button>
                ))}
              </div>
            )}
          </section>

          <div className="row">
            <button className="btn quiet small" onClick={() => nav.openConfig("C03")}>
              <SlidersHorizontal aria-hidden /> Personality and behaviour
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}

function capitalize(s: string) {
  return s.charAt(0).toUpperCase() + s.slice(1);
}

function supportText(support: string | undefined) {
  if (support === "listen") return "listens before advising";
  if (support === "advise") return "offers practical advice";
  return "balances listening and advice";
}
