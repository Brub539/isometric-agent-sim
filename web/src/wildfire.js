// Fire that got away from people: flames wherever the engine says that a tile is ablaze, by what burns
// there, and the black ground it leaves until grass has come back.

import { HUT } from "./house.js";
import { DAY, FOREST } from "./names.js";
import { chance } from "./theme.js";
import { planted, stands } from "./trees.js";

const CHARRED = 2 * DAY; // ticks for which the ground shows it
const SMALL = [0.34, 0.72]; // height of the flames in tiles, on grass and crops: just lit, and fierce
const TREE = [0.7, 1.5]; // of a burning tree
const ROOF = [0.5, 1.0]; // of burning wood
const LOW = 4; // flames on a tile of grass
/** How fierce a fire looks, from 0 to 1. Grass on its own never makes the hottest. */
export const fierce = (blaze) => Math.min(1, 1.3 * blaze) ** 0.6;
const between = ([a, b], k) => a + (b - a) * k;

/** Which tiles burnt, and how black each still is, from 1 to 0. */
export class Burns {
  constructor() {
    this.last = new Map();
  }

  read(now) {
    now.blaze?.forEach((heat, t) => heat > 0 && this.last.set(t, now.tick));
    now.char = new Map();
    for (const [t, tick] of this.last) {
      const left = 1 - (now.tick - tick) / CHARRED;
      if (left <= 0) this.last.delete(t);
      else now.char.set(t, left);
    }
  }
}

/** Adds the flames on everything ablaze to rows, as fires.js wants them. */
export function spread({ now, land, camera, layout }, rows, few) {
  now.blaze?.forEach((blaze, t) => {
    if (blaze <= 0) return;
    const heat = fierce(blaze);
    const [cx, cy] = land.centre(t);
    if (!camera.sees(cx, cy)) return;
    let k = 0;
    const flame = (x, y, up, size) => {
      rows.add(x, land.at(x, y) + up, y, size * (0.65 + 0.6 * chance(t, 90 + k)), heat, k || few ? -1 : -2, 0.35 + 0.65 * heat, chance(t, 95 + k));
      k++;
    };
    const built = now.home[t] >= 0 && now.strength[now.home[t]] >= HUT;
    const wall = layout.top(t);
    const wood = now.trees?.[t] > 0.05 ? now.trees[t] : 0;
    if (built) for (const [x, y, up] of [[0.3, 0.1, 0.3], [-0.28, -0.2, 0.42], [0, 0.32, 0.12]]) flame(cx + x, cy + y, up, between(ROOF, heat));
    else if (wall > 0) for (const x of [-0.25, 0.25]) flame(cx + x, cy + x * 0.4, wall * 0.6, between(ROOF, heat));
    if (wood) {
      const trees = land.kind[t] === FOREST ? stands(land, t, wood) : [planted(land, t, wood)];
      for (const { at, size } of trees.slice(0, few ? 1 : 3)) flame(...at, 0.05, between(TREE, heat) * Math.min(1, size));
    }
    if (built || (few && k)) return;
    for (let n = 0; n < (few ? 1 : LOW); n++) flame(cx + chance(t, 60 + n) - 0.5, cy + chance(t, 65 + n) - 0.5, 0, between(SMALL, heat));
  });
}
