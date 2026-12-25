// The measures of a home, and what all its parts have in common.

import { Model, Rows } from "./gl.js";
import { programs } from "./solids.js";

export const HOME = 16; // numbers for each part of a home
export const HUT = 2; // strength from which there are walls and a roof
export const HOUSE = 3;
const HALFWAY = 2.4;
export const LOADS = 12; // of timber or stone in a house: eight for its walls, four for its roof
export const WALLED = 8;
export const LAYER = 0.13; // height of a log, in tiles: three to a load
export const TALL = 6 * LAYER; // the walls of a house
export const WATTLE = { reach: 0.46, tall: 0.42 }; // the walls of a hut, which are round
export const HALF = 0.62; // of the width of a home, in tiles
export const DOOR = 0.2; // and of its door

/**
 * What stands on a home's tile: a windbreak, a hut, or a house that is set around the hut load by load.
 * `worn` is the share of the roof that is gone. A world that counts no loads has a hut up to HALFWAY, then a house.
 */
export function built(now, h) {
  const strength = now.strength[h];
  if (strength < HUT) return { screen: true, loads: 0, rocks: 0, worn: 0 };
  if (now.beams) return { loads: now.beams[h] + now.blocks[h], rocks: now.blocks[h], worn: Math.min(1, HOUSE - strength) };
  return strength < HALFWAY ? { loads: 0, rocks: 0, worn: 0 } : { loads: LOADS, rocks: 0, worn: (HOUSE - strength) / 2 };
}

/** What all parts know: two numbers of their own, how far open and how far tilted. */
export const STATE = `
layout(location = 6) in vec4 state;
float grown(float index, float have) { return clamp(have - index, 0.0, 1.0); }
void stand(vec3 p, vec3 n) {
  float size = visible(spot.w, 9.0);
  p.x += p.y * state.w;
  settle(p, n, size);
}
`;

/** One part of a home, ready to be drawn many times. */
export const kind = (gl, solid, shape, fades = false) => ({
  programs: programs(gl, shape, { fades }),
  model: new Model(gl, solid, HOME),
  rows: new Rows(HOME),
});
