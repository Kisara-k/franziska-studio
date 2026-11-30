// The lightweight surfaces: quick interaction (U3), the shortcut wheel (U4) and widgets
// (U5). Each is a small window of the same frontend acting on the same state as the
// primary window. None is a management interface: they link to the owning destination.
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Check, ExternalLink, Play, Settings, X } from "lucide-react";
import { type ReactNode, useEffect, useRef, useState } from "react";
import { errorText, op, useEvent, useQuery } from "../core/api";
import { useFocus, type Task } from "../core/ext";
import {
  type Message,
  type Thread,
  type ThreadSummary,
  useActiveTurns,
  useProviderStatus,
} from "../core/state";
import { FocusControls } from "../design/Focus";
import { Markdown } from "../design/Markdown";
import { MicButton, StopSpeakingButton } from "../design/VoiceControls";
import "./surfaces.css";

function useTransparentBody() {
  useEffect(() => {
    document.body.classList.add("surface-transparent");
  }, []);
}

const hide = (surface: string) => op("surface.show", { surface, visible: false }).catch(() => {});
const open = (target: string, workspace = "main") => op("shell.open", { workspace, target }).catch(() => {});

/** A small draggable frame. Dragging starts anywhere that is not a control. */
function Frame(props: { label: string; children: ReactNode; className?: string }) {
  return (
    <div
      className={`surface-frame ${props.className ?? ""}`}
      onPointerDown={(e) => {
        if (e.button === 0 && !(e.target as HTMLElement).closest("button, input, textarea, a")) {
          void getCurrentWindow().startDragging();
        }
      }}
      onContextMenu={(e) => e.preventDefault()}
    >
      {props.children}
    </div>
  );
}

function quickText(m: Message, live: string): string {
  if (m.status === "streaming") return live || "...";
  if (m.content) return m.content;
  return m.status === "failed" ? `No reply: ${m.meta?.error?.message ?? "the request failed."}` : "";
}

// ---- U3 Quick interaction ------------------------------------------------------------

