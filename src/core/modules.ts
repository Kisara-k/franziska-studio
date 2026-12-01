// Which optional modules are on, and what each one shows. The core owns the switches;
// this file decides only what the interface offers. Everything not listed here is always on.
import { op, useQuery } from "./api";

export interface ModuleInfo {
  key: string;
  name: string;
  summary: string;
  /** The module this one is a part of; it is on only while that one is on too. */
  parent: string | null;
  /** On, counting its parent. */
  enabled: boolean;
  /** Its own switch, whatever its parent says. */
  own: boolean;
}

export type Enabled = Record<string, boolean>;

/** A destination listed here is shown only while its module is on. Others are always shown. */
export const DESTINATION_MODULES: Record<string, string> = {
  P06: "personal",
  P07: "personal",
  P08: "personal",
  P09: "personal",
  P10: "activity",
};

/** What a module adds to the interface, named for the Modules page. */
export const MODULE_SHOWS: Record<string, string> = {
  personal: "Habits, Reflection (the journal), Goals and Reviews, habits on Today, the habits widget",
  wellbeing: "Check-ins and what helped in Reflection, the check-in on Today, wellbeing in reviews",
  activity: "Activity History, break and resume suggestions from activity",
};

/** True for any key the core does not list as a module: those parts are always on. */
export function isOn(enabled: Enabled, key: string): boolean {
  return enabled[key] !== false;
}

export function destinationVisible(id: string, enabled: Enabled): boolean {
  const module = DESTINATION_MODULES[id];
  return !module || isOn(enabled, module);
}

/** The module to turn on to bring a hidden destination back. */
export function moduleFor(id: string): string | undefined {
  return DESTINATION_MODULES[id];
}

/** Where to go when the current destination has just been hidden: the character. */
export function landingDestination(id: string, enabled: Enabled): string {
  return destinationVisible(id, enabled) ? id : "P02";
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
