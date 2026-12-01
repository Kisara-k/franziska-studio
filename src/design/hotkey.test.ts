import { describe, expect, it } from "vitest";
import { hotkeyFromEvent, type KeyPress } from "./hotkey";

const press = (code: string, mods: Partial<KeyPress> = {}): KeyPress => ({
  code,
  ctrlKey: false,
  altKey: false,
  shiftKey: false,
  metaKey: false,
  ...mods,
});

describe("hotkeyFromEvent", () => {
  it("writes a combination the way the core reads it", () => {
    expect(hotkeyFromEvent(press("KeyF", { ctrlKey: true, altKey: true }))).toBe("Ctrl+Alt+F");
    expect(hotkeyFromEvent(press("Space", { ctrlKey: true, shiftKey: true }))).toBe("Ctrl+Shift+Space");
    expect(hotkeyFromEvent(press("Digit3", { altKey: true }))).toBe("Alt+3");
    expect(hotkeyFromEvent(press("ArrowUp", { metaKey: true }))).toBe("Super+Up");
  });

  it("accepts a function key on its own", () => {
    expect(hotkeyFromEvent(press("F9"))).toBe("F9");
  });

  it("gives nothing while only modifiers are held or the key cannot be assigned", () => {
    expect(hotkeyFromEvent(press("ControlLeft", { ctrlKey: true }))).toBeNull();
    expect(hotkeyFromEvent(press("Semicolon", { ctrlKey: true }))).toBeNull();
  });

  it("refuses a letter, digit or navigation key without a modifier", () => {
    expect(hotkeyFromEvent(press("KeyA"))).toBeNull();
    expect(hotkeyFromEvent(press("Digit1"))).toBeNull();
    expect(hotkeyFromEvent(press("Space"))).toBeNull();
    expect(hotkeyFromEvent(press("KeyA", { shiftKey: true }))).toBeNull();
  });
});