export function QuickSurface() {
  useTransparentBody();
  const provider = useProviderStatus().data;
  const threads = useQuery<ThreadSummary[]>("thread.list", null, ["conversation.changed"]).data ?? [];
  // Quick interaction continues the latest normal chat; a private chat is only used on purpose.
  const threadId = threads.find((t) => t.mode !== "private")?.id ?? null;
  const thread = useQuery<Thread>(threadId ? "thread.get" : null, { id: threadId }, [
    "conversation.changed",
  ]).data;
  const turns = useActiveTurns().data ?? [];
  const [live, setLive] = useState("");
  const [text, setText] = useState("");
  const [error, setError] = useState<string | null>(null);
  const input = useRef<HTMLInputElement>(null);
  const busy = turns.some((t) => t.thread_id === threadId);

  useEvent(
    "agent.delta",
    (p: { thread_id: string; text: string }) => p.thread_id === threadId && setLive((v) => v + p.text),
  );
  useEvent("agent.finished", () => setLive(""));
  // Focus goes to the input whenever the surface is summoned.
  useEvent("surface.changed", (p: { surface: string; visible: boolean }) => {
    if (p.surface === "quick" && p.visible) window.setTimeout(() => input.current?.focus(), 60);
  });
  useEffect(() => {
    input.current?.focus();
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && hide("quick");
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const send = async () => {
    if (!text.trim() || busy) return;
    try {
      await op("conversation.send", { thread_id: threadId, text });
      setText("");
      setError(null);
    } catch (e) {
      setError(errorText(e));
    }
  };

  const recent: Message[] = (thread?.messages ?? [])
    .filter((m) => m.role !== "tool" || m.status === "pending")
    .slice(-4);
  return (
    <Frame label="Quick interaction" className="quick">
      <div className="surface-head">
        <span className="surface-title">Franziska</span>
        <span className="grow" />
        <button
          className="surface-icon"
          aria-label="Open the conversation in the window"
          title="Open in the window"
          onClick={() => open("P03")}
        >
          <ExternalLink aria-hidden />
        </button>
        <button className="surface-icon" aria-label="Close" title="Close (Esc)" onClick={() => hide("quick")}>
          <X aria-hidden />
        </button>
      </div>
      <div className="quick-thread" aria-live="polite">
        {recent.length === 0 && <div className="hint">Ask something, or give a short command.</div>}
        {recent.map((m) =>
          m.role === "tool" ? (
            <div key={m.id} className="quick-approval">
              <span>{String(m.meta?.summary ?? "An action needs your approval")}</span>
              <button
                className="btn small primary"
                onClick={() =>
                  op("approval.decide", { id: m.meta?.approval_id, approve: true }).catch(() => {})
                }
              >
                Approve
              </button>
              <button
                className="btn small"
                onClick={() =>
                  op("approval.decide", { id: m.meta?.approval_id, approve: false }).catch(() => {})
                }
              >
                Decline
              </button>
            </div>
          ) : (
            <div key={m.id} className={`quick-msg ${m.role}`}>
              {m.role === "assistant" ? <Markdown text={quickText(m, live)} /> : m.content}
            </div>
          ),
        )}
      </div>
      {provider && !provider.configured ? (
        <button className="btn" onClick={() => open("C05", "config")}>
          The character is unavailable. Open AI Providers
        </button>
      ) : (
        <div className="quick-input">
          <input
            ref={input}
            aria-label="Message"
            placeholder="Say something..."
            value={text}
            onChange={(e) => setText(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && send()}
          />
          <StopSpeakingButton className="surface-icon" />
          <MicButton
            className="surface-icon"
            threadId={threadId}
            onUnavailable={() => open("C04", "config")}
          />
          {busy ? (
            <button className="btn small" onClick={() => op("conversation.cancel", { thread_id: threadId })}>
              Stop
            </button>
          ) : (
            <button className="btn small primary" disabled={!text.trim()} onClick={send}>
              Send
            </button>
          )}
        </div>
      )}
      {error && <div className="hint">{error}</div>}
    </Frame>
  );
}

// ---- U4 Shortcut wheel ---------------------------------------------------------------

interface Shortcut {
  id: string;
  name: string;
  kind: string;
  enabled: boolean;
  in_wheel: boolean;
}

export function WheelSurface() {
  useTransparentBody();
  const shortcuts = (useQuery<Shortcut[]>("shortcut.list", null, ["shortcuts.changed"]).data ?? []).filter(
    (s) => s.in_wheel,
  );
  const [message, setMessage] = useState<string | null>(null);
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && hide("wheel");
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
  useEvent(
    "surface.changed",
    (p: { surface: string; visible: boolean }) => p.surface === "wheel" && p.visible && setMessage(null),
  );

  const run = async (s: Shortcut) => {
    try {
      await op("shortcut.run", { id: s.id });
      void hide("wheel");
    } catch (e) {
      // A denied or unavailable action says why and stays open with a way to fix it.
      setMessage(errorText(e));
    }
  };
  const radius = 128;
  return (
    <div className="wheel" onContextMenu={(e) => e.preventDefault()}>
      {shortcuts.map((s, i) => {
        const angle = (i / shortcuts.length) * Math.PI * 2 - Math.PI / 2;
        return (
          <button
            key={s.id}
            className="wheel-item"
            data-disabled={!s.enabled}
            style={{ transform: `translate(${Math.cos(angle) * radius}px, ${Math.sin(angle) * radius}px)` }}
            onClick={() => run(s)}
          >
            {s.name}
          </button>
        );
      })}
      <div className="wheel-center">
        {message ? (
          <>
            <span>{message}</span>
            <button className="btn small" onClick={() => open("C07", "config").then(() => hide("wheel"))}>
              Open Shortcuts
            </button>
          </>
        ) : shortcuts.length === 0 ? (
          <>
            <span>No shortcuts in the wheel yet.</span>
            <button className="btn small" onClick={() => open("C07", "config").then(() => hide("wheel"))}>
              Add shortcuts
            </button>
          </>
        ) : (
          <button
            className="surface-icon"
            aria-label="Configure shortcuts"
            title="Configure"
            onClick={() => open("C07", "config").then(() => hide("wheel"))}
          >
            <Settings aria-hidden />
          </button>
        )}
      </div>
    </div>
  );
}

// ---- U5 Widgets ----------------------------------------------------------------------

function WidgetHead(props: { title: string; surface: string; target: string }) {
  return (
    <div className="surface-head">
      <button className="surface-title linkish" onClick={() => open(props.target)} title="Open in the window">
        {props.title}
      </button>
      <span className="grow" />
      <button
        className="surface-icon"
        aria-label="Widget settings"
        title="Widget settings"
        onClick={() => open("C08", "config")}
      >
        <Settings aria-hidden />
      </button>
      <button
        className="surface-icon"
        aria-label="Hide this widget"
        title="Hide. Show it again from Widgets."
        onClick={() => hide(props.surface)}
      >
        <X aria-hidden />
      </button>
    </div>
  );
}

export function TimerWidget() {
  useTransparentBody();
  const { session } = useFocus();
  return (
    <Frame label="Timer" className="widget">
      <WidgetHead title="Focus" surface="widget-timer" target="P04" />
      {session ? (
        <FocusControls compact />
      ) : (
        <div className="row">
          {[25, 50].map((m) => (
            <button
              key={m}
              className="btn small"
              onClick={() => op("focus.start", { minutes: m }).catch(() => {})}
            >
              <Play aria-hidden /> {m} min
            </button>
          ))}
        </div>
      )}
    </Frame>
  );
}

export function NextWidget() {
  useTransparentBody();
  const next = useQuery<{ candidates: { task: Task; reason: string }[] }>("plan.next", null, [
    "task.changed",
    "plan.changed",
    "focus.changed",
  ]).data;
  const { session } = useFocus();
  const top = next?.candidates[0];
  return (
    <Frame label="Next task" className="widget">
      <WidgetHead title="Next" surface="widget-next" target="P01" />
      {top ? (
        <div className="row" style={{ alignItems: "flex-start" }}>
          <button
            className="check"
            role="checkbox"
            aria-checked={false}
            aria-label={`Complete ${top.task.title}`}
            onClick={() => op("task.complete", { id: top.task.id })}
          >
            <Check aria-hidden style={{ opacity: 0 }} />
          </button>
          <div className="grow">
            <div className="widget-main truncate">{top.task.title}</div>
            <div className="hint truncate">{top.reason}</div>
          </div>
          {!session && (
            <button
              className="surface-icon"
              aria-label="Focus on it"
              title="Start a focus session on it"
              onClick={() =>
                op("focus.start", { minutes: top.task.estimate_minutes ?? 25, task_id: top.task.id }).catch(
                  () => {},
                )
              }
            >
              <Play aria-hidden />
            </button>
          )}
        </div>
      ) : (
        <div className="hint">Nothing planned or due.</div>
      )}
    </Frame>
  );
}
