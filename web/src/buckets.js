// Buckets that somebody set down: by the wall of a home, on both sides of its door, or in the open, with as much water in
// them as the engine says. Also the shape of a bucket, which people.js puts into hands.

import { Model, Rows } from "./gl.js";
import { Solid, programs } from "./solids.js";
import { GROWN } from "./measures.js";
import { chance } from "./theme.js";

const WIDE = 12; // in fours, as models read them
const HIGH = 0.245; // of the bucket below its handle
const BESIDE = [0.38, 0.52, -0.38, -0.52, 0.66, -0.66]; // tiles from the middle of the door, for one after the other
const WATER = 1;

/** A bucket that hangs from its handle at 0. */
export function pail(solid) {
  const sides = 9;
  solid.rod([0, -0.24, 0], [0, -0.03, 0], [0.1, 0.13], "#a57c52", { sides, caps: false });
  solid.rod([0, -0.03, 0], [0, -0.23, 0], [0.12, 0.095], "#6f5238", { sides, caps: false }); // its inside
  solid.rod([0, -0.245, 0], [0, -0.225, 0], [0.1, 0.1], "#80593a", { sides });
  for (const y of [-0.19, -0.08]) solid.rod([0, y, 0], [0, y + 0.025, 0], [0.112 + 0.13 * (y + 0.19), 0.115 + 0.13 * (y + 0.19)], "#6d4e34", { sides, caps: false });
  for (const x of [-1, 1]) solid.rod([x * 0.125, -0.04, 0], [0, 0.04, 0], [0.012, 0.012], "#6d4e34", { sides: 4, caps: false });
  return solid;
}

export function pailWater(solid) {
  return solid.rod([0, -0.01, 0], [0, 0, 0], [0.115, 0.115], "#5fb0cf", { sides: 9 });
}

const SHAPE = `
layout(location = 6) in float full;
void main() {
  vec3 p = point, n = facing;
  if (part == ${WATER}.0) p = full > 0.03 ? vec3(p.x * (0.8 + 0.2 * full), mix(-0.2, -0.05, full), p.z * (0.8 + 0.2 * full)) : vec3(0);
  p.y += ${HIGH};
  settle(p, n, visible(spot.w, 3.0));
}`;

export class Buckets {
  constructor(gl) {
    this.programs = programs(gl, SHAPE);
    this.model = new Model(gl, pailWater(pail(new Solid()).part(WATER)), WIDE);
    this.rows = new Rows(WIDE);
  }

  gather(view, dt, still) {
    const { now, land, camera, layout } = view;
    if (still && this.seen === now) return;
    this.seen = now;
    this.rows.clear();
    const { tile = [], sound, water } = now.buckets ?? {};
    const there = new Map();
    for (let k = 0; k < tile.length; k++) {
      if (sound[k] <= 0) continue;
      const t = tile[k];
      const n = there.get(t) ?? 0;
      there.set(t, n + 1);
      const [x, y] = spot(view, t, n);
      if (camera.sees(x, y)) this.rows.add(x, land.at(x, y) + layout.deck(land.tile(x, y)), y, GROWN, 1, 1, 1, chance(t, 50 + n) * 6, water[k], 0, 0, 0);
    }
    this.model.load(this.rows, camera);
  }

  draw(scene) {
    if (!this.model.copies) return;
    (scene.shading ? this.programs.shade : this.programs.lit).use(scene);
    this.model.draw(scene);
  }
}

/** Where the n-th bucket on tile t stands. */
export function spot({ land, now, room }, t, n) {
  if (now.home[t] < 0) {
    const [x, y] = room.clear(...land.centre(t), 0.25);
    const turn = 2.4 * n + chance(t, 41) * 6.28;
    const far = 0.12 + 0.09 * Math.min(n, 3);
    return [x + far * Math.sin(turn), y + far * Math.cos(turn)];
  }
  const [x, y] = land.place(t);
  const way = land.outlook(t);
  const { wide = 1, deep = 1 } = land.stands.get(t) ?? {};
  const out = 0.5 * Math.max(wide, deep) + 0.1;
  const side = BESIDE[n % BESIDE.length] * (Math.max(wide, deep) > 1 ? 1.3 : 1);
  return [x + out * Math.sin(way) + side * Math.cos(way), y + out * Math.cos(way) - side * Math.sin(way)];
}
