// Which modules are on, and what each one shows. The core owns the switches and refuses
// changes to a module that is off; this file decides only what the interface offers.
import { op, useQuery } from "./api";

export interface ModuleInfo {
  key: string;
  name: string;
  summary: string;
  needs: string[];
  enabled: boolean;
}

export type Enabled = Record<string, boolean>;

/** A destination is shown while at least one of its modules is on. Others are always shown. */
export const DESTINATION_MODULES: Record<string, string[]> = {
  P01: ["tasks", "focus", "planner", "reminders", "habits", "wellbeing"],
  P04: ["planner"],
  P05: ["tasks"],
  P06: ["habits"],
  P07: ["journal", "wellbeing"],
  P08: ["goals"],
  P09: ["reviews"],
  P10: ["activity"],
  P11: ["memory"],
  P12: ["automations"],
};

/** What a module adds to the interface, named for the Modules page. */
export const MODULE_SHOWS: Record<string, string> = {
  memory: "Personal Memory, ongoing topics, remembering and recall in conversation",
  tasks: "Tasks, task lists on Today, the next-task widget",
  focus: "The focus timer on Today, the timer widget",
  reminders: "Reminders on Today and in the notifications panel",
  planner: "Planner, the day plan on Today",
  habits: "Habits, habits on Today, the habits widget",
  wellbeing: "Check-ins in Reflection and on Today",
  journal: "The journal in Reflection",
  goals: "Goals",
  reviews: "Reviews",
  activity: "Activity History",
  shortcuts: "Key combinations and the shortcut wheel",
  automations: "Automations, and what its rules do and report",
};

export function isOn(enabled: Enabled, key: string): boolean {
  return enabled[key] !== false;
}

export function destinationVisible(id: string, enabled: Enabled): boolean {
  const modules = DESTINATION_MODULES[id];
  return !modules || modules.some((key) => isOn(enabled, key));
}

/** The modules to turn on to bring a hidden destination back. */
export function modulesFor(id: string): string[] {
  return DESTINATION_MODULES[id] ?? [];
}

/** Where to go when the current destination has just been hidden: the character. */
export function landingDestination(id: string, enabled: Enabled): string {
  return destinationVisible(id, enabled) ? id : "P02";
}

export interface Preset {
  id: string;
  label: string;
  hint: string;
  /** Module keys that are on; every other module is off. `null` means all. */
  on: string[] | null;
}

export const PRESETS: Preset[] = [
  { id: "everything", label: "Everything", hint: "Every module on.", on: null },
  {
    id: "companion",
    label: "Companion",
    hint: "The character, conversation and memory only.",
    on: ["memory"],
  },
  {
    id: "productivity",
    label: "Productivity",
    hint: "Tasks, focus, reminders, planner and shortcuts.",
    on: ["tasks", "focus", "reminders", "planner", "shortcuts"],
  },
];

/** The switches a preset changes, turning modules on before turning others off. */
export function presetChanges(preset: Preset, modules: ModuleInfo[]): { module: string; enabled: boolean }[] {
  const wanted = (key: string) => preset.on === null || preset.on.includes(key);
  const changes = modules
    .filter((m) => m.enabled !== wanted(m.key))
    .map((m) => ({ module: m.key, enabled: wanted(m.key) }));
  return [...changes.filter((c) => c.enabled), ...changes.filter((c) => !c.enabled)];
}

export function activePreset(modules: ModuleInfo[]): string | null {
  return PRESETS.find((p) => presetChanges(p, modules).length === 0)?.id ?? null;
}

export function setModule(module: string, enabled: boolean) {
  return op<{ changed: string[] }>("modules.set", { module, enabled });
}

export function useModules(): { list: ModuleInfo[]; enabled: Enabled; loaded: boolean } {
  const list = useQuery<ModuleInfo[]>("modules.list", null, ["settings.changed"]).data;
  const enabled: Enabled = {};
  for (const m of list ?? []) enabled[m.key] = m.enabled;
  return { list: list ?? [], enabled, loaded: list !== undefined };
}

/** Whether one module is on. True until the switches are known, so nothing flickers away. */
export function useModule(key: string): boolean {
  return isOn(useModules().enabled, key);
}
