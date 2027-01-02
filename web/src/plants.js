// What grows. The eight looks of plant are small green things that differ by what they bear. How far each
// has grown shows: a shoot, green leaves, and only in the end what it bears. From afar they only make the
// ground greener, see ground.js.

import { FRUIT } from "./food.js";
import { Model, Rows } from "./gl.js";
import { RIDGE, RIDGES, WORKED } from "./plots.js";
import { Solid, around, own, programs } from "./solids.js";
import { chance, clamp, mix } from "./theme.js";
import { ripeness } from "./names.js";

const WIDE = 12;
const NEARBY = 26; // tiles from the eye within which plants are drawn
const CROPS = 95; // and crops
const FEWER = 55; // tiles from which on a bed is drawn with five plants for nine
const FIRST = 0.2; // biomass of the smallest one that is drawn
const GREEN = own();
const DARK = [0.36, 0.55, 0.33];
const PALE = [0.5, 0.66, 0.38];

const [SHOOT, RIPE] = [0.3, [0.55, 0.95]]; // biomass up to which it is a shoot, and between which fruit takes on its colour
const FULL = 1.6; // and of the largest one that was tended well
const [SHOOTS, EARS] = [8, 9]; // the places of shoots and of grain among the models
const [IN_EAR, HEAVY] = [0.5, 10]; // grain from which a crop is drawn with its ears, and with the largest
const [STRAW, GOLD] = [[0.86, 0.72, 0.38], "#e3b341"];
const BEARS = 1; // the part that is fruit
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

/** Two leaves that have just come up. */
function shoot() {
  const solid = new Solid().rod([0, 0, 0], [0, 0.3, 0], [0.05, 0.03], GREEN, { sides: 4, caps: false });
  for (const side of [-1, 1]) {
    solid.rod([0, 0.26, 0], [side * 0.26, 0.46, 0.05 * side], [0.075, 0.01], GREEN, { sides: 4, caps: false });
  }
  return solid;
}

/** Stalks with heavy ears. */
export function ears() {
  const solid = new Solid();
  for (const [x, z] of [...around(5, 0.2), [0, 0]]) {
    solid.rod([x * 0.5, 0, z * 0.5], [x, 0.78, z], [0.022, 0.016], GREEN, { sides: 3, caps: false });
    solid.ball([x * 1.12, 0.86, z * 1.12], [0.05, 0.15, 0.05], GOLD, small);
    leaf(solid, x * 1.5, z * 1.5, 0.4, 0.035);
  }
  solid.mark(GOLD, BEARS);
  return solid;
}

/** Plants sway a little, the higher the more. A crop does not go away in the distance as wild ones do. */
const GROWS = `
layout(location = 6) in vec4 stage; // how ripe its fruit is, whether it is a crop
void main() {
  float reach = stage.y > 0.5 ? ${CROPS}.0 : ${NEARBY}.0;
  float size = spot.w * (1.0 - smoothstep(reach * 0.75, reach, distance(eye, spot.xyz)));
  vec3 p = point;
  p.xz += 0.012 * p.y * p.y * sin(time * 1.4 + spot.xz * 0.7);
  settle(p, facing, size);
  if (part == ${BEARS}.0) tone = mix(dress.rgb * 1.12, tone, stage.x);
}`;

export class Plants {
  constructor(gl) {
    this.programs = programs(gl, GROWS);
    this.kinds = [...LOOKS, shoot].map((grow, k) => {
      if (k === SHOOTS) return { model: new Model(gl, shoot(), WIDE), rows: new Rows(WIDE) };
      const solid = new Solid();
      grow(solid, FRUIT[k]);
      solid.mark(FRUIT[k], BEARS);
      return { model: new Model(gl, solid, WIDE), rows: new Rows(WIDE) };
    });
    this.kinds.push({ model: new Model(gl, ears(), WIDE), rows: new Rows(WIDE) });
  }

  gather({ now, land, camera }, dt, still) {
    if (still) return;
    this.near = camera.now.far < CROPS;
    this.sparse = camera.now.far > FEWER;
    if (!this.near) return;
    this.kinds.forEach(({ rows }) => rows.clear());
    now.plant.forEach((t, f) => {
      const [cx, cy] = land.centre(t);
      if (now.biomass[f] <= 0 || !camera.sees(cx, cy)) return;
      const young = now.biomass[f] < SHOOT;
      const { rows } = this.kinds[young ? SHOOTS : now.look[f]];
      const bears = clamp((now.biomass[f] - RIPE[0]) / (RIPE[1] - RIPE[0]));
      const grain = now.grain?.[f] ?? 0;
      if (grain > IN_EAR) return this.grain(land, t, grain, ripeness(now.tick));
      if (now.beds.has(t)) return this.crop(land, t, now.biomass[f], bears, rows);
      if (now.biomass[f] < FIRST) return;
      const [x, y] = [cx, cy].map((c, k) => c + 0.4 * chance(t, 1 + k) - 0.2);
      const size = 0.28 + 0.34 * clamp((now.biomass[f] - FIRST) / 0.8, 0, 1.6);
      const green = mix(DARK, PALE, chance(t, 3));
      rows.add(x, land.at(x, y), y, size, ...green, chance(t, 4) * 6.28, bears, 0, 0, 0);
    });
    this.kinds.forEach(({ model, rows }) => model.load(rows, camera));
  }

  /** A field in ear: green until late in summer, and then all of it turns to gold in the same days. */
  grain(land, t, grain, ripe) {
    const [cx, cy] = land.centre(t);
    const size = (this.sparse ? 1.2 : 1) * (0.26 + 0.52 * clamp(grain / HEAVY));
    const turned = clamp((ripe - 0.75) / 0.25);
    const { rows } = this.kinds[EARS];
    for (let k = 0; k < 9; k += this.sparse ? 2 : 1) {
      const [x, y] = [cx + ((k % 3) - 1) / 3 + 0.05 * (chance(t, k) - 0.5), cy + RIDGES[(k / 3) | 0]];
      rows.add(x, land.at(x, y) + RIDGE, y, size * (0.88 + 0.24 * chance(t, 40 + k)), ...mix(DARK, STRAW, turned), chance(t, 20 + k) * 6.28, turned, 1, 0, 0);
    }
  }

  /** Whatever somebody looks after stands in rows on the ridges of its bed, see plots.js. */
  crop(land, t, biomass, bears, rows) {
    const [cx, cy] = land.centre(t);
    const size = (this.sparse ? 1.25 : 1) * (0.16 + 0.32 * clamp(biomass / FULL) ** 0.7);
    const green = mix(PALE, DARK, clamp(biomass / 0.9) * 0.8);
    for (let k = 0; k < 9; k += this.sparse ? 2 : 1) {
      const [x, y] = [cx + ((k % 3) - 1) / 3 + 0.05 * (chance(t, k) - 0.5), cy + RIDGES[(k / 3) | 0]];
      rows.add(x, land.at(x, y) + RIDGE, y, size * (0.88 + 0.24 * chance(t, 40 + k)), ...green, chance(t, 20 + k) * 6.28, bears, 1, 0, 0);
    }
  }

  draw(scene) {
    if (!this.near) return;
    (scene.shading ? this.programs.shade : this.programs.lit).use(scene);
    this.kinds.forEach(({ model }) => model.draw(scene));
  }
}
