import { describe, expect, it } from "vitest";
import { GESTURE_LENGTH, GESTURES, gesturePose } from "../gestures";
import { BLINK_LENGTH, createBlinker, lidAt } from "./blink";
import { blinkRoom, createFace } from "./face";
import { createGaze, POINTER_INTEREST } from "./gaze";
import { createHeld } from "./held";
import { createMouth } from "./mouth";
import { createPerformer, type PerformerInput } from "./performer";
import { createPosture } from "./posture";
import { damp, type Rand, spring, springTo } from "./smooth";

/** A repeatable stand-in for Math.random. */
function seeded(seed = 7): Rand {
  let s = seed;
  return () => {
    s = (s * 1664525 + 1013904223) % 4294967296;
    return s / 4294967296;
  };
}

/** Runs `step` for `seconds` at `fps` and returns what it returned each frame. */
function run<T>(seconds: number, fps: number, step: (dt: number) => T): T[] {
  const out: T[] = [];
  for (let i = 0; i < Math.round(seconds * fps); i++) out.push(step(1 / fps));
  return out;
}

const largestStep = (values: number[]) =>
  values.slice(1).reduce((worst, v, i) => Math.max(worst, Math.abs(v - values[i])), 0);

describe("smoothing", () => {
  it("covers the same ground at any frame rate", () => {
    let slow = 0;
    let fast = 0;
    run(1, 10, (dt) => (slow = damp(slow, 1, 6, dt)));
    run(1, 120, (dt) => (fast = damp(fast, 1, 6, dt)));
    expect(slow).toBeCloseTo(fast, 6);
  });

  it("starts a spring gently and never overshoots from rest", () => {
    const s = spring();
    const values = run(2, 30, (dt) => springTo(s, 1, 8, dt));
    expect(values[0]).toBeLessThan(0.05);
    expect(Math.max(...values)).toBeLessThanOrEqual(1);
    expect(values.at(-1)).toBeCloseTo(1, 3);
  });

  it("keeps a spring stable when a frame takes very long", () => {
    const s = spring();
    springTo(s, 1, 8, 5);
    expect(s.value).toBeCloseTo(1, 3);
  });
});

describe("blink", () => {
  it("closes faster than it opens and is open at both ends", () => {
    expect(lidAt(0)).toBe(0);
    expect(lidAt(BLINK_LENGTH)).toBe(0);
    expect(lidAt(0.07)).toBeCloseTo(1, 5);
    expect(lidAt(0.09)).toBe(1);
    // Half closed is reached sooner on the way down than it is left on the way up.
    expect(lidAt(0.035)).toBeCloseTo(0.5, 5);
    expect(lidAt(BLINK_LENGTH - 0.075)).toBeCloseTo(0.5, 5);
  });

  it("blinks at uneven intervals of a few seconds, each spanning several frames", () => {
    const blinker = createBlinker(seeded());
    const lids = run(120, 30, (dt) => blinker.update(dt));
    const starts = lids.flatMap((v, i) => (v > 0 && lids[i - 1] === 0 ? [i / 30] : []));
    expect(starts.length).toBeGreaterThan(18);
    expect(starts.length).toBeLessThan(50);
    const gaps = starts.slice(1).map((s, i) => s - starts[i]);
    expect(Math.max(...gaps)).toBeLessThan(6.6);
    // Double blinks exist, and nothing blinks three times in a row.
    const quick = gaps.map((g) => g < 1);
    expect(quick.some(Boolean)).toBe(true);
    expect(quick.some((q, i) => q && quick[i + 1])).toBe(false);
    expect(Math.max(...lids)).toBe(1);
    expect(lids.filter((v) => v > 0).length / starts.length).toBeGreaterThanOrEqual(5);
  });

  it("blinks when asked to, but not straight after a blink", () => {
    const blinker = createBlinker(() => 0.99);
    blinker.update(0.5);
    blinker.trigger();
    expect(blinker.update(0.03)).toBeGreaterThan(0);
    run(0.3, 30, (dt) => blinker.update(dt));
    expect(blinker.active).toBe(false);
    blinker.trigger();
    expect(blinker.update(0.03)).toBe(0);
  });
});

