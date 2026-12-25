// How a body moves while it does something. What it does is to be read from this alone: there are no
// signs over anybody's head.

import { act } from "./names.js";

/**
 * For each act a pose at a moment. `k` counts how often it has been done: its fraction is where in the
 * movement it is. A pose says how far the body leans forward (radians), how low it crouches (0 to 1),
 * and where the left and the right hand are: how far forward and how high, in heights of the body.
 */
const wave = (k) => 0.5 - 0.5 * Math.cos(k * 2 * Math.PI); // 0, 1 and back
const chop = (k) => (k % 1 < 0.6 ? (k % 1) / 0.6 : (1 - (k % 1)) / 0.4) ** 2; // up slowly, down fast

export const IDLE = { lean: 0, crouch: 0, left: [0.04, 0.4], right: [0.04, 0.4] };

const working = (k, low) => ({
  lean: 0.35 + 0.15 * wave(k),
  crouch: low,
  left: [0.4, 0.34],
  right: [0.42, 0.3 + 0.45 * chop(k)],
});

export const POSES = {
  [act("Eat")]: (k) => ({ ...IDLE, lean: 0.08, right: [0.3 + 0.04 * wave(k), 0.36 + 0.24 * wave(k)] }), // eats
  [act("Drink")]: (k) => ({ lean: 0.75 + 0.1 * wave(k), crouch: 0.45, left: [0.42, 0.22], right: [0.42, 0.22] }),
  [act("Take")]: (k) => ({ lean: 0.2 + 0.4 * wave(k), crouch: 0.2, left: [0.36, 0.2 + 0.25 * wave(k)], right: [0.4, 0.45 - 0.3 * wave(k)] }),
  [act("Give")]: () => ({ lean: 0.22, crouch: 0, left: [0.52, 0.52], right: [0.52, 0.52] }), // gives
  [act("Hit")]: (k) => ({ lean: 0.5 * wave(k), crouch: 0, left: [0.15, 0.45], right: [0.1 + 0.6 * wave(k), 0.62] }),
  [act("Break in")]: (k) => ({ lean: 0.15 + 0.55 * chop(k + 0.4), crouch: 0.1, left: [0.2 + 0.3 * chop(k + 0.4), 0.95 - 0.5 * chop(k + 0.4)], right: [0.2 + 0.35 * chop(k + 0.4), 1 - 0.5 * chop(k + 0.4)] }), // breaks a door
  [act("Hunt")]: (k) => ({ lean: 0.7 * wave(k), crouch: 0.15, left: [0.2, 0.4], right: [0.1 + 0.7 * wave(k), 0.7 - 0.4 * wave(k)] }), // hunts
  [act("Tool")]: (k) => working(k, 0.5), // knaps stone
  [act("Fire")]: (k) => ({ ...working(k * 1.5, 0.55), left: [0.4, 0.2], right: [0.4, 0.2 + 0.08 * wave(k * 2)] }),
  [act("Farm")]: (k) => ({ ...working(k * 0.7, 0.3), lean: 0.55 }),
  [act("Build")]: (k) => working(k, 0.05), // builds
  [act("Make arms")]: (k) => working(k, 0.4), // carves a spear
  [act("Make arms", 1)]: (k) => working(k * 0.8, 0.45), // a bow
  [act("Make arms", 2)]: (k) => working(k, 0.5), // a shield
  [act("Fill bucket")]: (k) => ({ lean: 0.8, crouch: 0.35, left: [0.4, 0.16], right: [0.42, 0.12 + 0.1 * wave(k)] }), // draws water
  [act("Make bucket")]: (k) => working(k, 0.45), // hollows it out
  [act("Milk")]: (k) => ({ lean: 0.5, crouch: 0.6, left: [0.42, 0.24 + 0.08 * wave(k * 2)], right: [0.42, 0.24 + 0.08 * wave(k * 2 + 0.5)] }),
  [act("Dung")]: (k) => ({ lean: 0.7, crouch: 0.35, left: [0.4, 0.1 + 0.2 * wave(k)], right: [0.42, 0.1 + 0.2 * wave(k)] }), // gathers it
  [act("Tree")]: (k) => ({ lean: 0.7, crouch: 0.4, left: [0.4, 0.12], right: [0.42, 0.12 + 0.12 * wave(k)] }), // plants one
  [act("Mark")]: (k) => working(k, 0.1), // puts up a post, or takes it down
  [act("Open door")]: () => ({ lean: 0.1, crouch: 0, left: [0.04, 0.4], right: [0.55, 0.55] }),
  [act("Hew")]: (k) => ({ ...working(k, 0), lean: 0.1 + 0.25 * chop(k) }), // cuts wood
  [act("Quarry")]: (k) => working(k, 0.4), // breaks stone
  [act("Lay")]: (k) => ({ ...working(k, 0.35), lean: 0.5 }), // sets a load down in its place
  [act("Hang")]: (k) => working(k, 0.05), // hangs a door
  [act("Raze")]: (k) => ({ ...working(k, 0), lean: 0.1 + 0.3 * chop(k) }), // takes a wall down
  [act("Lay down")]: () => ({ lean: 0.8, crouch: 0.4, left: [0.4, 0.1], right: [0.4, 0.1] }), // lays it all down
};
export const TAKES = { lean: 0.12, crouch: 0, left: [0.44, 0.46], right: [0.44, 0.46] }; // a gift
export const REELS = { lean: -0.45, crouch: 0.1, left: [-0.12, 0.62], right: [-0.12, 0.62] }; // struck
export const STALKS = { lean: 0.32, crouch: 0.2, left: [0.3, 0.42], right: [0.16, 0.78] }; // goes for the home of others
/** Draws a bow: `k`, 0 to 1, how far. */
export const DRAWS = (k) => ({ lean: -0.04, crouch: 0.05, left: [0.56, 0.52], right: [0.44 - 0.36 * k, 0.56] });
/** Swings a bucket forward and tips it: `k` from 0 to 1. */
export const POURS = (k) => ({ lean: 0.25 * wave(k), crouch: 0, left: [0.4, 0.44], right: [0.2 + 0.34 * wave(k), 0.4 + 0.24 * wave(k)] });
/** Climbs over what is in the way: one hand after the other. */
export const CLIMBS = (k) => ({ lean: 0.12, crouch: 0.05, left: [0.34, 0.55 + 0.35 * wave(k)], right: [0.34, 0.9 - 0.35 * wave(k)] });
/** Asleep: they breathe slowly. Whoever lies wet in the open curls up. */
export const SLEEPS = (k, wet) => ({ lean: 0.35 * wet, crouch: 0.5 * wet + 0.22 * wave(k), left: [0.16, 0.42], right: [0.16, 0.42] });
export const CLINGS = { lean: 0.1, crouch: 0.25, left: [0.26, 0.5], right: [0.26, 0.5] }; // carried

/** Between two poses. */
export function between(a, b, k) {
  const go = (from, to) => from + (to - from) * k;
  return {
    lean: go(a.lean, b.lean),
    crouch: go(a.crouch, b.crouch),
    left: [go(a.left[0], b.left[0]), go(a.left[1], b.left[1])],
    right: [go(a.right[0], b.right[0]), go(a.right[1], b.right[1])],
  };
}
