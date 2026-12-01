// The body's bearing: how far it is in each state's pose, and what the current emotion does
// to it. Every value eases, so a change of state or mood is a movement and never a jump.
// Angles are radians; a renderer decides which bones take them.
import type { Expression } from "./face";
import type { GazeMode } from "./gaze";
import { damp, moving, type Spring, spring, springTo } from "./smooth";

export interface Bearing {
  /** Head forward (down) from level. */
  headPitch: number;
  /** Head tipped to the side. */
  headTilt: number;
  /** Spine forward from upright. */
  lean: number;
  /** Arms away from the body, added to their rest. */
  armOut: number;
  /** Shoulders raised. */
  shoulders: number;
  /** Breaths as radians per second of the breathing wave. */
  breathRate: number;
  /** Depth of breathing and width of the sway, as factors of their rest. */
  breathDepth: number;
  sway: number;
}

const REST: Bearing = {
  headPitch: 0,
  headTilt: 0,
  lean: 0,
  armOut: 0,
  shoulders: 0,
  breathRate: 1.7,
  breathDepth: 1,
  sway: 1,
};

/** What each emotion does to the body. Small: the face says most of it. */
const BEARINGS: Record<Expression, Partial<Bearing>> = {
  neutral: {},
  happy: { headPitch: -0.035, lean: -0.015, armOut: 0.04, breathRate: 1.9, sway: 1.3 },
  sad: { headPitch: 0.13, lean: 0.05, shoulders: -0.03, breathRate: 1.3, breathDepth: 1.25, sway: 0.55 },
  angry: {
    headPitch: 0.05,
    lean: 0.035,
    armOut: 0.06,
    shoulders: 0.05,
    breathRate: 2.4,
    breathDepth: 1.35,
    sway: 0.45,
  },
  surprised: { headPitch: -0.05, lean: -0.04, armOut: 0.09, shoulders: 0.06, breathRate: 2.1, sway: 0.4 },
  relaxed: { headPitch: 0.015, headTilt: 0.045, breathRate: 1.25, breathDepth: 1.3, sway: 1.15 },
};

export interface Posture extends Bearing {
  /** How far the body is in each state's pose, 0 to 1. */
  listening: number;
  thinking: number;
  speaking: number;
  /** Phases of the breathing and swaying waves, advanced at their current rates. */
  breath: number;
  swayPhase: number;
  shiftPhase: number;
}

const STATE_OMEGA = 8;
const BEARING_RATE = 2.6;

export function createPosture() {
  const states: Record<"listening" | "thinking" | "speaking", Spring> = {
    listening: spring(),
    thinking: spring(),
    speaking: spring(),
  };
  const out: Posture = {
    ...REST,
    listening: 0,
    thinking: 0,
    speaking: 0,
    breath: 0,
    swayPhase: 0,
    shiftPhase: 0,
  };
  let settled = true;
  return {
    update(dt: number, mode: GazeMode, expression: Expression): Posture {
      settled = true;
      for (const name of ["listening", "thinking", "speaking"] as const) {
        const target = mode === name ? 1 : 0;
        out[name] = springTo(states[name], target, STATE_OMEGA, dt);
        if (moving(states[name], target, 0.004)) settled = false;
      }
      const want = { ...REST, ...BEARINGS[expression] };
      for (const key of Object.keys(REST) as (keyof Bearing)[]) {
        out[key] = damp(out[key], want[key], BEARING_RATE, dt);
        if (Math.abs(out[key] - want[key]) > 0.004) settled = false;
      }
      // The waves keep their phase when their rate changes, so breathing never skips.
      out.breath += out.breathRate * dt;
      out.swayPhase += 0.6 * dt;
      out.shiftPhase += 0.42 * dt;
      return out;
    },
    /** True while a state or bearing is still easing toward where it belongs. */
    get moving() {
      return !settled;
    },
  };
}