describe("gaze", () => {
  const still = { mode: "idle" as const, pointer: null, pointerAge: 99 };

  it("moves the eyes ahead of the head", () => {
    const gaze = createGaze(seeded());
    const frames = run(0.2, 60, (dt) =>
      gaze.update(dt, { mode: "idle", pointer: { x: 1, y: 0 }, pointerAge: 0 }),
    );
    const last = frames.at(-1)!;
    expect(frames[0].shifted).toBe(true);
    expect(last.eyeYaw).toBeGreaterThan(0.45);
    expect(last.headYaw).toBeLessThan(last.eyeYaw * 0.7);
    expect(largestStep(frames.map((f) => f.headYaw))).toBeLessThan(0.03);
  });

  it("stays within its limits however far away the pointer is", () => {
    const gaze = createGaze(seeded());
    const frames = run(3, 30, (dt) =>
      gaze.update(dt, { mode: "idle", pointer: { x: 3, y: -3 }, pointerAge: 0 }),
    );
    expect(Math.max(...frames.map((f) => Math.abs(f.eyeYaw)))).toBeLessThanOrEqual(0.7);
    expect(Math.max(...frames.map((f) => Math.abs(f.eyePitch)))).toBeLessThanOrEqual(0.22);
  });

  it("lets go of a pointer that has stopped moving", () => {
    const gaze = createGaze(() => 0.5);
    const pointer = { x: 1, y: 0 };
    run(1, 30, (dt) => gaze.update(dt, { mode: "listening", pointer, pointerAge: 0 }));
    const after = run(2, 30, (dt) =>
      gaze.update(dt, { mode: "listening", pointer, pointerAge: POINTER_INTEREST + 1 }),
    );
    expect(Math.abs(after.at(-1)!.headYaw)).toBeLessThan(0.02);
  });

  it("makes small eye movements and glances away at rest, with the head nearly still", () => {
    const gaze = createGaze(seeded());
    const frames = run(60, 30, (dt) => gaze.update(dt, still));
    const yaws = frames.map((f) => f.eyeYaw);
    expect(new Set(yaws.map((y) => y.toFixed(2))).size).toBeGreaterThan(5);
    expect(Math.max(...yaws.map(Math.abs))).toBeGreaterThan(0.1);
    // Most of the time the eyes are on the viewer.
    expect(yaws.filter((y) => Math.abs(y) < 0.06).length / yaws.length).toBeGreaterThan(0.6);
  });

  it("looks up and aside while thinking and comes back afterwards", () => {
    const gaze = createGaze(seeded());
    const thinking = run(2, 30, (dt) => gaze.update(dt, { ...still, mode: "thinking" })).at(-1)!;
    expect(Math.abs(thinking.eyeYaw)).toBeGreaterThan(0.15);
    expect(thinking.eyePitch).toBeGreaterThan(0.08);
    const back = run(1.5, 30, (dt) => gaze.update(dt, { ...still, mode: "speaking" })).at(-1)!;
    expect(Math.abs(back.headYaw)).toBeLessThan(0.03);
  });
});

describe("face", () => {
  it("eases an expression in and out without a jump", () => {
    const face = createFace();
    const up = run(1, 30, (dt) => face.update(dt, "happy").happy);
    expect(up.at(-1)).toBeCloseTo(0.75, 2);
    const down = run(1.5, 30, (dt) => ({ ...face.update(dt, "sad") }));
    expect(largestStep([...up, ...down.map((w) => w.happy)])).toBeLessThan(0.2);
    expect(down.at(-1)!.happy).toBeLessThan(0.01);
    expect(down.at(-1)!.sad).toBeCloseTo(0.75, 2);
    expect(face.moving("sad")).toBe(false);
  });

  it("lets surprise settle to a milder look", () => {
    const face = createFace();
    const values = run(4, 30, (dt) => face.update(dt, "surprised").surprised);
    expect(Math.max(...values)).toBeGreaterThan(0.7);
    expect(values.at(-1)).toBeLessThan(0.5);
    expect(values.at(-1)).toBeGreaterThan(0.3);
  });

  it("leaves no room for a blink on a face that already closes the eyes", () => {
    expect(blinkRoom({ happy: 0, sad: 0.75, angry: 0, surprised: 0, relaxed: 0 })).toBe(1);
    expect(blinkRoom({ happy: 0.75, sad: 0, angry: 0, surprised: 0, relaxed: 0 })).toBe(0);
    const half = blinkRoom({ happy: 0.37, sad: 0, angry: 0, surprised: 0, relaxed: 0 });
    expect(half).toBeGreaterThan(0.2);
    expect(half).toBeLessThan(0.8);
  });
});

describe("mouth", () => {
  it("follows the voice, opening faster than it closes", () => {
    const mouth = createMouth();
    const opening = run(0.1, 60, (dt) => mouth.update(dt, 0.15, true).open);
    expect(opening.at(-1)).toBeGreaterThan(0.9);
    const closing = run(0.1, 60, (dt) => mouth.update(dt, 0, true).open);
    expect(closing.at(-1)).toBeGreaterThan(1 - opening.at(-1)!);
    run(1, 60, (dt) => mouth.update(dt, 0, false));
    expect(mouth.active).toBe(false);
  });

  it("moves through more than one vowel, never past fully open", () => {
    const mouth = createMouth();
    const shapes = run(4, 30, (dt) => ({ ...mouth.update(dt, null, true) }));
    for (const key of ["aa", "ih", "oh"] as const) {
      expect(Math.max(...shapes.map((s) => s[key]))).toBeGreaterThan(0.05);
      expect(Math.max(...shapes.map((s) => s[key]))).toBeLessThanOrEqual(1);
    }
    expect(Math.max(...shapes.map((s) => s.aa + s.ih + s.oh))).toBeLessThanOrEqual(1);
  });
});

