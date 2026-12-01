// Being picked up and carried: while the character's window is dragged, the body hangs from
// where it is held and swings behind the movement, then settles when it is let go.
import { clamp, spring, springTo } from "./smooth";

export interface HeldInput {
  /** True while the window is being dragged, or is falling. */
  held: boolean;
  /** How fast the window moves across the screen, in pixels per second (x to the right). */
  vx: number;
}

export interface HeldPose {
  /** How much the body hangs, 0 to 1. */
  weight: number;
  /** The swing of the legs and body, radians; positive swings them to the viewer's right. */
  swing: number;
}

const STIFFNESS = 46;
const DAMPING = 4.2;
const MAX_SWING = 0.6;

export function createHeld() {
  const weight = spring();
  let swing = 0;
  let speed = 0;
  const pose: HeldPose = { weight: 0, swing: 0 };
  return {
    update(dt: number, input: HeldInput): HeldPose {
      pose.weight = springTo(weight, input.held ? 1 : 0, input.held ? 14 : 7, dt);
      // A pendulum pulled against the direction of travel; several small steps keep it
      // stable at a low frame rate.
      const pull = input.held ? clamp(-input.vx * 0.0007, -MAX_SWING, MAX_SWING) : 0;
      const steps = Math.max(1, Math.ceil(dt / 0.012));
      const h = dt / steps;
      for (let i = 0; i < steps; i++) {
        speed += (STIFFNESS * (pull - swing) - DAMPING * speed) * h;
        swing += speed * h;
      }
      swing = clamp(swing, -MAX_SWING, MAX_SWING);
      pose.swing = swing * Math.max(pose.weight, 0);
      return pose;
    },
    get moving() {
      return weight.value > 0.01 || Math.abs(swing) > 0.004 || Math.abs(speed) > 0.02;
    },
  };
}
