// What grows. The eight looks of plant are small green things that differ by what they bear. How far each
// has grown shows: a shoot, green leaves, and only in the end what it bears. From afar they only make the
// ground greener, see ground.js.

import { FRUIT } from "./food.js";
import { Model, Rows } from "./gl.js";
import { RIDGE, RIDGES, WORKED } from "./plots.js";
import { OF_LEAVES, Solid, around, own, programs } from "./solids.js";
import { chance, clamp, mix } from "./theme.js";
import { ripeness } from "./names.js";

const WIDE = 12;
const NEARBY = 26; // tiles from the eye within which plants are drawn
const CROPS = 95; // and crops
const PLAIN = 42; // tiles from which on ears are drawn with less to them
const SHADES = 18; // pixels to a tile from which on plants have shadows
const FEWER = 55; // tiles from which on a bed is drawn with five plants for nine
const FIRST = 0.2; // biomass of the smallest one that is drawn
const GREEN = own("#ffffff", 1, OF_LEAVES);
const SHADED = own("#cfdccb", 1, OF_LEAVES);
const DARK = [0.3, 0.53, 0.3];
const PALE = [0.5, 0.7, 0.34];

const [SHOOT, RIPE] = [0.3, [0.55, 0.95]]; // biomass up to which it is a shoot, and between which fruit takes on its colour
const FULL = 1.6; // and of the largest one that was tended well
const [SHOOTS, EARS] = [8, 9]; // the places of shoots and of grain among the models
const [LEAST, MOST] = [0.2, 0.27]; // size of a crop in ear that has just come into it, and how much more the heaviest have: whoever works there looks out over it
const [IN_EAR, HEAVY] = [0.5, 10]; // grain from which a crop is drawn with its ears, and with the largest
const [STRAW, GOLD] = [[0.86, 0.72, 0.38], "#e3b341"];
const BEARS = 1; // the part that is fruit
const small = { sides: 5, rows: 3 };
/** A blade that bends outward: three triangles, seen from both sides. */
const blade = (solid, x, z, high, wide, colour = GREEN) => {
  const long = Math.hypot(x, z) || 1;
  const [u, v] = [(-z / long) * wide, (x / long) * wide];
  const at = (k, up, w) => [x * k + u * w, high * up, z * k + v * w];
  const [a, b, c, d, tip] = [at(0.15, 0, -0.7), at(0.15, 0, 0.7), at(0.5, 0.62, 1), at(0.5, 0.62, -1), at(1, 1, 0)];
  return solid.face([a, b, c, d], colour).face([d, c, tip], colour);
};
const leaf = blade;
const stem = (solid, x, z, high, wide = 0.022, colour = GREEN) => solid.rod([x * 0.4, 0, z * 0.4], [x, high, z], [wide, wide * 0.7], colour, { sides: 3, caps: false });
const bush = (solid) => {
  around(3, 0.16).forEach(([x, z], k) => solid.clump([x, 0.17, z], [0.19, 0.19, 0.19], SHADED, k * 2.1, { sides: 6, rows: 4 }));
  return solid.clump([0, 0.34, 0], [0.19, 0.18, 0.19], GREEN, 5, { sides: 6, rows: 4 });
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

/** Stalks with heavy ears that nod to all sides. `fine`: for whoever is near. */
export function ears(fine = true) {
  const solid = new Solid();
  const all = fine ? [...around(5, 0.2), [0.02, 0.01]] : around(3, 0.16);
  all.forEach(([x, z], k) => {
    const [high, out] = [0.74 + 0.08 * ((k * 3) % 4) / 3, 1.18];
    const at = (up) => [x * (0.5 + 0.5 * up), high * up, z * (0.5 + 0.5 * up)];
    if (fine) solid.rod(at(0), at(1), [0.02, 0.013], GREEN, { sides: 3, caps: false });
    else solid.face([at(0), [x + 0.02, high, z + 0.02], [x - 0.02, high, z - 0.02]], GREEN);
    // Thick at its foot, and with a beard at its tip.
    const [foot, belly, tip] = [at(0.97), [x * out, high + 0.1, z * out], [x * out * 1.14, high + 0.3, z * out * 1.14]];
    solid.rod(foot, belly, [0.018, fine ? 0.05 : 0.065], GOLD, { sides: fine ? 5 : 3, caps: false }).rod(belly, tip, [fine ? 0.05 : 0.065, 0], GOLD, { sides: fine ? 5 : 3, caps: false });
    if (fine && k % 2) blade(solid, x * 1.7 + 0.02, z * 1.7, 0.44, 0.028, SHADED);
  });
  solid.mark(GOLD, BEARS);
  return solid;
}

/** They bend in the wind, which runs over a field in waves, and away from whoever goes through them: nobody stands in a
 * plant. A crop does not go away in the distance as wild ones do. */
const GROWS = `
layout(location = 6) in vec4 stage; // how ripe its fruit is, whether it is a crop, and how far somebody pushes its top aside
uniform vec2 wind;
void main() {
  float reach = stage.y > 0.5 ? ${CROPS}.0 : ${NEARBY}.0;
  float size = spot.w * (1.0 - smoothstep(reach * 0.75, reach, distance(eye, spot.xyz)));
  vec3 p = point;
  float gust = sin(time * 1.9 - dot(spot.xz, vec2(0.75, 0.5))) * 0.6 + sin(time * 3.1 - spot.x * 1.3 + spot.z * 0.4) * 0.4;
  p.xz += p.y * p.y * (spin(wind, -dress.w) * (0.1 + 0.14 * gust) + 0.03 * sin(time * 1.7 + spot.xz * 4.0));
  float pushed = length(stage.zw) / max(spot.w, 0.01);
  p.xz += spin(stage.zw, -dress.w) / max(spot.w, 0.01) * min(1.0, p.y * 1.3);
  p.y *= 1.0 - min(0.86, 0.8 * pushed);
  settle(p, facing, size);
  if (part == ${BEARS}.0) tone = mix(dress.rgb * 1.12, tone, stage.x);
}`;
const NOT = [0, 0];
const UNDER = 0.46; // tiles from the middle of a stack of hay, for each of its size, within which nothing is seen to grow
const PUSHES = 0.13; // tiles from the side of a body within which plants give way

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
    const model = new Model(gl, ears(), WIDE);
    this.kinds.push({ model, far: new Model(gl, ears(false), WIDE, model), rows: new Rows(WIDE) });
  }

  gather({ now, land, camera, room, treads, stacks }, dt, still) {
    if (still) return;
    Object.assign(this, { room, treads, stacks: new Map((stacks ?? []).map(({ at: [x, y], size }) => [land.tile(x, y), [x, y, UNDER * size]])), plain: camera.now.far > PLAIN });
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
      const [x, y] = room.aside(...[cx, cy].map((c, k) => c + 0.4 * chance(t, 1 + k) - 0.2), 0.2);
      const size = 0.28 + 0.34 * clamp((now.biomass[f] - FIRST) / 0.8, 0, 1.6);
      const green = mix(DARK, PALE, chance(t, 3));
      rows.add(x, land.at(x, y), y, size, ...green, chance(t, 4) * 6.28, bears, 0, ...this.gives(t, x, y));
    });
    this.kinds.forEach(({ model, rows }) => model.load(rows, camera));
  }

  /** Whether a stack of hay stands on a point of tile t. */
  covered(t, x, y) {
    const stack = this.stacks.get(t);
    return stack && Math.hypot(x - stack[0], y - stack[1]) < stack[2];
  }

  /** How far the top of a plant at a point is pushed aside by those who stand or go there, along x and y. */
  gives(t, x, y) {
    const all = this.treads?.get(t);
    if (!all) return NOT;
    let [u, v] = NOT;
    for (let k = 0; k < all.length; k += 3) {
      const [dx, dy] = [x - all[k], y - all[k + 1]];
      const reach = all[k + 2] + PUSHES;
      const far = Math.hypot(dx, dy);
      if (far >= reach) continue;
      const by = (1.9 * (reach - far)) / (far || 1);
      u += dx * by;
      v += dy * by;
    }
    const most = Math.hypot(u, v) / 0.6;
    return most > 1 ? [u / most, v / most] : [u, v];
  }

  /** A field in ear: green until late in summer, and then all of it turns to gold in the same days. */
  grain(land, t, grain, ripe) {
    const [cx, cy] = land.centre(t);
    const size = (this.sparse ? 1.25 : 1) * (LEAST + MOST * clamp(grain / HEAVY));
    const turned = clamp((ripe - 0.75) / 0.25);
    const { rows } = this.kinds[EARS];
    for (let k = 0; k < 9; k += this.sparse ? 2 : 1) {
      const [x, y] = [cx + ((k % 3) - 1) / 3.2 + 0.05 * (chance(t, k) - 0.5), cy + RIDGES[(k / 3) | 0]];
      if (this.room.far(x, y) < 0.1 || this.room.blocks(x, y, 0.03) || this.covered(t, x, y)) continue; // a gap for whoever goes around the house or in
      rows.add(x, land.at(x, y) + RIDGE, y, size * (0.88 + 0.24 * chance(t, 40 + k)), ...mix(DARK, STRAW, turned), chance(t, 20 + k) * 6.28, turned, 1, ...this.gives(t, x, y));
    }
  }

  /** Whatever somebody looks after stands in rows on the ridges of its bed, see plots.js. */
  crop(land, t, biomass, bears, rows) {
    const [cx, cy] = land.centre(t);
    const size = (this.sparse ? 1.25 : 1) * (0.16 + 0.32 * clamp(biomass / FULL) ** 0.7);
    const green = mix(PALE, DARK, clamp(biomass / 0.9) * 0.8);
    for (let k = 0; k < 9; k += this.sparse ? 2 : 1) {
      const [x, y] = [cx + ((k % 3) - 1) / 3.2 + 0.05 * (chance(t, k) - 0.5), cy + RIDGES[(k / 3) | 0]];
      if (this.room.far(x, y) < 0.1 || this.room.blocks(x, y, 0.03) || this.covered(t, x, y)) continue; // a gap for whoever goes around the house or in
      rows.add(x, land.at(x, y) + RIDGE, y, size * (0.88 + 0.24 * chance(t, 40 + k)), ...green, chance(t, 20 + k) * 6.28, bears, 1, ...this.gives(t, x, y));
    }
  }

  draw(scene) {
    if (!this.near || (scene.shading && scene.near < SHADES)) return;
    (scene.shading ? this.programs.shade : this.programs.lit).use(scene);
    this.kinds.forEach(({ model, far }) => (far && (this.plain || scene.shading) ? far : model).draw(scene));
  }
}
