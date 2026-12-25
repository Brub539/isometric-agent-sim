// What grows. The eight looks of plant are small green things that differ by what they bear. From afar
// they only make the ground greener, see ground.js.

import { FRUIT } from "./food.js";
import { Model, Rows } from "./gl.js";
import { COPY, STANDING, Solid, around, own, programs } from "./solids.js";
import { chance, clamp, mix } from "./theme.js";

const NEARBY = 26; // tiles from the eye within which plants are drawn
export const TENDED = 0.08; // care from which a plant is part of a garden
const FIRST = 0.2; // biomass of the smallest one that is drawn
const GREEN = own();
const DARK = [0.36, 0.55, 0.33];
const PALE = [0.5, 0.66, 0.38];

const small = { sides: 5, rows: 3 };
const leaf = (solid, x, z, high, wide, colour = GREEN) =>
  solid.rod([x * 0.2, 0, z * 0.2], [x, high, z], [wide, 0.01], colour, { sides: 3, caps: false });
const stem = (solid, x, z, high) =>
  solid.rod([x * 0.4, 0, z * 0.4], [x, high, z], [0.03, 0.02], GREEN, { sides: 3, caps: false });
const bush = (solid) => {
  const round = { sides: 6, rows: 3 };
  for (const [x, z] of around(3, 0.17)) solid.ball([x, 0.18, z], [0.2, 0.19, 0.2], GREEN, round);
  return solid.ball([0, 0.36, 0], [0.2, 0.2, 0.2], GREEN, round);
};

/** How each look grows, with its fruit in a colour of its own. */
const LOOKS = [
  (s, fruit) => {
    bush(s);
    for (const [x, z] of around(4, 0.29, 0.5)) s.ball([x, 0.3, z], [0.06, 0.06, 0.06], fruit, small);
    s.ball([0.05, 0.55, 0.05], [0.06, 0.06, 0.06], fruit, small);
  },
  (s, fruit) => {
    for (const [x, z] of around(3, 0.17)) {
      stem(s, x, z, 0.42);
      s.ball([x, 0.46, z], [0.09, 0.12, 0.09], fruit, small);
    }
  },
  (s, fruit) => {
    for (const [x, z] of around(5, 0.2)) leaf(s, x, z, 0.24, 0.07);
    s.rod([0, 0, 0], [0, 0.62, 0], [0.13, 0], fruit, { sides: 6 });
  },
  (s, fruit) => {
    for (const [x, z, high] of [[-0.12, 0.05, 0.22], [0.12, -0.05, 0.34]]) {
      s.rod([x, 0, z], [x, high, z], [0.05, 0.04], "#e8dfd0", { sides: 5, caps: false });
      s.ball([x, high - 0.03, z], [0.16, 0.14, 0.16], fruit, { sides: 7, rows: 2, to: 0.55 });
    }
  },
  (s, fruit) => {
    for (const [x, z] of around(6, 0.24)) leaf(s, x, z, 0.42, 0.05);
    for (const [x, z] of around(3, 0.1)) s.ball([x, 0.44, z], [0.035, 0.12, 0.035], fruit, small);
  },
  (s, fruit) => {
    for (const [x, z] of around(6, 0.28)) leaf(s, x, z, 0.16, 0.07);
    for (const [x, z] of around(5, 0.13, 0.3)) leaf(s, x, z, 0.34, 0.06, fruit);
  },
  (s, fruit) => {
    for (const [x, z] of around(4, 0.17)) {
      stem(s, x, z, 0.38);
      s.ball([x, 0.4, z], [0.1, 0.045, 0.1], fruit, { sides: 6, rows: 2 });
      s.ball([x, 0.43, z], [0.035, 0.03, 0.035], "#e9b53c", { sides: 4, rows: 2 });
    }
  },
  (s, fruit) => {
    for (const [x, z] of around(5, 0.25)) leaf(s, x, z, 0.2, 0.08);
    for (const [x, z] of around(3, 0.09, 1)) s.ball([x, 0.14, z], [0.09, 0.1, 0.09], fruit, small);
  },
];

export class Plants {
  constructor(gl) {
    this.programs = programs(gl, STANDING);
    this.kinds = LOOKS.map((grow, k) => {
      const solid = new Solid();
      grow(solid, FRUIT[k]);
      return { model: new Model(gl, solid, COPY), rows: new Rows(COPY) };
    });
  }

  gather({ now, land, camera }) {
    this.near = camera.now.far < NEARBY * 1.3;
    if (!this.near) return;
    this.kinds.forEach(({ rows }) => rows.clear());
    for (let f = 0; f < now.plant.length; f++) {
      if (now.biomass[f] < FIRST) continue;
      const t = now.plant[f];
      const [x, y] = land.centre(t).map((c, k) => c + 0.4 * chance(t, 1 + k) - 0.2);
      if (!camera.sees(x, y)) continue;
      if (now.care[f] > TENDED) {
        this.crop(land, t, now.biomass[f], this.kinds[now.look[f]].rows);
        continue;
      }
      const size = 0.28 + 0.34 * clamp((now.biomass[f] - FIRST) / 0.8, 0, 1.6);
      const green = mix(DARK, PALE, chance(t, 3));
      this.kinds[now.look[f]].rows.add(x, land.at(x, y), y, size, ...green, chance(t, 4) * 6.28);
    }
    this.kinds.forEach(({ model, rows }) => model.load(rows));
  }

  /** Whatever somebody tends stands in rows, on the ridges that works.js draws, and is seen from afar. */
  crop(land, t, biomass, rows) {
    const [cx, cy] = land.centre(t);
    const size = 0.2 + 0.16 * clamp((biomass - FIRST) / 0.8, 0, 2.2);
    for (let k = 0; k < 8; k++) {
      const [x, y] = [cx + (k % 2) * 0.5 - 0.25 + 0.06 * chance(t, k), cy + (k >> 1) * 0.25 - 0.375];
      rows.add(x, land.at(x, y) + 0.04, y, -size, ...DARK.map((c, j) => (c + PALE[j]) / 2), chance(t, 20 + k) * 6.28);
    }
  }

  draw(scene) {
    if (!this.near) return;
    const program = scene.shading ? this.programs.shade : this.programs.lit;
    program.use({ ...scene, sway: 0.4, nearby: NEARBY, clearing: [0, 0, 1, 0] });
    this.kinds.forEach(({ model }) => model.draw());
  }
}
