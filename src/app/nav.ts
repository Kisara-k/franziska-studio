// Navigation state of one window. The primary window holds the main workspace: its current
// destination and the view state of each destination. The configuration window holds the
// configuration workspace: its section and the setting to bring into view. A request for the
// other workspace goes through the core, which shows that window; its own store then moves.
import { useSyncExternalStore } from "react";

export type WindowRole = "main" | "config";

export interface NavState {
  /** Current main-workspace destination, such as "P03". */
  destination: string;
  /** Current configuration section, such as "C05". */
  section: string;
  /** A setting inside the section to bring into view, when a link named one. */
  anchor: string | null;
  /** View state per destination: open item, selection, drafts, subview. */
  views: Record<string, Record<string, unknown>>;
}

/** The payload of `shell.open`: which workspace, which place in it, which item or setting. */
export interface OpenRequest {
  workspace?: string | null;
  target?: string | null;
  item?: string | null;
}

export const DEFAULT_DESTINATION = "P01";
export const DEFAULT_SECTION = "C01";

export function initialState(): NavState {
  return {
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
  return { ...state, destination: target, anchor: null, views };
}

/** Go to a configuration section. Without one it stays on the section last used (General at first). */
export function openConfig(state: NavState, section?: string | null, anchor?: string | null): NavState {
  return { ...state, section: section ?? state.section, anchor: anchor ?? null };
}

export function patchView(state: NavState, destination: string, patch: Record<string, unknown>): NavState {
  return { ...state, views: { ...state.views, [destination]: { ...state.views[destination], ...patch } } };
}

/** Which workspace a request is for: configuration when named so or when the target is a section. */
export function requestRole(request: OpenRequest): WindowRole {
  return request.workspace === "config" || request.target?.startsWith("C") ? "config" : "main";
}

/** Applies a request for this window's own workspace; a request for the other one changes nothing. */
export function applyRequest(state: NavState, role: WindowRole, request: OpenRequest): NavState {
  if (requestRole(request) !== role) return state;
  return role === "config"
    ? openConfig(state, request.target ?? null, request.item ?? null)
    : openMain(state, request.target ?? undefined, request.item ?? undefined);
}

// ---- store ----
let state = initialState();
let role: WindowRole = "main";
let forward: (request: OpenRequest) => void = () => {};
const listeners = new Set<() => void>();

function set(next: NavState) {
  state = next;
  listeners.forEach((l) => l());
}

/** Names this window's workspace and how a request for the other workspace leaves it. */
export function bindWindow(windowRole: WindowRole, send: (request: OpenRequest) => void) {
  role = windowRole;
  forward = send;
}

export const nav = {
  get: () => state,
  role: () => role,
  subscribe(listener: () => void) {
    listeners.add(listener);
    return () => listeners.delete(listener);
  },
  /** Opens a request here when it is for this window's workspace, otherwise in the other window. */
  open(request: OpenRequest) {
    if (requestRole(request) === role) set(applyRequest(state, role, request));
    else
      forward({
        workspace: requestRole(request),
        target: request.target ?? null,
        item: request.item ?? null,
      });
  },
  openMain(destination?: string, item?: string | null) {
    if (role === "main") set(openMain(state, destination, item));
    else forward({ workspace: "main", target: destination ?? null, item: item ?? null });
  },
  openConfig(section?: string | null, anchor?: string | null) {
    if (role === "config") set(openConfig(state, section, anchor));
    else forward({ workspace: "config", target: section ?? null, item: anchor ?? null });
  },
  patchView: (destination: string, patch: Record<string, unknown>) =>
    set(patchView(state, destination, patch)),
  /** Handles the `shell.open` event from the core (tray, character, shortcuts, the other window). */
  handleOpen(request: OpenRequest) {
    set(applyRequest(state, role, request));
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
