// C14 Memory: how conversations and the journal become long-term memory, and the model
// that lets search find things by meaning. The records themselves are in Personal Memory.
import { useState } from "react";
import { nav } from "../app/nav";
import { errorText, op } from "../core/api";
import { useLearningStatus, useSetting } from "../core/state";
import { Notice, Setting, Toggle } from "../design/ui";

interface MemorySetting {
  new_chats_update: boolean;
  background_learning: boolean;
  learn_window: boolean;
  learn_from: string;
  learn_to: string;
}

export function MemorySettings() {
  const [memory, set] = useSetting<MemorySetting>("memory");
  const status = useLearningStatus().data;
  const [error, setError] = useState<string | null>(null);
  if (!memory) return null;
  const model = status?.search_model;
  return (
    <>
      <div className="page-head">
        <div>
          <h1>Memory</h1>
          <p className="hint">
            How the character comes to remember things. What it remembers is in Personal Memory.
          </p>
        </div>
        <button className="btn" onClick={() => nav.openMain("P11")}>
          Open Personal Memory
        </button>
      </div>
      <section className="section" id="memory">
        <h2>Learning</h2>
        <Setting
          title="New chats update memory"
          hint="The starting position of the Memory switch in a new chat. You can change it in each chat."
        >
          <Toggle
            label="New chats update memory"
            checked={memory.new_chats_update}
            onChange={(new_chats_update) => set({ new_chats_update })}
          />
        </Setting>
        <Setting
          title="Learn from conversations and the journal in the background"
          hint={`Uses the AI provider after a chat has been quiet for ${status?.idle_minutes ?? 10} minutes, to remember what the character did not save during the chat, and reads journal entries you typed the same way. Off: only what is saved during a chat is remembered, and what you say or write meanwhile is not learned from later.`}
        >
          <Toggle
            label="Learn from conversations and the journal in the background"
            checked={memory.background_learning}
            onChange={(background_learning) => set({ background_learning })}
          />
        </Setting>
        <Setting
          title="Only learn between these times"
          hint="Keeps background learning, and its use of the AI provider, to part of the day. Learn now in Personal Memory ignores it."
        >
          <Toggle
            label="Limit background learning to a time window"
            checked={memory.learn_window}
            disabled={!memory.background_learning}
            onChange={(learn_window) => set({ learn_window })}
          />
          <input
            className="input"
            type="time"
            aria-label="Learn from"
            value={memory.learn_from}
            disabled={!memory.learn_window || !memory.background_learning}
            onChange={(e) => set({ learn_from: e.target.value })}
          />
          <span className="muted">to</span>
          <input
            className="input"
            type="time"
            aria-label="Learn until"
            value={memory.learn_to}
            disabled={!memory.learn_window || !memory.background_learning}
            onChange={(e) => set({ learn_to: e.target.value })}
          />
        </Setting>
      </section>
      <section className="section" id="memory-search">
        <h2>Search</h2>
        <Setting
          title="Search by meaning"
          hint={
            model?.installed
              ? `Installed (${model.name}). ${model.indexed} items indexed. Runs on this computer.`
              : `Without it, memory and past chats are searched by keyword. The model runs on this computer; the download is about ${model?.download_mb ?? 150} MB.`
          }
        >
          {model?.installed ? (
            <span className="chip ok">Installed</span>
          ) : (
            <button
              className="btn small"
              disabled={model?.installing}
              onClick={() => op("memory.install_search_model").catch((e) => setError(errorText(e)))}
            >
              {model?.installing ? "Installing..." : "Download"}
            </button>
          )}
        </Setting>
        {error && <Notice tone="danger">{error}</Notice>}
      </section>
    </>
  );
}
