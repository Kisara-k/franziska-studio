// The mouth while speaking: it opens with the loudness of the voice, quickly, and closes a
// little more slowly; its shape wanders between vowels so that it is not one flap. Without
// audio (a reply shown as text only) it moves in a speech-like rhythm of its own.
import { clamp01, damp } from "./smooth";

export interface MouthShape {
  /** Vowel weights, 0 to 1, named as the VRM presets are. */
  aa: number;
  ih: number;
  oh: number;
  /** How far the mouth is open overall, for a renderer with a single mouth. */
  open: number;
}

const ATTACK = 34;
const RELEASE = 16;

export function createMouth() {
  let open = 0;
  let time = 0;
  const shape: MouthShape = { aa: 0, ih: 0, oh: 0, open: 0 };
  return {
    /**
     * `level` is the loudness of the speech being played (0 to about 0.15), or null when
     * no audio is playing; `speaking` says a reply is being given.
     */
    update(dt: number, level: number | null, speaking: boolean): MouthShape {
      time += dt;
      let target = 0;
      if (level !== null) target = clamp01(level * 7);
      else if (speaking)
        target = 0.22 + 0.33 * Math.abs(Math.sin(time * 9.5)) * (0.6 + 0.4 * Math.sin(time * 3.1));
      open = damp(open, target, target > open ? ATTACK : RELEASE, dt);
      // Two slow waves out of step with each other choose the vowel of the moment.
      const wide = 0.5 + 0.5 * Math.sin(time * 6.3 + Math.sin(time * 2.1) * 1.7);
      const round = 0.5 + 0.5 * Math.sin(time * 4.7 + 2);
      shape.open = open;
      shape.aa = open * (0.5 + 0.4 * (1 - round) * (1 - wide * 0.5));
      shape.ih = open * 0.3 * wide * (1 - round);
      shape.oh = open * 0.45 * round;
      return shape;
    },
    get active() {
      return open > 0.01;
    },
  };
}
