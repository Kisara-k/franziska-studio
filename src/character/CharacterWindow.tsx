// U2 Desktop character: a small transparent always-on-top window showing the character,
// driven by the presentation state. It holds no state of its own.
import { cursorPosition, getCurrentWindow } from "@tauri-apps/api/window";
import { EyeOff, MessageCircle } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { Avatar } from "../avatar/Avatar";
import { plainText } from "../design/mdparse";
import type { Gesture } from "../avatar/VrmAvatar";
import { op, useEvent } from "../core/api";
import { useCharacter, usePresentation } from "../core/state";
import { CharacterExtras } from "./CharacterExtras";
import "./character.css";

const BUBBLE_LINGER_MS = 7000;

export function CharacterWindow() {
  const presentation = usePresentation();
  const character = useCharacter().data;
  const [bubble, setBubble] = useState("");
  const clearTimer = useRef<number | undefined>(undefined);
  const press = useRef<{ x: number; y: number; dragged: boolean } | null>(null);
  const gesture = useRef<(g: Gesture) => void>(() => {});
  const lastMode = useRef(presentation.mode);

  // The pointer anywhere on the screen, relative to the character's face.
  const globalCursor = async () => {
    const win = getCurrentWindow();
    const [cursor, position, size] = await Promise.all([
      cursorPosition(),
      win.outerPosition(),
      win.outerSize(),
    ]);
    return {
      x: (cursor.x - (position.x + size.width / 2)) / (size.width / 2),
      y: -(cursor.y - (position.y + size.height * 0.45)) / (size.height / 2),
    };
  };

  // A small acknowledgement when the character has finished listening.
  useEffect(() => {
    if (lastMode.current === "listening" && presentation.mode === "thinking") gesture.current("nod");
    lastMode.current = presentation.mode;
  }, [presentation.mode]);

  useEffect(() => {
    document.body.classList.add("surface-transparent");
  }, []);

  useEvent("agent.delta", (p: { text: string }) => {
    window.clearTimeout(clearTimer.current);
    setBubble((prev) => prev + p.text);
  });
  useEvent("agent.finished", (p: { status: string; text: string }) => {
    window.clearTimeout(clearTimer.current);
    if (p.status === "failed" && !p.text) setBubble("I can't reach my model right now.");
    clearTimer.current = window.setTimeout(() => setBubble(""), BUBBLE_LINGER_MS);
  });
  useEvent("conversation.changed", () => {
    // A new turn starts with an empty bubble.
    if (presentation.mode === "idle") return;
  });
  useEffect(() => {
    if (presentation.mode === "thinking") setBubble("");
  }, [presentation.mode]);

  if (!character) return null;
  const spoken = plainText(bubble);
  const tail = spoken.length > 170 ? `...${spoken.slice(-170)}` : spoken;

  return (
    <div
      className="character-surface"
      onContextMenu={(e) => e.preventDefault()}
      onPointerDown={(e) => {
        if (e.button !== 0 || (e.target as HTMLElement).closest("button")) return;
        press.current = { x: e.screenX, y: e.screenY, dragged: false };
      }}
      onPointerMove={(e) => {
        const p = press.current;
        if (!p || p.dragged || e.buttons !== 1) return;
        if (Math.hypot(e.screenX - p.x, e.screenY - p.y) > 4) {
          p.dragged = true;
          void getCurrentWindow().startDragging();
        }
      }}
      onPointerUp={(e) => {
        const p = press.current;
        press.current = null;
        if (p && !p.dragged && !(e.target as HTMLElement).closest("button")) {
          gesture.current("hop");
        }
      }}
      onDoubleClick={(e) => {
        if (!(e.target as HTMLElement).closest("button"))
          void op("shell.open", { workspace: "main", target: "P03" });
      }}
      onWheel={(e) => {
        const next = Math.round((character.scale + (e.deltaY < 0 ? 0.1 : -0.1)) * 10) / 10;
        if (next >= 0.6 && next <= 2) void op("character.set_scale", { scale: next });
      }}
    >
      {tail && (
        <div className="bubble" role="status">
          {tail}
        </div>
      )}
      <div className="character-figure" title="Double-click to talk, drag to move, scroll to resize">
        <Avatar
          pack={character.pack}
          presentation={presentation}
          options={{
            framing: character.framing,
            followCursor: character.follow_cursor,
            fps: character.fps,
            globalCursor,
            active: character.visible,
            gestures: (play) => (gesture.current = play),
          }}
        />
      </div>
      <div className="character-controls">
        <CharacterExtras />
        <button
          aria-label="Talk"
          title="Talk"
          onClick={() => op("shell.open", { workspace: "main", target: "P03" })}
        >
          <MessageCircle aria-hidden />
        </button>
        <button
          aria-label="Hide the character"
          title="Hide the character (bring it back from the tray)"
          onClick={() => op("character.set_visible", { visible: false })}
        >
          <EyeOff aria-hidden />
        </button>
      </div>
    </div>
  );
}
