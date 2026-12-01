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

/**
 * The one-off movements the character can make. `wave`, `nod` and `hop` answer the user;
 * `shake` and `shrug` are for saying no and not knowing; `bounce`, `startle` and `sigh`
 * come with a change of mood; `land` ends a fall.
 */
export const GESTURES = [
  "wave",
  "nod",
  "hop",
  "shake",
  "shrug",
  "bounce",
  "startle",
  "sigh",
  "land",
] as const;
export type Gesture = (typeof GESTURES)[number];

/** Seconds each gesture lasts. */
export const GESTURE_LENGTH: Record<Gesture, number> = {
  wave: WAVE_LENGTH,
  nod: 1.3,
  hop: HOP_LENGTH,
  shake: 1.15,
  shrug: 1.15,
  bounce: 0.62,
  startle: 0.9,
  sigh: 2.2,
  land: 0.5,
};

/** What a gesture asks of the body at one moment. Everything is zero when nothing plays. */
export interface GesturePose {
  wave: { raise: number; swing: number; flick: number };
  /** Head forward and back, radians. */
  nod: number;
  /** Head turned side to side, radians. */
  shake: number;
  /** Shoulders up with the forearms turned out, 0 to 1. */
  shrug: number;
  /** Knee bend 0 to 1, lift in metres, and how much the body is in the air 0 to 1. */
  crouch: number;
  lift: number;
  air: number;
  /** Leaning back with the arms out, 0 to 1. */
  recoil: number;
  /** The chest filling and the shoulders rising with it, 0 to 1; negative as the breath leaves. */
  chest: number;
}

export const restPose = (): GesturePose => ({
  wave: { raise: 0, swing: 0, flick: 0 },
  nod: 0,
  shake: 0,
  shrug: 0,
  crouch: 0,
  lift: 0,
  air: 0,
  recoil: 0,
  chest: 0,
});

/** The pose of gesture `name` at `t` seconds. Each starts and ends at rest. */
export function gesturePose(name: Gesture, t: number): GesturePose {
  const pose = restPose();
  const length = GESTURE_LENGTH[name];
  if (t <= 0 || t >= length) return pose;
  switch (name) {
    case "wave":
      pose.wave = wavePose(t);
      break;
    case "nod":
      // Two nods, the second smaller, easing in from the first frame.
      pose.nod = Math.sin(t * 9) * 0.16 * smooth(t / 0.1) * (1 - smooth((t - 0.5) / (length - 0.5)));
      break;
    case "hop":
      Object.assign(pose, hopAt(t));
      break;
    case "shake":
      pose.shake = Math.sin(t * 10.5) * 0.2 * smooth(t / 0.12) * (1 - smooth((t - 0.55) / (length - 0.55)));
      break;
    case "shrug":
      pose.shrug = smooth(t / 0.22) * (1 - smooth((t - 0.7) / (length - 0.7)));
      break;
    case "bounce": {
      // Two quick bobs on the knees, the second lighter.
      const bob = Math.sin((Math.PI * t) / 0.31) ** 2;
      pose.crouch = bob * (t < 0.31 ? 0.3 : 0.18);
      break;
    }
    case "startle":
      pose.recoil = smooth(t / 0.11) * (1 - smooth((t - 0.3) / (length - 0.3)));
      pose.lift = pose.recoil * 0.008;
      break;
    case "sigh":
      // In slowly, out faster and a little past rest, then back.
      pose.chest =
        smooth(t / 0.9) - 1.25 * smooth((t - 1.05) / 0.5) + 0.25 * smooth((t - 1.55) / (length - 1.55));
      break;
    case "land":
      pose.crouch = 0.7 * smooth(t / 0.07) * (1 - smooth((t - 0.07) / (length - 0.07)));
      break;
  }
  return pose;
}
