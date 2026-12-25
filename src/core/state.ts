// Typed readers of core state shared by several surfaces.
import { useCallback } from "react";
import { op, useQuery } from "./api";

export interface Presentation {
  mode: "idle" | "listening" | "thinking" | "speaking";
  expression: "neutral" | "happy" | "sad" | "surprised" | "angry" | "relaxed";
}

export interface CharacterPack {
  id: string;
  name: string;
  kind: "builtin" | "images" | "model";
  images?: Record<string, string>;
  model?: string | null;
  animations?: Record<string, string>;
  license?: string | null;
}

export interface CharacterSample {
  id: string;
  name: string;
  license: string;
  credit: string;
  size_mb: number;
  installed: boolean;
}

export interface CharacterState {
  visible: boolean;
  scale: number;
  framing: "upper" | "full";
  follow_cursor: boolean;
  fps: number;
  /** The orb: beside the character, in its place, or not shown. */
  orb: "off" | "with" | "only";
  orb_intensity: number;
  /** How the orb moves: as the system asks, or always lively, gentle or still. */
  orb_motion: "system" | "lively" | "gentle" | "still";
  pack: CharacterPack;
  selected: string;
  problem: string | null;
  folder: string;
}

export interface Persona {
  name: string;
  style: string;
  custom_style: string;
  support: string;
  initiative: string;
  plain: boolean;
}

export interface Message {
  id: string;
  thread_id: string;
  role: "user" | "assistant" | "tool";
  content: string;
  status: "complete" | "streaming" | "pending" | "cancelled" | "failed";
  meta: Record<string, any> | null;
  created_at: string;
}

export interface ThreadSummary {
  id: string;
  title: string;
  created_at: string;
  updated_at: string;
  preview: string | null;
  /** A private chat never updates memory and is never found from other chats. */
  mode: "normal" | "private";
  /** Normal chats: whether the chat updates long-term memory. */
  memory_writes: boolean;
  /** Private chats: whether the chat may read memory and other chats. */
  use_memory: boolean;
}

export interface Thread extends ThreadSummary {
  messages: Message[];
}

export interface ActiveTurn {
  thread_id: string;
  message_id: string;
  text: string;
}

export interface ProviderStatus {
  configured: boolean;
  reason: string;
  model: string;
}

const IDLE: Presentation = { mode: "idle", expression: "neutral" };

export function usePresentation(): Presentation {
  return useQuery<Presentation>("presentation.get", null, ["presentation.changed"]).data ?? IDLE;
}

export function useCharacter() {
  return useQuery<CharacterState>("character.state", null, ["character.changed"]);
}

/** One setting with a function that changes fields of it. Changes apply at once. */
export function useSetting<T extends object>(
  key: string,
): [T | undefined, (patch: Partial<T>) => Promise<unknown>] {
  const q = useQuery<T>("settings.get", { key }, ["settings.changed"]);
  const set = useCallback((patch: Partial<T>) => op("settings.set", { key, value: patch }), [key]);
  return [q.data, set];
}

export function useProviderStatus() {
  return useQuery<ProviderStatus>("provider.status", null, ["provider.changed", "settings.changed"]);
}

export function useActiveTurns() {
  return useQuery<ActiveTurn[]>("agent.status", null, ["conversation.changed", "agent.finished"]);
}

export interface VoiceStatus {
  stt_installed: boolean;
  tts_installed: boolean;
  installing: boolean;
  listening: boolean;
  speaking: boolean;
  input_device: string | null;
  output_device: string | null;
  voices: string[];
  error: string | null;
  models_dir: string;
  download_size_mb: number;
}

export interface VoiceSetting {
  input_enabled: boolean;
  output_enabled: boolean;
  speak: "always" | "voice" | "never";
  voice: number;
  speed: number;
  auto_stop: boolean;
}

export function useVoiceStatus() {
  return useQuery<VoiceStatus>("voice.status", null, ["voice.changed", "voice.error", "settings.changed"]);
}

export interface Job {
  id: string;
  kind: string;
  title: string;
  status: "pending" | "running" | "completed" | "failed" | "partial" | "cancelled";
  progress: number | null;
  detail: string;
  started_at: string;
  finished_at: string | null;
  origin: string | null;
}

export function useJobs() {
  return useQuery<Job[]>("job.list", null, ["job.changed"]);
}

/** Background learning from conversations (path 2 of memory) and the search model. */
export interface LearningStatus {
  enabled: boolean;
  running: boolean;
  stopped: boolean;
  failures: number;
  last_run_at: string | null;
  last_result: string | null;
  waiting: number;
  /** Typed journal entries not read yet, or changed since; 0 while Personal is off. */
  waiting_entries: number;
  /** The profile was dropped or cleared, and something is remembered to write it again from. */
  waiting_profile: boolean;
  idle_minutes: number;
  search_model: {
    installed: boolean;
    installing: boolean;
    name: string;
    download_mb: number;
    indexed: number;
  };
}

export function useLearningStatus() {
  return useQuery<LearningStatus>("memory.learning_status", null, [
    "memory.learning",
    "memory.changed",
    "settings.changed",
    "job.changed",
    "conversation.changed",
    "journal.changed",
  ]);
}
