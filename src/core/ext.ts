// Types and readers for the extensions' state. Every surface reads through these.
import { useEffect, useState } from "react";
import { useQuery } from "./api";

export interface Task {
  id: string;
  title: string;
  notes: string;
  status: "open" | "done";
  priority: number;
  due_date: string | null;
  planned_date: string | null;
  planned_time: string | null;
  estimate_minutes: number | null;
  project: string;
  goal_id: string | null;
  parent_id: string | null;
  created_at: string;
  completed_at: string | null;
}

export interface FocusSession {
  id: string;
  task_id: string | null;
  task_title: string | null;
  label: string;
  planned_ms: number;
  status: "running" | "paused" | "completed" | "stopped";
  started_at: string;
  ends_at: string | null;
  remaining_ms: number | null;
  focused_ms: number;
  finished_at: string | null;
}

export interface Reminder {
  id: string;
  text: string;
  due_at: string;
  status: "scheduled" | "due" | "dismissed" | "cancelled";
  link_kind: string | null;
  link_id: string | null;
  missed: boolean;
  fired_at: string | null;
}

export interface Notification {
  id: string;
  kind: string;
  title: string;
  body: string;
  link_kind: string | null;
  link_id: string | null;
  delivered: boolean;
  suppressed: string | null;
  created_at: string;
  read_at: string | null;
}

export function useTasks() {
  return useQuery<Task[]>("task.list", null, ["task.changed"]);
}

export function useReminders() {
  return useQuery<Reminder[]>("reminder.list", null, ["reminder.changed"]);
}

export function useNotifications() {
  return useQuery<Notification[]>("notification.list", null, ["notification.changed"]);
}

/**
 * The active focus session with its remaining time. The deadline comes from the core; the
 * display only counts toward it, so every surface shows the same value.
 */
export function useFocus(): { session: FocusSession | null; remainingMs: number } {
  const session = useQuery<FocusSession | null>("focus.current", null, ["focus.changed"]).data ?? null;
  const [, setTick] = useState(0);
  const running = session?.status === "running";
  useEffect(() => {
    if (!running) return;
    const timer = window.setInterval(() => setTick((n) => n + 1), 500);
    return () => window.clearInterval(timer);
  }, [running, session?.id]);
  let remainingMs = session?.remaining_ms ?? 0;
  if (running && session?.ends_at)
    remainingMs = Math.max(0, new Date(session.ends_at).getTime() - Date.now());
  return { session, remainingMs };
}

export function clock(ms: number): string {
  const total = Math.ceil(ms / 1000);
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  const pad = (n: number) => String(n).padStart(2, "0");
  return h > 0 ? `${h}:${pad(m)}:${pad(s)}` : `${pad(m)}:${pad(s)}`;
}

export function minutesText(ms: number): string {
  const minutes = Math.round(ms / 60000);
  if (minutes < 60) return `${minutes} min`;
  if (minutes % 60 === 0) return `${minutes / 60} h`;
  return `${Math.floor(minutes / 60)} h ${minutes % 60} min`;
}

export function todayDate(): string {
  const d = new Date();
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

export function addDays(date: string, days: number): string {
  const d = new Date(`${date}T12:00:00`);
  d.setDate(d.getDate() + days);
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

export function dayLabel(date: string): string {
  const today = todayDate();
  if (date === today) return "Today";
  if (date === addDays(today, 1)) return "Tomorrow";
  if (date === addDays(today, -1)) return "Yesterday";
  return new Date(`${date}T12:00:00`).toLocaleDateString([], {
    weekday: "short",
    month: "short",
    day: "numeric",
  });
}

/** Local date-time value for an input of type datetime-local, `minutes` from now. */
export function localDateTime(minutesFromNow: number): string {
  const d = new Date(Date.now() + minutesFromNow * 60000);
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}T${pad(d.getHours())}:${pad(d.getMinutes())}`;
}
