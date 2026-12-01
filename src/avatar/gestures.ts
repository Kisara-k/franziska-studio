// Timing curves of the 3D character's generated gestures, kept apart from the renderer so
// they can be tested. Angles are in radians about the view axis for a model facing the viewer.

const clamp01 = (x: number) => Math.max(0, Math.min(1, x));
const smooth = (x: number) => {
  const c = clamp01(x);
  return c * c * (3 - 2 * c);
};

/** Seconds a wave lasts. */
export const WAVE_LENGTH = 2.3;
/** The right upper arm at the wave's height: out to the side, a little below the shoulder. */
export const WAVE_UPPER = 0.6;
/** The right forearm at the wave's height: upright, measured from the side like the upper arm. */
export const WAVE_ELBOW = -Math.PI / 2;
const WAVE_RATE = 12;

/**
 * A wave at `t` seconds: how far the arm is raised (0 to 1), the forearm's swing about the
 * elbow and the hand's trailing flick.
 */
export function wavePose(t: number): { raise: number; swing: number; flick: number } {
  const raise = smooth(t / 0.4) * (1 - smooth((t - (WAVE_LENGTH - 0.45)) / 0.45));
  const amplitude = 0.38 * smooth((t - 0.3) / 0.3) * raise;
  const phase = WAVE_RATE * Math.max(0, t - 0.3);
  // The hand lags the forearm, so it bends against the direction the forearm is moving.
  return { raise, swing: amplitude * Math.sin(phase), flick: -0.45 * amplitude * Math.cos(phase) };
}

/** Seconds a hop lasts. */
export const HOP_LENGTH = 0.8;

/**
 * A hop at `t` seconds: knee bend (0 to 1), how far the body is lifted in metres, and how
 * much it is in the air (0 to 1). Crouch, spring up with straight legs, land and give.
 */
export function hopAt(t: number): { crouch: number; lift: number; air: number } {
  const crouch =
    t < 0.14
      ? smooth(t / 0.14)
      : t < 0.2
        ? 1 - (t - 0.14) / 0.06
        : t < 0.44
          ? 0
          : t < 0.52
            ? 0.7 * smooth((t - 0.44) / 0.08)
            : 0.7 * (1 - smooth((t - 0.52) / (HOP_LENGTH - 0.52)));
  const air = t >= 0.14 && t < 0.44 ? Math.sin((Math.PI * (t - 0.14)) / 0.3) : 0;
  return { crouch, lift: air * 0.045, air };
}
