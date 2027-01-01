// The measures of a home, and what all its parts have in common.

import { Model, Rows } from "./gl.js";
import { programs } from "./solids.js";
import { clamp } from "./theme.js";

export const HOME = 20; // numbers for each part of a home
const WINDBREAK = 1; // strength of one that is finished
export const HUT = 2; // strength from which there are walls and a roof
const BEGUN = 1.6; // until then whoever builds a hut still lives behind the windbreak, and that is what one sees
const SOUND = 2.25; // strength of a hut that is finished
export const HOUSE = 3;
const DOORS = [0.7, 3]; // what a sound door bears in a hut and in a house
const HALFWAY = 2.4;
export const LOADS = 12; // of timber or stone in a house: eight for its walls, four for its roof
export const WALLED = 8;
export const LAYER = 0.13; // height of a log, in tiles: three to a load
export const TALL = 6 * LAYER; // the walls of a house
export const WATTLE = { reach: 0.46, tall: 0.42 }; // the walls of a hut, which are round
export const HALF = 0.62; // of the width of a home, in tiles
export const DOOR = 0.2; // and of its door
/** Tiles across and deep that a hut and a house take with their eaves, as they are modelled. */
export const HUT_SPAN = [1.24, 1.24];
export const HOUSE_SPAN = [2 * (HALF + 0.19), 2 * (HALF + 0.15)];

/**
 * What stands on a home's tile, in the steps of the engine: a windbreak, a hut, or a house that is set around
 * the hut load by load. `whole` is the share of its cover that a windbreak or a hut has: what is still to be
 * put up, or worn away. A world that counts no loads has a windbreak up to HUT, a hut up to HALFWAY, then a house.
 */
export function built(now, h) {
  const strength = now.strength[h];
  const step = { screen: false, whole: 1, loads: 0, rocks: 0, bears: 1 };
  if (!now.beams) {
    if (strength < HUT) return { ...step, screen: true, whole: strength / HUT };
    return { ...step, loads: strength < HALFWAY ? 0 : LOADS, bears: strength / HUT };
  }
  if (strength <= WINDBREAK) return { ...step, screen: true, whole: strength / WINDBREAK };
  if (strength < BEGUN) return { ...step, screen: true };
  const [beams, blocks] = [now.beams[h], now.blocks[h]];
  const more = clamp((strength - SOUND) / (HOUSE - SOUND));
  const whole = clamp((strength - WINDBREAK) / (SOUND - WINDBREAK));
  return { ...step, whole, loads: beams + blocks, rocks: blocks, bears: DOORS[0] * whole + (DOORS[1] - DOORS[0]) * more };
}

/** What all parts know: two numbers of their own, how far open and how far tilted. */
export const STATE = `
layout(location = 6) in vec4 state;
layout(location = 8) in vec4 plan; // how much wider, higher and deeper it is than its model
float grown(float index, float have) { return clamp(have - index, 0.0, 1.0); }
void stand(vec3 p, vec3 n) {
  float size = visible(spot.w, 9.0);
  p *= plan.xyz;
  p.x += p.y * state.w;
  settle(p, normalize(n / plan.xyz), size);
}
`;

/** One part of a home, ready to be drawn many times. */
export const kind = (gl, solid, shape, fades = false) => ({
  programs: programs(gl, shape, { fades }),
  model: new Model(gl, solid, HOME),
  rows: new Rows(HOME),
});
