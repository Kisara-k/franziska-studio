// Which drawing of a sprite character to show at each moment. A sprite character is a sheet
// of drawn frames in rows (standing, waving, jumping, running, looking in sixteen directions);
// the director picks the row and the frame from what the character is doing and from what
// happens to it: the state, a change of mood, the pointer, the voice, being carried, a fall.
// Pure: time and inputs in, a frame out. The blink, the gaze and the mouth are the same
// modules the 3D character uses.
import { createBlinker } from "../behavior/blink";
import type { Expression } from "../behavior/face";
import { createGaze, type GazeMode } from "../behavior/gaze";
import { createMouth } from "../behavior/mouth";
import type { Rand } from "../behavior/smooth";
import { GESTURE_LENGTH, type Gesture, gesturePose } from "../gestures";

/** One animation: the frames of a row in playing order, and how long each is shown. */
export interface Clip {
  row: number;
  frames: number[];
  /** Milliseconds per frame, one value for all or one per frame. */
  ms: number | number[];
  /** The column of this row drawn with closed eyes, shown while the character blinks. */
  blink?: number;
}

export type ClipName =
  | "idle"
  | "listening"
  | "thinking"
  | "speaking"
  | "wave"
  | "jump"
  | "fail"
  | "runRight"
  | "runLeft"
  | "air"
  | "land";

export interface SpriteSet {
  /** Size of one frame on the sheet, and how many columns the sheet has. */
  cell: [number, number];
  /** The part of a frame that is shown; the rest is empty margin in every frame. */
  view: { x: number; y: number; w: number; h: number };
  /** Heights within a frame of the soles and of the top of the head when standing. */
  feet: number;
  head: number;
  clips: Record<ClipName, Clip>;
  /** The two rows of looking directions, eight columns each, clockwise from straight up. */
  look: [number, number];
}

export interface DirectorInput {
  mode: GazeMode;
  expression: Expression;
  /** The pointer in view units (y up), or null when it is not followed. */
  pointer: { x: number; y: number } | null;
  pointerAge: number;
  /** Loudness of the speech being played, or null without audio. */
  voice: number | null;
  /** The window is being carried or is falling, and how fast it moves sideways (pixels per second). */
  held: boolean;
  vx: number;
}

export interface SpriteFrame {
  /** What is playing: a clip's name, or "look". */
  clip: ClipName | "look";
  row: number;
  col: number;
  /** How far the drawing is raised, in sheet pixels: the bob of speech, the dip of a nod. */
  lift: number;
}

/** What each gesture the application can ask for looks like on a sprite character. */
const GESTURE_CLIPS: Partial<Record<Gesture, ClipName>> = {
  wave: "wave",
  hop: "jump",
  bounce: "jump",
  startle: "jump",
  shake: "fail",
  sigh: "fail",
  shrug: "speaking",
  land: "land",
};
/** The reaction to a mood as it arrives. */
const REACTIONS: Partial<Record<Expression, ClipName>> = {
  happy: "jump",
  surprised: "jump",
  sad: "fail",
  angry: "fail",
};
/** Sideways speed, in pixels per second, from which a carried character runs along. */
const RUN_SPEED = 140;
/** A pointer this far from the face (view units) turns the head; nearer than `LOOK_BACK` it turns back. */
const LOOK_AWAY = 0.5;
const LOOK_BACK = 0.32;

const duration = (clip: Clip, i: number) => (typeof clip.ms === "number" ? clip.ms : clip.ms[i]) / 1000;
export const clipLength = (clip: Clip) => clip.frames.reduce((sum, _, i) => sum + duration(clip, i), 0);

/** The column shown `t` seconds into a clip that repeats. */
export function columnAt(clip: Clip, t: number): number {
  let left = t % clipLength(clip);
  for (let i = 0; i < clip.frames.length; i++) {
    left -= duration(clip, i);
    if (left < 0) return clip.frames[i];
  }
  return clip.frames[clip.frames.length - 1];
}