describe("posture", () => {
  it("moves between the states' poses instead of switching", () => {
    const posture = createPosture();
    run(1, 30, (dt) => posture.update(dt, "idle", "neutral"));
    const frames = run(1.2, 30, (dt) => ({ ...posture.update(dt, "thinking", "neutral") }));
    const thinking = frames.map((f) => f.thinking);
    expect(thinking[0]).toBeLessThan(0.05);
    expect(largestStep(thinking)).toBeLessThan(0.12);
    expect(thinking.at(-1)).toBeCloseTo(1, 2);
    expect(posture.moving).toBe(false);
  });

  it("gives each mood a bearing and keeps breathing unbroken as its rate changes", () => {
    const posture = createPosture();
    const calm = run(3, 30, (dt) => ({ ...posture.update(dt, "idle", "neutral") }));
    const sad = run(4, 30, (dt) => ({ ...posture.update(dt, "idle", "sad") }));
    expect(sad.at(-1)!.headPitch).toBeGreaterThan(0.1);
    expect(sad.at(-1)!.breathRate).toBeLessThan(calm.at(-1)!.breathRate);
    const wave = [...calm, ...sad].map((f) => Math.sin(f.breath));
    expect(largestStep(wave)).toBeLessThan(0.07);
  });
});

describe("gestures", () => {
  it("each start and end at rest and stay within what a body can do", () => {
    for (const name of GESTURES) {
      const length = GESTURE_LENGTH[name];
      const frames = run(length, 60, () => 0).map((_, i) => gesturePose(name, i / 60));
      frames.push(gesturePose(name, length));
      for (const pose of [frames[0], frames.at(-1)!]) {
        for (const value of [
          pose.nod,
          pose.shake,
          pose.shrug,
          pose.crouch,
          pose.lift,
          pose.recoil,
          pose.chest,
        ])
          expect(value, name).toBeCloseTo(0, 5);
        expect(pose.wave.raise, name).toBeCloseTo(0, 5);
      }
      const moved = frames.some(
        (p) =>
          Math.abs(p.nod) +
            Math.abs(p.shake) +
            p.shrug +
            p.crouch +
            p.recoil +
            Math.abs(p.chest) +
            p.wave.raise >
          0.1,
      );
      expect(moved, name).toBe(true);
      for (const key of ["nod", "shake", "shrug", "crouch", "recoil", "chest"] as const)
        expect(largestStep(frames.map((p) => p[key])), `${name} ${key}`).toBeLessThan(0.3);
    }
  });
});

describe("held", () => {
  it("swings behind the movement and settles when let go", () => {
    const held = createHeld();
    const carried = run(1, 30, (dt) => ({ ...held.update(dt, { held: true, vx: 600 }) })).at(-1)!;
    expect(carried.weight).toBeCloseTo(1, 2);
    expect(carried.swing).toBeLessThan(-0.2);
    const down = run(3, 12, (dt) => ({ ...held.update(dt, { held: false, vx: 0 }) })).at(-1)!;
    expect(down.weight).toBeCloseTo(0, 2);
    expect(Math.abs(down.swing)).toBeLessThan(0.01);
    expect(held.moving).toBe(false);
  });
});

describe("performer", () => {
  const rest: PerformerInput = {
    mode: "idle",
    expression: "neutral",
    pointer: null,
    pointerAge: 99,
    voice: null,
    held: false,
    vx: 0,
    sitting: false,
  };

  it("reacts to a new mood with a movement, and to none on its first frame", () => {
    const performer = createPerformer(seeded());
    expect(performer.update(1 / 30, { ...rest, expression: "happy" }).playing).toBe(null);
    run(1, 30, (dt) => performer.update(dt, { ...rest, expression: "happy" }));
    expect(performer.update(1 / 30, { ...rest, expression: "surprised" }).playing).toBe("startle");
  });

  it("is at rest between movements and busy during them", () => {
    const performer = createPerformer(seeded());
    const frames = run(20, 20, (dt) => performer.update(dt, rest));
    expect(frames.some((f) => !f.busy)).toBe(true);
    expect(frames.some((f) => f.busy && f.lid > 0)).toBe(true);
    // Never at rest while the lids are on their way.
    expect(frames.some((f) => !f.busy && f.lid > 0 && f.lid < 1)).toBe(false);
  });

  it("sits down and stands up smoothly, and lands when it is set down", () => {
    const performer = createPerformer(seeded());
    const down = run(1.5, 30, (dt) => performer.update(dt, { ...rest, sitting: true }).sit);
    expect(largestStep(down)).toBeLessThan(0.1);
    expect(down.at(-1)).toBeCloseTo(1, 2);
    run(0.5, 30, (dt) => performer.update(dt, { ...rest, held: true, vx: 300 }));
    expect(performer.update(1 / 30, rest).playing).toBe("land");
  });
});
