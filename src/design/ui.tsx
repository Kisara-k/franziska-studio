// Shared components. Both workspaces and every surface build from these.
import { AlertTriangle, CheckCircle2, Info, XCircle } from "lucide-react";
import { type ReactNode, useEffect, useId, useRef, useSyncExternalStore } from "react";
import { hotkeyFromEvent } from "./hotkey";

const narrow = window.matchMedia("(max-width: 860px)");
const onNarrow = (changed: () => void) => {
  narrow.addEventListener("change", changed);
  return () => narrow.removeEventListener("change", changed);
};

/** Whether the navigation shows only icons (app.css, the same width), so their names need a tooltip. */
export function useIconsOnly(): boolean {
  return useSyncExternalStore(onNarrow, () => narrow.matches);
}

export function Toggle(props: {
  checked: boolean;
  onChange: (next: boolean) => void;
  label: string;
  disabled?: boolean;
}) {
  return (
    <input
      type="checkbox"
      role="switch"
      className="switch"
      checked={props.checked}
      aria-label={props.label}
      disabled={props.disabled}
      onChange={(e) => props.onChange(e.target.checked)}
    />
  );
}

export function Setting(props: { title: string; hint?: ReactNode; children: ReactNode; id?: string }) {
  return (
    <div className="setting" id={props.id}>
      <div className="label">
        <div>{props.title}</div>
        {props.hint && <div className="hint">{props.hint}</div>}
      </div>
      <div className="control">{props.children}</div>
    </div>
  );
}

export function Field(props: { label: string; hint?: ReactNode; children: (id: string) => ReactNode }) {
  const id = useId();
  return (
    <div className="field">
      <label htmlFor={id}>{props.label}</label>
      {props.children(id)}
      {props.hint && <div className="hint">{props.hint}</div>}
    </div>
  );
}

const noticeIcons = { info: Info, ok: CheckCircle2, warning: AlertTriangle, danger: XCircle };

export function Notice(props: {
  tone?: "info" | "ok" | "warning" | "danger";
  children: ReactNode;
  action?: ReactNode;
}) {
  const tone = props.tone ?? "info";
  const Icon = noticeIcons[tone];
  return (
    <div className={`notice ${tone === "info" ? "" : tone}`} role={tone === "danger" ? "alert" : "status"}>
      <Icon aria-hidden />
      <div className="grow selectable">{props.children}</div>
      {props.action}
    </div>
  );
}

export function Empty(props: { icon?: ReactNode; title: string; children?: ReactNode }) {
  return (
    <div className="empty">
      {props.icon}
      <div className="title">{props.title}</div>
      {props.children && <div>{props.children}</div>}
    </div>
  );
}

const FOCUSABLE = "input, textarea, select, button, a[href], [tabindex]:not([tabindex='-1'])";

/**
 * A modal dialog: focus moves in and stays in, Escape closes, Enter in a one-line field
 * presses the primary action, and focus returns to the opener.
 */
export function Dialog(props: {
  title: string;
  onClose: () => void;
  children: ReactNode;
  actions: ReactNode;
}) {
  const ref = useRef<HTMLDivElement>(null);
  const titleId = useId();
  useEffect(() => {
    const opener = document.activeElement as HTMLElement | null;
    const first = ref.current?.querySelector<HTMLElement>("input, textarea, select, button");
    first?.focus();
    return () => opener?.focus();
  }, []);
  return (
    <div
      className="dialog-backdrop"
      onMouseDown={(e) => e.target === e.currentTarget && props.onClose()}
      onKeyDown={(e) => {
        if (e.key === "Escape") {
          e.stopPropagation();
          // An open list or calendar closes first.
          if (ref.current?.querySelector(":popover-open")) return;
          props.onClose();
          return;
        }
        const target = e.target as HTMLElement;
        if (e.key === "Tab") {
          // Focus cycles inside the dialog instead of reaching the page behind it.
          const items = [...(ref.current?.querySelectorAll<HTMLElement>(FOCUSABLE) ?? [])].filter(
            (el) => !(el as HTMLButtonElement).disabled && el.offsetParent !== null,
          );
          const edge = e.shiftKey ? items[0] : items[items.length - 1];
          if (items.length > 0 && (target === edge || !ref.current?.contains(target))) {
            e.preventDefault();
            (e.shiftKey ? items[items.length - 1] : items[0]).focus();
          }
          return;
        }
        const oneLine =
          target instanceof HTMLInputElement && !["checkbox", "radio", "range"].includes(target.type);
        if (e.key === "Enter" && oneLine && !e.nativeEvent.isComposing && !e.defaultPrevented) {
          e.preventDefault();
          // After this event, because a time field saves what was typed on the same key press. A
          // disabled button ignores the click.
          window.setTimeout(() =>
            ref.current?.querySelector<HTMLButtonElement>(".actions .btn.primary")?.click(),
          );
        }
      }}
    >
      <div className="dialog" role="dialog" aria-modal="true" aria-labelledby={titleId} ref={ref}>
        <h2 id={titleId}>{props.title}</h2>
        <div className="col">{props.children}</div>
        <div className="actions">{props.actions}</div>
      </div>
    </div>
  );
}

/** Confirmation of a consequential action: names the operation and what cannot be undone. */
export function Confirm(props: {
  title: string;
  children: ReactNode;
  confirmLabel: string;
  danger?: boolean;
  onConfirm: () => void;
  onClose: () => void;
}) {
  return (
    <Dialog
      title={props.title}
      onClose={props.onClose}
      actions={
        <>
          <button className="btn" onClick={props.onClose}>
            Cancel
          </button>
          <button className={`btn ${props.danger ? "danger" : "primary"}`} onClick={props.onConfirm}>
            {props.confirmLabel}
          </button>
        </>
      }
    >
      <div className="secondary">{props.children}</div>
    </Dialog>
  );
}

/**
 * A field for a global key combination: pressing the combination enters it, so its
 * spelling cannot be wrong. Backspace or Delete clears it; typing still works.
 */
export function HotkeyInput(props: {
  value: string;
  onChange: (next: string) => void;
  id?: string;
  label?: string;
  width?: number;
}) {
  return (
    <input
      id={props.id}
      className="input"
      aria-label={props.label}
      placeholder="Press the keys"
      style={props.width ? { width: props.width } : undefined}
      value={props.value}
      onChange={(e) => props.onChange(e.target.value)}
      onKeyDown={(e) => {
        if (e.key === "Tab" || e.key === "Escape" || e.key === "Enter") return;
        const plain = !e.ctrlKey && !e.altKey && !e.metaKey;
        if (plain && (e.key === "Backspace" || e.key === "Delete")) {
          e.preventDefault();
          props.onChange("");
          return;
        }
        const combo = hotkeyFromEvent(e.nativeEvent);
        if (combo) {
          e.preventDefault();
          props.onChange(combo);
        }
      }}
    />
  );
}

export function formatTime(iso: string): string {
  const d = new Date(iso);
  const today = new Date();
  const sameDay = d.toDateString() === today.toDateString();
  const time = d.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  if (sameDay) return time;
  return `${d.toLocaleDateString([], { month: "short", day: "numeric" })}, ${time}`;
}