/** The looking direction for a pointer offset: 0 is straight up, then clockwise in sixteen steps. */
export function lookStep(x: number, y: number): number {
  const turn = Math.atan2(x, y) / (Math.PI * 2);
  return ((Math.round(turn * 16) % 16) + 16) % 16;
}

export function createDirector(set: SpriteSet, rand: Rand = Math.random) {
  const blinker = createBlinker(rand);
  const gaze = createGaze(rand);
  const mouth = createMouth();
  let loop: { name: ClipName; t: number } = { name: "idle", t: 0 };
  let shot: { name: ClipName; t: number } | null = null;
  let nod: number | null = null;
  let expression: Expression | null = null;
  let looking = false;
  let run: "runLeft" | "runRight" | null = null;
  let runFor = 0;
  let wasHeld = false;

  const frame = (clip: SpriteFrame["clip"], row: number, col: number, lift = 0): SpriteFrame => ({
    clip,
    row,
    col,
    lift,
  });

  return {
    /** Plays a one-off gesture. A nod has no drawing of its own: the whole figure dips. */
    play(gesture: Gesture) {
      if (gesture === "nod") nod = 0;
      const clip = GESTURE_CLIPS[gesture];
      if (clip) shot = { name: clip, t: 0 };
    },
    update(dt: number, input: DirectorInput): SpriteFrame {
      // These run whatever is shown, so they are in step when their turn comes.
      const lid = blinker.update(dt);
      const open = mouth.update(dt, input.voice, input.mode === "speaking").open;
      const eyes = gaze.update(dt, {
        mode: input.mode,
        pointer: input.held ? null : input.pointer,
        pointerAge: input.pointerAge,
      });
      if (eyes.shifted) blinker.trigger();
      let lift = open * 3;
      if (nod !== null) {
        nod += dt;
        if (nod >= GESTURE_LENGTH.nod) nod = null;
        else lift -= gesturePose("nod", nod).nod * 22;
      }

      // A new mood is met with a reaction.
      if (expression !== null && input.expression !== expression && !input.held) {
        const reaction = REACTIONS[input.expression];
        if (reaction) shot = { name: reaction, t: 0 };
      }
      expression = input.expression;

      // Carried: running along with the movement, or hanging in the air when it is slow.
      if (input.held) {
        wasHeld = true;
        shot = null;
        runFor -= dt;
        if (Math.abs(input.vx) > RUN_SPEED) {
          run = input.vx > 0 ? "runRight" : "runLeft";
          runFor = 0.3;
        } else if (runFor <= 0) run = null;
        const name = run ?? "air";
        loop = loop.name === name ? { name, t: loop.t + dt } : { name, t: 0 };
        const clip = set.clips[name];
        return frame(name, clip.row, columnAt(clip, loop.t));
      }
      if (wasHeld) {
        wasHeld = false;
        run = null;
        shot = { name: "land", t: 0 };
      }

      // A gesture or reaction plays through once.
      if (shot) {
        const clip = set.clips[shot.name];
        if (shot.t < clipLength(clip)) {
          const col = columnAt(clip, shot.t);
          shot.t += dt;
          return frame(shot.name, clip.row, col, lift);
        }
        shot = null;
      }

      // At rest the head turns toward what is looked at: the pointer, or a glance aside.
      const x = eyes.eyeYaw / 0.5;
      const y = eyes.eyePitch / 0.16;
      const away = Math.hypot(x, y);
      looking = input.mode === "idle" && away > (looking ? LOOK_BACK : LOOK_AWAY);
      if (looking) {
        const step = lookStep(x, y);
        return frame("look", set.look[step < 8 ? 0 : 1], step % 8, lift);
      }

      // Otherwise the state's own loop, with the closed-eyes drawing during a blink.
      loop = loop.name === input.mode ? { name: loop.name, t: loop.t + dt } : { name: input.mode, t: 0 };
      const clip = set.clips[loop.name];
      const col = lid > 0.5 && clip.blink !== undefined ? clip.blink : columnAt(clip, loop.t);
      return frame(loop.name, clip.row, col, lift);
    },
  };
}

export type Director = ReturnType<typeof createDirector>;
