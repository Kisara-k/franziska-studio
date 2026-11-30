// The only bridge to the core: named operations in, state-change events out.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";

export interface OpError {
  code: string;
  message: string;
}

export function isOpError(e: unknown): e is OpError {
  return typeof e === "object" && e !== null && "code" in e && "message" in e;
}

export function errorText(e: unknown): string {
  if (isOpError(e)) return e.message;
  if (e instanceof Error) return e.message;
  return String(e);
}

/** Runs one named operation in the core. Rejects with an OpError. */
export function op<T = unknown>(name: string, input?: unknown): Promise<T> {
  return invoke<T>("op", { name, input: input ?? null });
}

type Handler = (payload: any, topic: string) => void;
const handlers = new Map<string, Set<Handler>>();
let listening = false;

function ensureListening() {
  if (listening) return;
  listening = true;
  void listen<{ topic: string; payload: unknown }>("core", (event) => {
    const { topic, payload } = event.payload;
    handlers.get(topic)?.forEach((h) => h(payload, topic));
    handlers.get("*")?.forEach((h) => h(payload, topic));
  });
}

/** Subscribes to a core event topic. Returns the unsubscribe function. */
export function onEvent(topic: string, handler: Handler): () => void {
  ensureListening();
  let set = handlers.get(topic);
  if (!set) handlers.set(topic, (set = new Set()));
  set.add(handler);
  return () => set.delete(handler);
}

export function useEvent(topics: string | string[], handler: Handler) {
  const ref = useRef(handler);
  ref.current = handler;
  const key = Array.isArray(topics) ? topics.join("|") : topics;
  useEffect(() => {
    const offs = key.split("|").map((t) => onEvent(t, (p, topic) => ref.current(p, topic)));
    return () => offs.forEach((off) => off());
  }, [key]);
}

export interface Query<T> {
  data: T | undefined;
  error: string | undefined;
  loading: boolean;
  reload: () => void;
}

/**
 * Reads authoritative state through a query operation and re-reads it whenever one of the
 * given event topics fires. Views hold no copy of their own.
 */
export function useQuery<T>(name: string | null, input: unknown, topics: string[]): Query<T> {
  const [state, setState] = useState<{ data?: T; error?: string; loading: boolean }>({ loading: true });
  const inputKey = JSON.stringify(input ?? null);
  const seq = useRef(0);
  const reload = useCallback(() => {
    if (!name) {
      setState({ loading: false });
      return;
    }
    const mine = ++seq.current;
    op<T>(name, JSON.parse(inputKey))
      .then((data) => mine === seq.current && setState({ data, loading: false }))
      .catch((e) => mine === seq.current && setState({ error: errorText(e), loading: false }));
  }, [name, inputKey]);
  useEffect(reload, [reload]);
  useEvent(topics, reload);
  return { data: state.data, error: state.error, loading: state.loading, reload };
}
