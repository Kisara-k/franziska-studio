// Carrying the desktop character and setting it down. While its window is dragged the
// character hangs and swings with the movement; set down with its seat on the top edge of
// another window, it sits there (the shell decides, and keeps it on that window); when that
// window goes, it falls to the bottom of the screen.
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useRef, useState } from "react";
import { useEvent } from "../core/api";

type Seat = () => { seat: number; head: number } | null;

export function useCarry() {
  const state = useRef({ held: false, falling: false, vx: 0, x: 0, at: 0 });
  const seat = useRef<Seat | null>(null);
  const [sitting, setSitting] = useState(false);

  // How fast the window moves sideways, from the positions it reports while it moves.
  useEffect(() => {
    let stop: (() => void) | undefined;
    let gone = false;
    void getCurrentWindow()
      .onMoved(({ payload }) => {
        const s = state.current;
        const now = performance.now();
        const dt = (now - s.at) / 1000;
        if (dt > 0.004 && dt < 0.25) s.vx = s.vx * 0.5 + ((payload.x - s.x) / dt) * 0.5;
        else if (dt >= 0.25) s.vx = 0;
        s.x = payload.x;
        s.at = now;
      })
      .then((off) => (gone ? off() : (stop = off)));
    return () => {
      gone = true;
      stop?.();
    };
  }, []);

  useEvent("character.perch", (p: { state: string }) => {
    state.current.falling = p.state === "falling";
    if (p.state === "falling") setSitting(false);
  });

  return {
    /** Whether the character sits on a window. */
    sitting,
    /** The window has been picked up. */
    lift() {
      state.current.held = true;
      setSitting(false);
      void invoke("character_lift").catch(() => {});
    },
    /**
     * Told whether the mouse button is down each time the pointer is read. Returns true in
     * the moment the character is set down.
     */
    button(pressed: boolean): boolean {
      if (!state.current.held || pressed) return false;
      state.current.held = false;
      const at = seat.current?.();
      if (at)
        void invoke<boolean>("character_drop", at)
          .then(setSitting)
          .catch(() => {});
      return true;
    },
    /** For the avatar: whether it is in the air, and how fast it moves sideways. */
    carried() {
      const s = state.current;
      return { held: s.held || s.falling, vx: performance.now() - s.at < 90 ? s.vx : 0 };
    },
    /** For the avatar: receives the function that tells where its seat is. */
    seat(where: Seat | null) {
      seat.current = where;
    },
  };
}
