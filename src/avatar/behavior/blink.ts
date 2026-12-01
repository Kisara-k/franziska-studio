// Blinking: the lids close fast, stay shut for a moment and open more slowly, at uneven
// intervals, now and then twice in a row, and when the eyes jump to a new place.
import { between, type Rand, smooth } from "./smooth";

const CLOSE = 0.07;
const HOLD = 0.035;
const OPEN = 0.15;
/** Seconds one blink lasts. */
export const BLINK_LENGTH = CLOSE + HOLD + OPEN;
/** A blink asked for by a gaze shift is skipped this soon after the last one. */
const REFRACTORY = 0.9;

/** How far the lids are closed (0 to 1) `t` seconds into a blink. */
export function lidAt(t: number): number {
  if (t < 0 || t >= BLINK_LENGTH) return 0;
  if (t < CLOSE) return smooth(t / CLOSE);
  if (t < CLOSE + HOLD) return 1;
  return 1 - smooth((t - CLOSE - HOLD) / OPEN);
}

export interface Blinker {
  /** Advances by `dt` seconds and returns how far the lids are closed, 0 to 1. */
  update(dt: number): number;
  /** Blinks now, as eyes do when they move far, unless they have just blinked. */
  trigger(): void;
  /** True while a blink is under way. */
  readonly active: boolean;
}

export function createBlinker(rand: Rand): Blinker {
  let t = -1;
  let wait = between(rand, 1, 3);
  let again = false;
  let since = REFRACTORY;
  return {
    update(dt) {
      since += dt;
      if (t < 0) {
        wait -= dt;
        if (wait > 0) return 0;
        // The part of this step that lies past the wait already belongs to the blink.
        t = Math.min(-wait, dt);
        since = 0;
      } else {
        t += dt;
      }
      if (t >= BLINK_LENGTH) {
        t = -1;
        // About one blink in seven is followed at once by a second, never by a third.
        again = !again && rand() < 0.15;
        wait = again ? between(rand, 0.08, 0.18) : between(rand, 2.4, 6.2);
        return 0;
      }
      return lidAt(t);
    },
    trigger() {
      if (t < 0 && since >= REFRACTORY) wait = 0;
    },
    get active() {
      return t >= 0;
    },
  };
}
