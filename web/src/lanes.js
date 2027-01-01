// The plan of a village as the page draws it: trodden lanes between the quarters, and the green. What each quarter is for
// comes from the engine, see src/constants/plan.rs.

import { FRESH } from "./names.js";

export const [BLOCK_WIDE, BLOCK_DEEP] = [7, 5]; // squares from one lane to the next, along x and along y
export const [WILD, HOMES, FIELDS, GREEN, PENS, GRAVES, CENTER] = Array(7).keys();

/** Calls `each` with every square that lies in a lane in use, or else in a quarter that is for something, with what that is
 * and with how much a lane is walked: most between two quarters or before homes, least along a field that lies alone. */
function planned(quarters, { width, height }, each) {
  const across = Math.ceil(width / BLOCK_WIDE);
  const at = (x, y) => (x < 0 || y < 0 ? WILD : (quarters[y * across + x] ?? WILD));
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const [qx, qy] = [Math.floor(x / BLOCK_WIDE), Math.floor(y / BLOCK_DEEP)];
      const [beside, before] = [x % BLOCK_WIDE === 0, y % BLOCK_DEEP === 0];
      const own = at(qx, qy);
      if (!beside && !before) {
        if (own) each(y * width + x, own, 1);
        continue;
      }
      const sides = [own];
      if (beside) sides.push(at(qx - 1, qy));
      if (before) sides.push(at(qx, qy - 1));
      if (beside && before) sides.push(at(qx - 1, qy - 1));
      const used = sides.filter((what) => what);
      if (used.length) each(y * width + x, LANE, used.length > 1 ? 1 : used[0] === FIELDS ? 0.25 : 0.75);
    }
  }
}
const LANE = -1;

/** How bare the ground is on the green, among homes, and where animals have their place: see Ground.worn. */
const BARE = { [GREEN]: 0.8, [HOMES]: 0.25, [PENS]: 0.6, [CENTER]: 0.7 };
export function bared(quarters, land, each) {
  planned(quarters, land, (t, what) => BARE[what] && each(t, BARE[what]));
}

/** A picture with a pixel for each square: red where a lane is trodden, and how much, green on the green. */
export function pathways(quarters, land) {
  const out = new Uint8Array(land.width * land.height * 4);
  planned(quarters, land, (t, what, walked) => {
    if (land.kind[t] <= FRESH) return;
    if (what === LANE) out[t * 4] = 255 * walked;
    if (what === GREEN) out[t * 4 + 1] = 255;
  });
  return out;
}

/** How a lane looks, for the shader of the ground: a path along the middle of its squares, its edges uneven. */
export const PATH = `
const vec3 TROD = vec3(0.74, 0.6, 0.42);
float path(vec2 p, vec2 u) {
  ivec2 here = ivec2(floor(p));
  float walked = texelFetch(paths, clamp(here, ivec2(0), textureSize(paths, 0) - 1), 0).r; if (walked < 0.1) return 0.0;
  vec2 off = abs(u - 0.5);
  float far = min(here.x % ${BLOCK_WIDE} == 0 ? off.x : 1.0, here.y % ${BLOCK_DEEP} == 0 ? off.y : 1.0);
  float edge = 0.4 + 0.1 * (noise(p * 2.7) - 0.5);
  return walked * (1.0 - smoothstep(edge - 0.07, edge + 0.03, far));
}`;
