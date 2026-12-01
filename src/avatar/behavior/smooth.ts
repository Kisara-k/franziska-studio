// Small numeric helpers shared by the character's behaviors. Everything here is a pure
// function of its arguments, so motion built on it does not depend on the frame rate.

export const clamp = (x: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, x));
export const clamp01 = (x: number) => clamp(x, 0, 1);

/** Eases 0 to 1 with no speed at either end. */
export const smooth = (x: number) => {
  const c = clamp01(x);
  return c * c * (3 - 2 * c);
};

/** Moves `current` toward `target`, covering the same share of the way per second at any frame rate. */
export const damp = (current: number, target: number, rate: number, dt: number) =>
  current + (target - current) * (1 - Math.exp(-rate * dt));

/** A source of numbers from 0 (included) to 1 (excluded); `Math.random` in the app, a fixed sequence in tests. */
export type Rand = () => number;

export const between = (rand: Rand, lo: number, hi: number) => lo + rand() * (hi - lo);

export interface Spring {
  value: number;
  velocity: number;
}

export const spring = (value = 0): Spring => ({ value, velocity: 0 });

/**
 * Advances a critically damped spring toward `target`: it starts gently, never overshoots
 * from rest and settles in about `5 / omega` seconds. The step is exact, so any `dt` is stable.
 */
export function springTo(s: Spring, target: number, omega: number, dt: number): number {
  const x = s.value - target;
  const e = Math.exp(-omega * dt);
  const c = s.velocity + omega * x;
  s.value = target + (x + c * dt) * e;
  s.velocity = (s.velocity - c * omega * dt) * e;
  return s.value;
}

/** Whether a spring is still visibly moving toward `target`. */
export const moving = (s: Spring, target: number, tolerance = 0.002) =>
  Math.abs(s.value - target) > tolerance || Math.abs(s.velocity) > tolerance * 4;
