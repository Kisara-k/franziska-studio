// Where the character looks. The eyes jump to a target and the head follows more slowly;
// at rest the eyes make small movements of their own and glance away now and then, and
// while thinking they look up and aside instead of at the viewer.
import { between, clamp, damp, moving, type Rand, spring, springTo } from "./smooth";

export type GazeMode = "idle" | "listening" | "thinking" | "speaking";

export interface GazeInput {
  mode: GazeMode;
  /** The pointer in view units (-1 to 1 inside the view, beyond that outside), or null to ignore it. */
  pointer: { x: number; y: number } | null;
  /** Seconds since the pointer last moved. */
  pointerAge: number;
}

export interface GazeOutput {
  /** Direction of the eyes in radians: yaw to the viewer's right, pitch up. */
  eyeYaw: number;
  eyePitch: number;
  /** Direction the head is turned toward, behind the eyes. */
  headYaw: number;
  headPitch: number;
  /** True in the one step where the target moved far enough for the eyes to blink. */
  shifted: boolean;
  /** True while eyes or head are still on their way. */
  moving: boolean;
}

const YAW_LIMIT = 0.7;
const PITCH_LIMIT = 0.22;
/** A pointer that has not moved for this long no longer holds the character's attention. */
export const POINTER_INTEREST = 5;
const EYE_RATE = 26;
const HEAD_OMEGA = 6.5;
/** A change of target larger than this (radians, yaw plus pitch) is a gaze shift. */
const SHIFT = 0.16;

export function createGaze(rand: Rand) {
  const eye = { yaw: 0, pitch: 0 };
  const headYaw = spring();
  const headPitch = spring();
  const target = { yaw: 0, pitch: 0 };
  const micro = { yaw: 0, pitch: 0 };
  let microIn = 1;
  // A glance away from the viewer, or the place looked at while thinking.
  const aside = { yaw: 0, pitch: 0, left: 0 };
  let asideIn = between(rand, 3.5, 9);
  let side = rand() < 0.5 ? -1 : 1;
  let lastMode: GazeMode | null = null;

  return {
    update(dt: number, input: GazeInput): GazeOutput {
      const { mode } = input;
      const attending = !!input.pointer && input.pointerAge < POINTER_INTEREST;
      let yaw = 0;
      let pitch = 0;
      if (mode === "thinking") {
        // Looks up and to one side, moving on every few seconds.
        if (lastMode !== "thinking") aside.left = 0;
        aside.left -= dt;
        if (aside.left <= 0) {
          if (rand() < 0.3) side = -side;
          aside.yaw = side * between(rand, 0.2, 0.32);
          aside.pitch = between(rand, 0.12, 0.21);
          aside.left = between(rand, 1.4, 3.4);
        }
        yaw = aside.yaw;
        pitch = aside.pitch;
      } else {
        if (lastMode === "thinking") aside.left = 0;
        if (attending) {
          yaw = input.pointer!.x * 0.5;
          pitch = input.pointer!.y * 0.16;
        }
        // With nothing to follow, a glance aside every few seconds; rarer in conversation.
        if (aside.left > 0) {
          aside.left -= dt;
          if (!attending) {
            yaw = aside.yaw;
            pitch = aside.pitch;
          }
        } else if (!attending) {
          asideIn -= dt * (mode === "idle" ? 1 : 0.5);
          if (asideIn <= 0) {
            asideIn = between(rand, 3.5, 9);
            aside.yaw = (rand() < 0.5 ? -1 : 1) * between(rand, 0.12, 0.34);
            aside.pitch = between(rand, -0.06, 0.1);
            aside.left = between(rand, 0.7, 2.2);
          }
        }
      }
      lastMode = mode;
      yaw = clamp(yaw, -YAW_LIMIT, YAW_LIMIT);
      pitch = clamp(pitch, -PITCH_LIMIT, PITCH_LIMIT);
      const shifted = Math.abs(yaw - target.yaw) + Math.abs(pitch - target.pitch) > SHIFT;
      target.yaw = yaw;
      target.pitch = pitch;

      // Small movements of the eyes alone, unless they are tracking a moving pointer.
      microIn -= dt;
      if (microIn <= 0) {
        microIn = between(rand, 0.5, 2.2);
        const still = !(attending && input.pointerAge < 0.4);
        micro.yaw = still ? between(rand, -0.035, 0.035) : 0;
        micro.pitch = still ? between(rand, -0.018, 0.018) : 0;
      }

      const eyeYawTarget = clamp(yaw + micro.yaw, -YAW_LIMIT, YAW_LIMIT);
      const eyePitchTarget = clamp(pitch + micro.pitch, -PITCH_LIMIT, PITCH_LIMIT);
      eye.yaw = damp(eye.yaw, eyeYawTarget, EYE_RATE, dt);
      eye.pitch = damp(eye.pitch, eyePitchTarget, EYE_RATE, dt);
      springTo(headYaw, yaw, HEAD_OMEGA, dt);
      springTo(headPitch, pitch, HEAD_OMEGA, dt);
      return {
        eyeYaw: eye.yaw,
        eyePitch: eye.pitch,
        headYaw: headYaw.value,
        headPitch: headPitch.value,
        shifted,
        moving:
          Math.abs(eye.yaw - eyeYawTarget) + Math.abs(eye.pitch - eyePitchTarget) > 0.004 ||
          moving(headYaw, yaw) ||
          moving(headPitch, pitch),
      };
    },
  };
}

export type Gaze = ReturnType<typeof createGaze>;
