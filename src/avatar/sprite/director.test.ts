import { describe, expect, it } from "vitest";
import {
  clipLength,
  columnAt,
  createDirector,
  type DirectorInput,
  lookStep,
  type SpriteFrame,
} from "./director";
import { furina } from "./furina";

function seeded(seed = 11) {
  let s = seed;
  return () => {
    s = (s * 1664525 + 1013904223) % 4294967296;
    return s / 4294967296;
  };
}

const rest: DirectorInput = {
  mode: "idle",
  expression: "neutral",
  pointer: null,
  pointerAge: 99,
  voice: null,
  held: false,
  vx: 0,
};

function run(seconds: number, step: (dt: number) => SpriteFrame, fps = 30): SpriteFrame[] {
  const out: SpriteFrame[] = [];
  for (let i = 0; i < Math.round(seconds * fps); i++) out.push(step(1 / fps));
  return out;
}
const clips = (frames: SpriteFrame[]) => [...new Set(frames.map((f) => f.clip))];

describe("the sheet", () => {
  it("has every clip inside its eight columns and eleven rows", () => {
    for (const [name, clip] of Object.entries(furina.clips)) {
      expect(clip.row, name).toBeLessThan(11);
      for (const col of [...clip.frames, clip.blink ?? 0]) expect(col, name).toBeLessThan(8);
      if (Array.isArray(clip.ms)) expect(clip.ms.length, name).toBe(clip.frames.length);
      expect(clipLength(clip), name).toBeGreaterThan(0);
      // A closed-eyes drawing is shown by the blink only, never as part of the loop.
      if (clip.blink !== undefined) expect(clip.frames, name).not.toContain(clip.blink);
    }
  });

  it("plays a clip's frames in order and starts over", () => {
    const wave = furina.clips.wave;
    expect(columnAt(wave, 0)).toBe(0);
    expect(columnAt(wave, 0.14)).toBe(1);
    expect(columnAt(wave, clipLength(wave) + 0.01)).toBe(0);
  });
});

describe("looking", () => {
  it("counts sixteen directions clockwise from straight up", () => {
    expect(lookStep(0, 1)).toBe(0);
    expect(lookStep(1, 0)).toBe(4);
    expect(lookStep(0, -1)).toBe(8);
    expect(lookStep(-1, 0)).toBe(12);
    expect(lookStep(1, 1)).toBe(2);
    expect(lookStep(-0.01, 1)).toBe(0);
  });

  it("turns toward a pointer that is away from the face, and back when it comes near", () => {
    const director = createDirector(furina, seeded());
    const right = run(1, (dt) => director.update(dt, { ...rest, pointer: { x: 1, y: 0 }, pointerAge: 0 })).at(
      -1,
    )!;
    expect(right).toMatchObject({ clip: "look", row: 9, col: 4 });
    const left = run(1, (dt) => director.update(dt, { ...rest, pointer: { x: -1, y: 0 }, pointerAge: 0 })).at(
      -1,
    )!;
    expect(left).toMatchObject({ clip: "look", row: 10, col: 4 });
    const near = run(1, (dt) =>
      director.update(dt, { ...rest, pointer: { x: 0.1, y: 0 }, pointerAge: 0 }),
    ).at(-1)!;
    expect(near.clip).toBe("idle");
  });

  it("lets go of a pointer that has stopped, and does not turn while busy with a state", () => {
    const director = createDirector(furina, () => 0.5);
    const stale = run(1, (dt) => director.update(dt, { ...rest, pointer: { x: 1, y: 0 }, pointerAge: 9 })).at(
      -1,
    )!;
    expect(stale.clip).toBe("idle");
    const thinking = run(1, (dt) =>
      director.update(dt, { ...rest, mode: "thinking", pointer: { x: 1, y: 0 }, pointerAge: 0 }),
    );
    expect(clips(thinking)).toEqual(["thinking"]);
  });
});

describe("states and moods", () => {
  it("shows each state's own loop and blinks with its closed-eyes drawing", () => {
    for (const mode of ["idle", "listening", "thinking", "speaking"] as const) {
      const director = createDirector(furina, seeded());
      const frames = run(40, (dt) => director.update(dt, { ...rest, mode }));
      const own = frames.filter((f) => f.clip === mode);
      expect(own.length / frames.length, mode).toBeGreaterThan(0.6);
      expect(new Set(own.map((f) => f.row)), mode).toEqual(new Set([furina.clips[mode].row]));
      expect(
        own.some((f) => f.col === furina.clips[mode].blink),
        mode,
      ).toBe(true);
      expect(new Set(own.map((f) => f.col)).size, mode).toBeGreaterThan(3);
    }
  });

  it("reacts to a new mood once, and to none on its first frame", () => {
    const director = createDirector(furina, () => 0.5);
    expect(director.update(1 / 30, { ...rest, expression: "happy" }).clip).toBe("idle");
    expect(director.update(1 / 30, { ...rest, expression: "sad" }).clip).toBe("fail");
    const after = run(4, (dt) => director.update(dt, { ...rest, expression: "sad" }));
    expect(after.at(-1)!.clip).toBe("idle");
    expect(director.update(1 / 30, { ...rest, expression: "surprised" }).clip).toBe("jump");
  });

  it("plays a gesture through and returns; a nod dips the figure without changing the drawing", () => {
    const director = createDirector(furina, () => 0.5);
    director.play("wave");
    const frames = run(2, (dt) => director.update(dt, rest));
    expect(frames[0].clip).toBe("wave");
    expect(new Set(frames.filter((f) => f.clip === "wave").map((f) => f.col))).toEqual(new Set([0, 1, 2, 3]));
    expect(frames.at(-1)!.clip).toBe("idle");
    director.play("nod");
    const nod = run(1.3, (dt) => director.update(dt, rest));
    expect(clips(nod)).toEqual(["idle"]);
    expect(Math.min(...nod.map((f) => f.lift))).toBeLessThan(-1.5);
    expect(nod.at(-1)!.lift).toBeCloseTo(0, 1);
  });

  it("bobs with the voice while speaking and stands still when silent", () => {
    const director = createDirector(furina, () => 0.5);
    const loud = run(1, (dt) => director.update(dt, { ...rest, mode: "speaking", voice: 0.15 }));
    expect(Math.max(...loud.map((f) => f.lift))).toBeGreaterThan(2);
    const quiet = run(1, (dt) => director.update(dt, rest));
    expect(quiet.at(-1)!.lift).toBeCloseTo(0, 2);
  });
});

describe("carried", () => {
  it("runs the way it is carried, hangs when held still, and lands when set down", () => {
    const director = createDirector(furina, () => 0.5);
    expect(clips(run(0.5, (dt) => director.update(dt, { ...rest, held: true, vx: 600 })))).toEqual([
      "runRight",
    ]);
    expect(run(0.5, (dt) => director.update(dt, { ...rest, held: true, vx: -600 })).at(-1)!.clip).toBe(
      "runLeft",
    );
    // A pause shorter than a third of a second does not break the run.
    expect(director.update(0.1, { ...rest, held: true, vx: 0 }).clip).toBe("runLeft");
    expect(run(1, (dt) => director.update(dt, { ...rest, held: true, vx: 0 })).at(-1)!.clip).toBe("air");
    const down = run(1, (dt) => director.update(dt, rest));
    expect(down[0].clip).toBe("land");
    expect(down.at(-1)!.clip).toBe("idle");
  });
});
