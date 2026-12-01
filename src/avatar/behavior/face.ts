// The face's expression as weights that ease in and out. Each emotion arrives at its own
// speed (surprise fast, calm slowly) and leaves more slowly than it came; surprise settles
// to a milder look after a moment instead of staying wide-eyed.
import { clamp01, damp, smooth } from "./smooth";

export const EMOTIONS = ["happy", "sad", "angry", "surprised", "relaxed"] as const;
export type Emotion = (typeof EMOTIONS)[number];
export type Expression = Emotion | "neutral";

/** Full strength of an expression; the models' presets are drawn for emphasis, not for rest. */
const STRENGTH = 0.75;
/** How fast each emotion arrives, per second. */
const ARRIVE: Record<Emotion, number> = { happy: 8, sad: 6, angry: 9, surprised: 16, relaxed: 5 };
const LEAVE = 4.5;
/** Surprise holds at full strength this long, then eases to its resting share. */
const SURPRISE_HOLD = 1.1;
const SURPRISE_REST = 0.55;

export type Weights = Record<Emotion, number>;

export function createFace() {
  const weights: Weights = { happy: 0, sad: 0, angry: 0, surprised: 0, relaxed: 0 };
  let current: Expression = "neutral";
  let held = 0;
  return {
    /**
     * Advances the weights toward `expression`. `extra` adds to single emotions for the
     * length of a gesture (a smile with a wave, a start when picked up).
     */
    update(dt: number, expression: Expression, extra: Partial<Weights> = {}): Weights {
      if (expression !== current) {
        current = expression;
        held = 0;
      }
      held += dt;
      for (const name of EMOTIONS) {
        let target = name === expression ? STRENGTH : 0;
        if (name === "surprised" && target > 0)
          target *= 1 - (1 - SURPRISE_REST) * smooth((held - SURPRISE_HOLD) / 1.2);
        target = clamp01(Math.max(target, extra[name] ?? 0));
        weights[name] = damp(weights[name], target, target > weights[name] ? ARRIVE[name] : LEAVE, dt);
      }
      return weights;
    },
    /** True while any weight is still on its way. */
    moving(expression: Expression): boolean {
      return EMOTIONS.some((name) => {
        const rest = name === expression ? (name === "surprised" ? STRENGTH * SURPRISE_REST : STRENGTH) : 0;
        return Math.abs(weights[name] - rest) > 0.01;
      });
    },
  };
}

/**
 * How much of a blink shows, 1 to 0: a happy or relaxed face already narrows the eyes on
 * most models, and a blink on top of it would push the lids through each other.
 */
export const blinkRoom = (w: Weights) => 1 - smooth((w.happy + w.relaxed - 0.2) / 0.35);
