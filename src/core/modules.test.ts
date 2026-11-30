import { describe, expect, it } from "vitest";
import {
  activePreset,
  destinationVisible,
  landingDestination,
  presetChanges,
  PRESETS,
  type ModuleInfo,
} from "./modules";

const KEYS = [
  "memory",
  "tasks",
  "focus",
  "reminders",
  "planner",
  "habits",
  "wellbeing",
  "journal",
  "goals",
  "reviews",
  "activity",
  "shortcuts",
];

function modules(off: string[] = []): ModuleInfo[] {
  return KEYS.map((key) => ({ key, name: key, summary: "", needs: [], enabled: !off.includes(key) }));
}

describe("modules and what they show", () => {
  it("hides a destination only when every module it shows is off", () => {
    expect(destinationVisible("P05", { tasks: false })).toBe(false);
    expect(destinationVisible("P07", { journal: false })).toBe(true);
    expect(destinationVisible("P07", { journal: false, wellbeing: false })).toBe(false);
    expect(destinationVisible("P03", { memory: false, tasks: false })).toBe(true);
  });

  it("keeps Today while anything it shows is on", () => {
    const off = { tasks: false, focus: false, planner: false, reminders: false, habits: false };
    expect(destinationVisible("P01", off)).toBe(true);
    expect(destinationVisible("P01", { ...off, wellbeing: false })).toBe(false);
  });

  it("lands on the character when the current destination is hidden", () => {
    expect(landingDestination("P05", { tasks: false })).toBe("P02");
    expect(landingDestination("P05", {})).toBe("P05");
  });

  it("a preset turns modules on before it turns others off", () => {
    const companion = PRESETS.find((p) => p.id === "companion")!;
    const changes = presetChanges(companion, modules(["memory"]));
    expect(changes[0]).toEqual({ module: "memory", enabled: true });
    expect(changes.slice(1).every((c) => !c.enabled)).toBe(true);
    expect(changes).toHaveLength(KEYS.length);
  });

  it("names the preset the switches match, or none", () => {
    expect(activePreset(modules())).toBe("everything");
    expect(activePreset(modules(KEYS.filter((k) => k !== "memory")))).toBe("companion");
    expect(activePreset(modules(["goals"]))).toBeNull();
  });
});
