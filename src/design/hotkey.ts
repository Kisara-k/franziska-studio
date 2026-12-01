// Turning a key press into the spelling of a global key combination, as the core's
// parser reads it (global-hotkey 0.8: "Ctrl+Alt+F", "Ctrl+Shift+Space", "F9").

const NAMED_KEYS: Record<string, string> = {
  Space: "Space",
  ArrowUp: "Up",
  ArrowDown: "Down",
  ArrowLeft: "Left",
  ArrowRight: "Right",
  Home: "Home",
  End: "End",
  PageUp: "PageUp",
  PageDown: "PageDown",
  Insert: "Insert",
};

export interface KeyPress {
  code: string;
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  metaKey: boolean;
}

/**
 * The combination a key press stands for, or null while only modifiers are held, for a
 * key that cannot be assigned, and for a letter, digit or navigation key without Ctrl,
 * Alt or the Windows key: that would take the key away from every application.
 */
export function hotkeyFromEvent(e: KeyPress): string | null {
  const key = /^Key[A-Z]$/.test(e.code)
    ? e.code.slice(3)
    : /^Digit\d$/.test(e.code)
      ? e.code.slice(5)
      : /^F\d{1,2}$/.test(e.code)
        ? e.code
        : NAMED_KEYS[e.code];
  if (!key) return null;
  const mods = [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Super"].filter(
    Boolean,
  );
  // Shift alone is ordinary typing, so it does not count as a modifier here.
  if (!e.ctrlKey && !e.altKey && !e.metaKey && !/^F\d/.test(key)) return null;
  return [...mods, key].join("+");
}
