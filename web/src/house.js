// The measures of a home, and what all its parts have in common.

import { Model, Rows } from "./gl.js";
import { programs } from "./solids.js";

export const HOME = 16; // numbers for each part of a home
export const HUT = 2; // strength from which there are walls and a roof
export const HOUSE = 3;
export const LAYERS = 4; // of logs in a full wall
export const LAYER = 0.145; // height of one, in tiles
export const HALF = 0.62; // of the width of a home, in tiles
export const DOOR = 0.2; // and of its door

/** What all parts know: how high or strong, how worn, how far open and how far tilted. */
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
