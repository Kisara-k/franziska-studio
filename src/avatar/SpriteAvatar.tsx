// A 2D character drawn from a sheet of frames. Which frame is shown is decided by the
// director (sprite/director); this file loads the sheet, feeds the director what happens
// (the state, the pointer, the voice, being carried) and draws the frame it picks. It also
// answers where the figure is, so the desktop window can pass clicks beside it through and
// stand it on the edge of another window.
import { useEffect, useRef } from "react";
import { onEvent } from "../core/api";
import type { Presentation } from "./Avatar";
import type { Gesture } from "./gestures";
import { createDirector, type SpriteFrame, type SpriteSet } from "./sprite/director";

export interface SpriteOptions {
  /** Whether the character turns toward the pointer. Defaults to true. */
  followCursor?: boolean;
  /** Poll the pointer across the whole screen (desktop character only). */
  globalCursor?: () => Promise<{ x: number; y: number } | null>;
  /** Receives a test for whether a point of the window (CSS pixels) is on the figure. */
  hitTest?: (test: ((clientX: number, clientY: number) => boolean) | null) => void;
  /** Asked every frame whether the character is being carried, and how fast (pixels per second). */
  carried?: () => { held: boolean; vx: number };
  /**
   * Receives a function telling where the character stands: the heights of its soles and of
   * the top of its head, as fractions of the window's height from the top.
   */
  seat?: (where: (() => { seat: number; head: number } | null) | null) => void;
}

interface Props {
  set: SpriteSet & { sheet: string };
  presentation: Presentation;
  options?: SpriteOptions;
  /** Receives a function that plays a one-off gesture. */
  gestures?: (play: (g: Gesture) => void) => void;
}

/** Frames of the sheet are small; the director is asked this often, which is plenty for them. */
const RATE = 30;
/** A point this close to the drawing (sheet pixels) still counts as on the figure. */
const HIT_REACH = 5;

