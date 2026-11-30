// Navigation state of the primary window: which workspace is shown, where each workspace is,
// and the view state of each main destination, so that returning from configuration
// restores exactly what was left.
import { useSyncExternalStore } from "react";

export type Workspace = "main" | "config";

export interface NavState {
  workspace: Workspace;
  /** Current main-workspace destination, such as "P03". */
  destination: string;
  /** Current configuration section, such as "C05". */
  section: string;
  /** A setting inside the section to bring into view, when a link named one. */
  anchor: string | null;
  /** View state per destination: open item, selection, drafts, subview. */
  views: Record<string, Record<string, unknown>>;
}

export const DEFAULT_DESTINATION = "P02";
export const DEFAULT_SECTION = "C01";

export function initialState(): NavState {
  return {
    workspace: "main",
    destination: DEFAULT_DESTINATION,
    section: DEFAULT_SECTION,
    anchor: null,
    views: {},
  };
}

/** Go to a main destination, optionally opening an item in it. Other view state is kept. */
export function openMain(state: NavState, destination?: string, item?: string | null): NavState {
  const target = destination ?? state.destination;
  const views =
    item === undefined ? state.views : { ...state.views, [target]: { ...state.views[target], item } };
  return { ...state, workspace: "main", destination: target, anchor: null, views };
}

/**
 * Enter configuration. Without a section it opens the one last used (General at first);
 * the main workspace's destination and view state are untouched.
 */
export function openConfig(state: NavState, section?: string | null, anchor?: string | null): NavState {
  return { ...state, workspace: "config", section: section ?? state.section, anchor: anchor ?? null };
}

/** Return from configuration to the main workspace as it was left. */
export function returnToMain(state: NavState): NavState {
  return { ...state, workspace: "main", anchor: null };
}

export function patchView(state: NavState, destination: string, patch: Record<string, unknown>): NavState {
  return { ...state, views: { ...state.views, [destination]: { ...state.views[destination], ...patch } } };
}

// ---- store ----
let state = initialState();
const listeners = new Set<() => void>();

function set(next: NavState) {
  state = next;
  listeners.forEach((l) => l());
}

export const nav = {
  get: () => state,
  subscribe(listener: () => void) {
    listeners.add(listener);
    return () => listeners.delete(listener);
  },
  openMain: (destination?: string, item?: string | null) => set(openMain(state, destination, item)),
  openConfig: (section?: string | null, anchor?: string | null) => set(openConfig(state, section, anchor)),
  returnToMain: () => set(returnToMain(state)),
  patchView: (destination: string, patch: Record<string, unknown>) =>
    set(patchView(state, destination, patch)),
  /** Handles the `shell.open` event from the core (tray, character, shortcuts). */
  handleOpen(payload: { workspace?: string | null; target?: string | null; item?: string | null }) {
    if (payload.workspace === "config" || payload.target?.startsWith("C")) {
      set(openConfig(state, payload.target ?? null, payload.item ?? null));
    } else {
      set(openMain(state, payload.target ?? undefined, payload.item ?? undefined));
    }
  },
};

export function useNav(): NavState {
  return useSyncExternalStore(nav.subscribe, nav.get);
}

/** View state of one destination with a setter; survives leaving and returning. */
export function useView<T extends Record<string, unknown>>(
  destination: string,
  defaults: T,
): [T, (patch: Partial<T>) => void] {
  const current = useNav().views[destination] as Partial<T> | undefined;
  return [{ ...defaults, ...current }, (patch) => nav.patchView(destination, patch)];
}
