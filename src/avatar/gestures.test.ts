import { describe, expect, it } from "vitest";
import { HOP_LENGTH, hopAt, WAVE_LENGTH, wavePose } from "./gestures";
import { motionAmount } from "./orb";

describe("wave", () => {
  it("starts and ends with the arm down and still", () => {
    for (const t of [0, WAVE_LENGTH]) {
      const p = wavePose(t);
      expect(p.raise).toBeCloseTo(0, 5);
      expect(p.swing).toBeCloseTo(0, 5);
      expect(p.flick).toBeCloseTo(0, 5);
    }
  });

  it("holds the arm up and swings the forearm both ways in the middle", () => {
    const samples = Array.from({ length: 60 }, (_, i) => wavePose(0.6 + i * 0.02));
    expect(Math.min(...samples.map((p) => p.raise))).toBeCloseTo(1, 5);
    expect(Math.max(...samples.map((p) => p.swing))).toBeGreaterThan(0.3);
    expect(Math.min(...samples.map((p) => p.swing))).toBeLessThan(-0.3);
  });
});

describe("hop", () => {
  it("crouches before leaving the floor and is grounded at both ends", () => {
    expect(hopAt(0.1).crouch).toBeGreaterThan(0.5);
    expect(hopAt(0.1).lift).toBe(0);
    for (const t of [0, HOP_LENGTH]) {
      expect(hopAt(t).lift).toBe(0);
      expect(hopAt(t).crouch).toBeCloseTo(0, 5);
    }
  });

  it("has straight legs at the top of the jump", () => {
    const top = hopAt(0.29);
    expect(top.crouch).toBe(0);
    expect(top.air).toBeCloseTo(1, 2);
    expect(top.lift).toBeGreaterThan(0.04);
  });
});

describe("orb motion", () => {
  it("follows the system only when asked to", () => {
    expect(motionAmount("system", true)).toBe(0);
    expect(motionAmount("system", false)).toBe(1);
    expect(motionAmount(undefined, true)).toBe(0);
    expect(motionAmount("lively", true)).toBe(1);
    expect(motionAmount("gentle", true)).toBeGreaterThan(0);
    expect(motionAmount("gentle", true)).toBeLessThan(1);
    expect(motionAmount("still", false)).toBe(0);
  });
});