export default function SpriteAvatar(props: Props) {
  const host = useRef<HTMLCanvasElement>(null);
  const live = useRef(props);
  live.current = props;

  useEffect(() => {
    const canvas = host.current!;
    const set = live.current.set;
    const [cw, ch] = set.cell;
    const director = createDirector(set);
    const image = new Image();
    let alpha: Uint8Array | null = null;
    let sheetWidth = 0;
    let disposed = false;
    let shown: SpriteFrame | null = null;
    let dirty = true;
    // Where the visible part of a frame lands on the canvas, in CSS pixels.
    const place = { x: 0, y: 0, scale: 1 };

    image.onload = () => {
      if (disposed) return;
      // The sheet's transparency, kept for telling the figure from the air around it.
      const probe = document.createElement("canvas");
      probe.width = image.naturalWidth;
      probe.height = image.naturalHeight;
      const context = probe.getContext("2d", { willReadFrequently: true });
      if (context) {
        context.drawImage(image, 0, 0);
        const pixels = context.getImageData(0, 0, probe.width, probe.height).data;
        const map = new Uint8Array(probe.width * probe.height);
        for (let i = 0; i < map.length; i++) map[i] = pixels[i * 4 + 3];
        alpha = map;
        sheetWidth = probe.width;
      }
      dirty = true;
      director.play("wave");
    };
    image.src = set.sheet;

    const play = (gesture: Gesture) => director.play(gesture);
    live.current.gestures?.(play);

    const layout = () => {
      const w = canvas.clientWidth;
      const h = canvas.clientHeight;
      if (!w || !h) return false;
      const ratio = Math.min(window.devicePixelRatio || 1, 3);
      if (canvas.width !== Math.round(w * ratio) || canvas.height !== Math.round(h * ratio)) {
        canvas.width = Math.round(w * ratio);
        canvas.height = Math.round(h * ratio);
        dirty = true;
      }
      // As large as fits, centred, standing on the bottom edge.
      place.scale = Math.min(w / set.view.w, h / set.view.h);
      place.x = (w - set.view.w * place.scale) / 2;
      place.y = h - set.view.h * place.scale;
      return true;
    };
    const observer = new ResizeObserver(() => (dirty = true));
    observer.observe(canvas);

    const draw = (frame: SpriteFrame) => {
      const context = canvas.getContext("2d");
      if (!context || !image.complete || !image.naturalWidth) return;
      const ratio = canvas.width / canvas.clientWidth;
      context.setTransform(ratio, 0, 0, ratio, 0, 0);
      context.clearRect(0, 0, canvas.clientWidth, canvas.clientHeight);
      context.imageSmoothingEnabled = true;
      context.imageSmoothingQuality = "high";
      context.drawImage(
        image,
        frame.col * cw + set.view.x,
        frame.row * ch + set.view.y,
        set.view.w,
        set.view.h,
        place.x,
        place.y - frame.lift * place.scale,
        set.view.w * place.scale,
        set.view.h * place.scale,
      );
    };

    // Whether a point of the window is on the figure as it is drawn right now.
    const hit = (clientX: number, clientY: number): boolean => {
      if (!alpha || !shown) return true;
      const rect = canvas.getBoundingClientRect();
      const u = Math.round((clientX - rect.left - place.x) / place.scale + set.view.x);
      const v = Math.round((clientY - rect.top - place.y) / place.scale + set.view.y + shown.lift);
      for (let dy = -HIT_REACH; dy <= HIT_REACH; dy += HIT_REACH) {
        for (let dx = -HIT_REACH; dx <= HIT_REACH; dx += HIT_REACH) {
          const [x, y] = [u + dx, v + dy];
          if (x < 0 || y < 0 || x >= cw || y >= ch) continue;
          if (alpha[(shown.row * ch + y) * sheetWidth + shown.col * cw + x] > 40) return true;
        }
      }
      return false;
    };
    live.current.options?.hitTest?.(hit);
    live.current.options?.seat?.(() => {
      const rect = canvas.getBoundingClientRect();
      if (!rect.height) return null;
      const at = (y: number) => (rect.top + place.y + (y - set.view.y) * place.scale) / window.innerHeight;
      return { seat: at(set.feet), head: at(set.head) };
    });

    // ---- what the director is told ----
    const pointer = { x: 0, y: 0, active: false, at: 0 };
    let voice = 0;
    let voiceAt = 0;
    // Development only: a state or a carry set from a script instead of the application.
    const forced: { presentation?: Partial<Presentation>; carried?: { held: boolean; vx: number } } = {};
    if (import.meta.env.DEV)
      (window as unknown as Record<string, unknown>).__avatar = {
        play,
        set: (presentation: Partial<Presentation> | null) =>
          (forced.presentation = presentation ?? undefined),
        carry: (carried: { held: boolean; vx: number } | null) => (forced.carried = carried ?? undefined),
        /** What is drawn right now, and how many frames have been drawn. */
        state: () => (shown ? { ...shown, lift: Math.round(shown.lift * 100) / 100, drawn } : null),
        hit,
      };
    let drawn = 0;

    const onMove = (e: PointerEvent) => {
      const rect = canvas.getBoundingClientRect();
      if (!rect.width) return;
      // Measured from the face, a third of the way down the figure.
      const face = rect.top + place.y + (set.head + (set.feet - set.head) * 0.3 - set.view.y) * place.scale;
      pointer.x = Math.max(-3, Math.min(3, ((e.clientX - rect.left) / rect.width) * 2 - 1));
      pointer.y = Math.max(-3, Math.min(3, (-(e.clientY - face) / rect.height) * 2));
      pointer.active = true;
      pointer.at = performance.now();
    };
    const onLeave = () => (pointer.active = false);
    let cursorTimer: number | undefined;
    if (live.current.options?.globalCursor) {
      cursorTimer = window.setInterval(async () => {
        if (document.hidden) return;
        // Asked even when the character does not follow the pointer: the owner of the
        // window uses the same answer to decide where clicks belong.
        const p = await live.current.options!.globalCursor!().catch(() => null);
        if (!p) return;
        const x = Math.max(-3, Math.min(3, p.x));
        const y = Math.max(-3, Math.min(3, p.y));
        if (Math.abs(x - pointer.x) + Math.abs(y - pointer.y) > 0.01) pointer.at = performance.now();
        pointer.x = x;
        pointer.y = y;
        pointer.active = true;
      }, 120);
    } else {
      window.addEventListener("pointermove", onMove);
      document.documentElement.addEventListener("pointerleave", onLeave);
    }
    const offLevel = onEvent("voice.level", (p: { source: string; level: number }) => {
      if (p.source === "output") {
        voice = p.level;
        voiceAt = performance.now();
      }
    });

    let raf = 0;
    let last = performance.now();
    let acc = 0;
    const loop = (now: number) => {
      raf = requestAnimationFrame(loop);
      const dt = Math.min((now - last) / 1000, 0.1);
      last = now;
      if (document.hidden || !layout()) return;
      acc += dt;
      if (acc < 1 / RATE - 0.004) return;
      const carried = forced.carried ?? live.current.options?.carried?.() ?? { held: false, vx: 0 };
      const state = { ...live.current.presentation, ...forced.presentation };
      const frame = director.update(acc, {
        mode: state.mode,
        expression: state.expression,
        pointer: (live.current.options?.followCursor ?? true) && pointer.active ? pointer : null,
        pointerAge: (now - pointer.at) / 1000,
        voice: now - voiceAt < 250 ? voice : null,
        held: carried.held,
        vx: carried.vx,
      });
      acc = 0;
      // Drawn only when the picture changes: most ticks show the frame already on screen.
      const moved =
        !shown ||
        shown.row !== frame.row ||
        shown.col !== frame.col ||
        Math.abs(shown.lift - frame.lift) > 0.08;
      if (!moved && !dirty) return;
      shown = frame;
      dirty = false;
      drawn++;
      draw(frame);
    };
    raf = requestAnimationFrame(loop);

    return () => {
      disposed = true;
      cancelAnimationFrame(raf);
      window.clearInterval(cursorTimer);
      observer.disconnect();
      window.removeEventListener("pointermove", onMove);
      document.documentElement.removeEventListener("pointerleave", onLeave);
      offLevel();
      live.current.options?.hitTest?.(null);
      live.current.options?.seat?.(null);
      image.onload = null;
    };
    // The sheet is fixed for the life of the component; everything else is read live.
  }, []);

  const { mode, expression } = props.presentation;
  return (
    <canvas
      ref={host}
      className="avatar-sprite"
      role="img"
      aria-label={`Character, ${mode}, ${expression}`}
    />
  );
}
