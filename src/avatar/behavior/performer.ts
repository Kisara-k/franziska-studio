// The character's performance: everything it does with face and body at one moment, worked
// out from what it is doing (the presentation state) and what happens around it (the
// pointer, the voice, being dragged, a seat). It knows nothing about how it is drawn: the
// 3D rig and the vector character both read the same result.
import { GESTURE_LENGTH, type Gesture, type GesturePose, gesturePose, restPose } from "../gestures";
import { createBlinker } from "./blink";
import { blinkRoom, createFace, type Expression, type Weights } from "./face";
import { createGaze, type GazeMode, type GazeOutput } from "./gaze";
import { createHeld, type HeldPose } from "./held";
import { createMouth, type MouthShape } from "./mouth";
import { createPosture, type Posture } from "./posture";
import { between, moving, type Rand, spring, springTo } from "./smooth";

export interface PerformerInput {
  mode: GazeMode;
  expression: Expression;
  /** The pointer in view units, or null when it is not followed. */
  pointer: { x: number; y: number } | null;
  /** Seconds since the pointer last moved. */
  pointerAge: number;
  /** Loudness of the speech being played, or null without audio. */
  voice: number | null;
  /** The window is being carried or is falling, and how fast it moves sideways. */
  held: boolean;
  vx: number;
  /** The character sits on an edge instead of standing. */
  sitting: boolean;
}

export interface Performance {
  /** Seconds this performer has run. */
  time: number;
  gaze: GazeOutput;
  /** Lids closed, 0 to 1. */
  lid: number;
  face: Weights;
  mouth: MouthShape;
  posture: Posture;
  gesture: GesturePose;
  /** The gesture under way, if any. */
  playing: Gesture | null;
  held: HeldPose;
  /** How far the character is seated, 0 to 1. */
  sit: number;
  /** True while something moves that a low frame rate would spoil. */
  busy: boolean;
}

/** The movement that comes with a change to each mood. */
const REACTIONS: Partial<Record<Expression, Gesture>> = {
  surprised: "startle",
  happy: "bounce",
  sad: "sigh",
};

export function createPerformer(rand: Rand = Math.random) {
  const blinker = createBlinker(rand);
  const gaze = createGaze(rand);
  const face = createFace();
  const mouth = createMouth();
  const posture = createPosture();
  const held = createHeld();
  const sit = spring();
  let gesture: { name: Gesture; t: number } | null = null;
  let expression: Expression | null = null;
  let wasHeld = false;
  let time = 0;
  let sighIn = between(rand, 45, 100);

  const play = (name: Gesture) => {
    gesture = { name, t: 0 };
  };

  return {
    play,
    update(dt: number, input: PerformerInput): Performance {
      time += dt;
      // A new mood is met with a movement, unless the character is busy with another one.
      if (expression !== null && input.expression !== expression && !gesture && !input.held) {
        const reaction = REACTIONS[input.expression];
        if (reaction && !(input.sitting && reaction === "bounce")) play(reaction);
      }
      expression = input.expression;
      // Set down after being carried: the knees take the landing.
      if (wasHeld && !input.held && !input.sitting) play("land");
      wasHeld = input.held;
      // Left alone and calm for a while, a long breath.
      if (input.mode === "idle" && !gesture && !input.held && input.expression !== "angry") {
        sighIn -= dt;
        if (sighIn <= 0) {
          sighIn = between(rand, 45, 100);
          play("sigh");
        }
      }

      let pose = restPose();
      let playing: Gesture | null = null;
      if (gesture) {
        gesture.t += dt;
        if (gesture.t >= GESTURE_LENGTH[gesture.name]) gesture = null;
        else {
          pose = gesturePose(gesture.name, gesture.t);
          playing = gesture.name;
        }
      }

      const look = gaze.update(dt, {
        mode: input.mode,
        pointer: input.held ? null : input.pointer,
        pointerAge: input.pointerAge,
      });
      if (look.shifted) blinker.trigger();
      const heldPose = held.update(dt, { held: input.held, vx: input.vx });
      const weights = face.update(dt, input.expression, {
        happy: pose.wave.raise * 0.6,
        surprised: Math.max(pose.recoil * 0.7, heldPose.weight * 0.45),
      });
      const lid = blinker.update(dt) * blinkRoom(weights);
      const shape = mouth.update(dt, input.voice, input.mode === "speaking");
      const bearing = posture.update(dt, input.mode, input.expression);
      const seat = input.sitting ? 1 : 0;
      springTo(sit, seat, 7, dt);

      return {
        time,
        gaze: look,
        lid,
        face: weights,
        mouth: shape,
        posture: bearing,
        gesture: pose,
        playing,
        held: heldPose,
        sit: sit.value,
        busy:
          !!gesture ||
          blinker.active ||
          look.moving ||
          face.moving(input.expression) ||
          mouth.active ||
          posture.moving ||
          held.moving ||
          moving(sit, seat, 0.004),
      };
    },
  };
}

export type Performer = ReturnType<typeof createPerformer>;
