// How a body moves while it does something. What it does is to be read from this alone: there are no
// signs over anybody's head.

import { MOW, PASS_BUCKET, PROP, ROPES, SET_BUCKET, SET_RAIL, STACK_HAY, act } from "./names.js";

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
  [act("Make")]: (k) => working(k, 0.5), // knaps stone, carves wood
  [act("Fire")]: (k) => ({ ...working(k * 1.5, 0.55), left: [0.4, 0.2], right: [0.4, 0.2 + 0.08 * wave(k * 2)] }),
  [act("Farm")]: (k) => ({ ...working(k * 0.7, 0.3), lean: 0.55 }),
  [act("Build")]: (k) => working(k, 0.05), // builds
  [act("Hew")]: (k) => ({ ...working(k, 0), lean: 0.1 + 0.25 * chop(k) }), // cuts wood, breaks stone
  [act("Child")]: (k) => ({ lean: 0.1 + 0.05 * wave(k), crouch: 0, left: [0.46, 0.4 + 0.04 * wave(k)], right: [0.46, 0.4 + 0.04 * wave(k)] }), // holds the hands of the other
  [act("Store")]: (k) => ({ lean: 0.15 + 0.5 * wave(k), crouch: 0.35 * wave(k), left: [0.42, 0.45 - 0.33 * wave(k)], right: [0.42, 0.45 - 0.33 * wave(k)] }), // puts it by
  [act("Pour")]: (k) => POURS(k),
  [act("Dig")]: (k) => ({ lean: 0.3 + 0.45 * chop(k * 0.8), crouch: 0.2, left: [0.34, 0.36 - 0.12 * chop(k * 0.8)], right: [0.46, 0.55 - 0.45 * chop(k * 0.8)] }), // with a spade
  [PROP]: (k) => ({ lean: 0.3, crouch: 0.15 + 0.15 * chop(k), left: [0.4, 0.75 - 0.35 * chop(k)], right: [0.4, 0.75 - 0.35 * chop(k)] }), // drives a pillar in
  [act("Cut")]: (k) => ({ lean: 0.05 + 0.4 * chop(k), crouch: 0.12, left: [0.36, 0.72 - 0.34 * chop(k)], right: [0.3 + 0.16 * chop(k), 0.86 - 0.5 * chop(k)] }), // swings a pickaxe
  [act("Shore")]: (k) => ({ lean: 0.05, crouch: 0.05, left: [0.36, 0.7 + 0.12 * wave(k)], right: [0.36, 0.7 + 0.12 * wave(k)] }), // wedges a beam under the roof
  [act("Rail")]: (k) => ({ ...working(k, 0.6), lean: 0.5 }), // nails down a rail
  [act("Handle")]: (k) => ({ lean: 0.3 + 0.4 * wave(k), crouch: 0.3 * wave(k), left: [0.4, 0.4 - 0.25 * wave(k)], right: [0.4, 0.4 - 0.25 * wave(k)] }),
  [act("Eat held")]: (k) => ({ ...IDLE, lean: 0.08, right: [0.3 + 0.04 * wave(k), 0.36 + 0.24 * wave(k)] }),
  [act("Set down")]: (k) => ({ lean: 0.3 + 0.4 * wave(k), crouch: 0.3 * wave(k), left: [0.4, 0.4 - 0.25 * wave(k)], right: [0.4, 0.4 - 0.25 * wave(k)] }), // a load, onto the ground
  [SET_BUCKET]: (k) => ({ lean: 0.25 + 0.45 * wave(k), crouch: 0.4 * wave(k), left: [0.3, 0.4 - 0.1 * wave(k)], right: [0.42, 0.42 - 0.26 * wave(k)] }), // a bucket, onto the ground or off it
  [SET_RAIL]: (k) => working(k, 0.15),
  [ROPES]: (k) => ({ lean: 0.3, crouch: 0.05, left: [0.5, 0.4 + 0.1 * wave(k)], right: [0.5, 0.4 + 0.1 * wave(k)] }), // a rope, around a neck or off it
  [MOW]: (k) => ({ lean: 0.55 + 0.1 * wave(k), crouch: 0.3, left: [0.3, 0.16], right: [0.3 + 0.24 * wave(k), 0.16] }), // with a blade, close to the ground
  [STACK_HAY]: (k) => ({ lean: 0.2, crouch: 0.05, left: [0.45, 0.45 + 0.25 * wave(k)], right: [0.45, 0.45 + 0.25 * wave(k)] }),
  [PASS_BUCKET]: () => ({ lean: 0.28, crouch: 0.05, left: [0.5, 0.44], right: [0.58, 0.44] }), // a bucket, to the next one
  [act("Lift")]: (k) => ({ lean: 0.9 - 0.5 * wave(k), crouch: 0.5, left: [0.42, 0.14 + 0.3 * wave(k)], right: [0.42, 0.14 + 0.3 * wave(k)] }), // a body
  [act("Wrap")]: (k) => ({ lean: 0.7 + 0.1 * wave(k), crouch: 0.6, left: [0.36 + 0.1 * wave(k), 0.2], right: [0.46 - 0.1 * wave(k), 0.24] }), // kneels at an animal's body
  [act("Inter")]: (k) => ({ lean: 0.3 + 0.5 * chop(k * 0.7), crouch: 0.3, left: [0.34, 0.34 - 0.14 * chop(k * 0.7)], right: [0.46, 0.55 - 0.48 * chop(k * 0.7)] }), // digs a grave
  [act("Put down")]: (k) => ({ ...working(k, 0.35), lean: 0.5 }), // sets a load down in its place
  [act("Row")]: (k) => ({ lean: 0.16 + 0.22 * Math.sin(k * 2 * Math.PI), crouch: 0.75, left: [0.36 + 0.14 * Math.sin(k * 2 * Math.PI), 0.42 + 0.06 * Math.cos(k * 2 * Math.PI)], right: [0.4 + 0.14 * Math.sin(k * 2 * Math.PI), 0.36 + 0.06 * Math.cos(k * 2 * Math.PI)] }),
  [act("Work on a boat")]: (k) => working(k, 0.35),
  [act("Stow")]: (k) => ({ lean: 0.3 + 0.4 * wave(k), crouch: 0.3 * wave(k), left: [0.45, 0.4 - 0.25 * wave(k)], right: [0.45, 0.4 - 0.25 * wave(k)] }),
  [act("Unstow")]: (k) => ({ lean: 0.7 - 0.4 * wave(k), crouch: 0.3, left: [0.45, 0.15 + 0.25 * wave(k)], right: [0.45, 0.15 + 0.25 * wave(k)] }),
  [act("Hold a rod")]: (k) => ({ lean: 0.06 + 0.05 * wave(k * 0.5), crouch: 0.7, left: [0.36, 0.42], right: [0.42, 0.5 + 0.05 * wave(k * 0.5)] }),
  [act("Cut fish")]: (k) => ({ lean: 0.55, crouch: 0.7, left: [0.36, 0.16], right: [0.42, 0.14 + 0.12 * wave(k * 1.5)] }),
  [act("Dig for bait")]: (k) => ({ lean: 0.6 + 0.25 * chop(k * 0.8), crouch: 0.45, left: [0.36, 0.2], right: [0.44, 0.32 - 0.24 * chop(k * 0.8)] }),
  [act("Make a rod")]: (k) => working(k, 0.55),
  [act("Cut a hole")]: (k) => ({ lean: 0.35 + 0.45 * chop(k * 0.9), crouch: 0.2, left: [0.38, 0.5 - 0.35 * chop(k * 0.9)], right: [0.42, 0.7 - 0.55 * chop(k * 0.9)] }), // in the ice
  [act("Bail")]: (k) => ({ lean: 0.7 - 0.5 * wave(k), crouch: 0.6, left: [0.3, 0.3], right: [0.3 + 0.2 * wave(k), 0.15 + 0.5 * wave(k)] }), // scoops water over the side
};
/** Blows a horn, and beats a log drum. */
export const BLOWS = () => ({ lean: -0.18, crouch: 0, left: [0.3, 0.62], right: [0.3, 0.68] });
export const DRUMS = (k) => ({ lean: 0.2, crouch: 0.05, left: [0.42, 0.42 + 0.3 * wave(2 * k)], right: [0.42, 0.42 + 0.3 * wave(2 * k + 0.5)] });
/** In a boat, with nothing to do but look ahead. */
export const SITS = { lean: -0.04, crouch: 0.8, left: [0.2, 0.3], right: [0.2, 0.3] };
export const TAKES = { lean: 0.12, crouch: 0, left: [0.44, 0.46], right: [0.44, 0.46] }; // a gift
export const REELS = { lean: -0.45, crouch: 0.1, left: [-0.12, 0.62], right: [-0.12, 0.62] }; // struck
export const STALKS = { lean: 0.32, crouch: 0.2, left: [0.3, 0.42], right: [0.16, 0.78] }; // goes for the home of others
/** Draws a bow: `k`, 0 to 1, how far. */
export const DRAWS = (k) => ({ lean: -0.04, crouch: 0.05, left: [0.56, 0.52], right: [0.44 - 0.36 * k, 0.56] });
/** Draws water with a bucket, and milks an animal. */
export const DIPS = (k) => ({ lean: 0.8, crouch: 0.35, left: [0.4, 0.16], right: [0.42, 0.12 + 0.1 * wave(k)] });
export const MILKS = (k) => ({ lean: 0.5, crouch: 0.6, left: [0.42, 0.24 + 0.08 * wave(k * 2)], right: [0.42, 0.24 + 0.08 * wave(k * 2 + 0.5)] });
/** Swings a bucket forward and tips it: `k` from 0 to 1. */
export const POURS = (k) => ({ lean: 0.25 * wave(k), crouch: 0, left: [0.4, 0.44], right: [0.2 + 0.34 * wave(k), 0.4 + 0.24 * wave(k)] });
/** Climbs over what is in the way: one hand after the other. */
export const CLIMBS = (k) => ({ lean: 0.12, crouch: 0.05, left: [0.34, 0.55 + 0.35 * wave(k)], right: [0.34, 0.9 - 0.35 * wave(k)] });
/** Asleep: they breathe slowly. Whoever lies wet in the open curls up. */
export const SLEEPS = (k, wet) => ({ lean: 0.35 * wet, crouch: 0.5 * wet + 0.22 * wave(k), left: [0.16, 0.42], right: [0.16, 0.42] });
export const CLINGS = { lean: 0.1, crouch: 0.25, left: [0.26, 0.5], right: [0.26, 0.5] }; // carried

export const BEARS = { lean: 0.22, crouch: 0.12, left: [0.1, 0.86], right: [0.1, 0.86] }; // a body across the shoulders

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
