// U2 Desktop character: a small transparent always-on-top window showing the character,
// driven by the presentation state. It holds no state of its own.
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { EyeOff, MessageCircle } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { Avatar } from "../avatar/Avatar";
import { plainText } from "../design/mdparse";
import type { Gesture } from "../avatar/gestures";
import { op, useEvent } from "../core/api";
import { useCharacter, usePresentation } from "../core/state";
import { CharacterExtras } from "./CharacterExtras";
import { useCarry } from "./useCarry";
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
  const carrying = useCarry();
  const carry = useRef(carrying);
  carry.current = carrying;
  // Development builds let a script pick the character up; the next reading of the mouse
  // button then sets it down as a real drag would.
  if (import.meta.env.DEV) (window as unknown as Record<string, unknown>).__carry = carrying;

  // A small acknowledgement when the character has finished listening.
  useEffect(() => {
    if (lastMode.current === "listening" && presentation.mode === "thinking") gesture.current("nod");
    lastMode.current = presentation.mode;
  }, [presentation.mode]);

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

  // Clicks on the empty parts of the window go to whatever is behind it. Each time the
  // pointer is read, it is tested against the character's shape, the controls and the
  // bubble, and the shell is told whether the window should take the pointer. A 3D
  // character and the built-in one have a shape to test; images and the orb alone keep
  // the whole window.
  const hit = useRef<((clientX: number, clientY: number) => boolean) | null>(null);
  const surface = useRef<HTMLDivElement>(null);
  const ignoring = useRef(false);
  const shaped = character?.visible === true && character.pack.kind !== "images" && character.orb !== "only";
  const shapedNow = useRef(shaped);
  shapedNow.current = shaped;
  const passThrough = (ignore: boolean) => {
    if (ignore === ignoring.current) return;
    ignoring.current = ignore;
    void invoke("character_passthrough", { ignore }).catch(() => {});
  };
  useEffect(() => {
    if (!shaped) passThrough(false);
    return () => passThrough(false);
  }, [shaped]);

  /** `fx`, `fy`: the pointer as fractions of the window's width and height. */
  const decide = (fx: number, fy: number) => {
    const test = hit.current;
    const root = surface.current;
    // Until the model is ready, and while a press or drag is under way, nothing changes.
    if (!shapedNow.current || !test || !root || press.current) return passThrough(false);
    const x = fx * window.innerWidth;
    const y = fy * window.innerHeight;
    const inside = (rect: DOMRect | undefined, margin: number) =>
      !!rect &&
      x >= rect.left - margin &&
      x <= rect.right + margin &&
      y >= rect.top - margin &&
      y <= rect.bottom + margin;
    const onFigure = test(x, y);
    const onControls = inside(root.querySelector(".character-controls")?.getBoundingClientRect(), 10);
    const onBubble = inside(root.querySelector(".bubble")?.getBoundingClientRect(), 0);
    root.classList.toggle("pointer-near", onFigure || onControls);
    passThrough(!(onFigure || onControls || onBubble));
  };

  // The pointer anywhere on the screen, relative to the character's face. One question to
  // the shell per tick answers both where to look and where clicks belong.
  const globalCursor = async () => {
    const at = await invoke<[number, number, boolean] | null>("character_pointer");
    if (!at) return null;
    // The page hears nothing while the system drags the window: the button says when it ends.
    if (carry.current.button(at[2])) press.current = null;
    decide(at[0], at[1]);
    return { x: at[0] * 2 - 1, y: -(at[1] - 0.45) * 2 };
  };

  if (!character) return null;
  const spoken = plainText(bubble);
  const tail = spoken.length > 170 ? `...${spoken.slice(-170)}` : spoken;
  // A 3D character in full body, or with the orb above it, uses the whole window; so does
  // the built-in character, which is drawn in full body.
  const model = character.pack.kind === "model";
  const tall =
    (model && (character.framing === "full" || character.orb === "with")) ||
    (character.pack.kind === "builtin" && character.orb === "off");
  const stacked = !model && character.orb === "with";

  return (
    <div
      ref={surface}
      className={`character-surface ${tall ? "tall" : ""} ${stacked ? "stacked" : ""} ${character.orb === "only" ? "orb-only" : ""}`}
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
          carrying.lift();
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
            orb: character.orb,
            orbIntensity: character.orb_intensity,
            orbMotion: character.orb_motion,
            hitTest: (test) => (hit.current = test),
            carried: () => carry.current.carried(),
            sitting: carrying.sitting,
            seat: (where) => {
              carry.current.seat(where);
              if (import.meta.env.DEV) (window as unknown as Record<string, unknown>).__avatarSeat = where;
            },
          }}
        />
      </div>
      {/* After the figure: its shadow is a filter, which draws it over whatever comes before it. */}
      {tail && (
        <div className="bubble" role="status">
          {tail}
        </div>
      )}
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
