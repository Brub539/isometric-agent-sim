// Small things that grow and lie about where nobody works, walks or lives: tufts of grass, flowers, ferns, pebbles,
// mushrooms. They mean nothing. They only keep the ground from looking like a board, and only near by.

import { Model, Rows } from "./gl.js";
import { FOREST, GRASS, MARSH, ROCK, SAND } from "./names.js";
import { COPY, OF_LEAVES, OF_STONE, Solid, made, own, programs } from "./solids.js";
import { chance } from "./theme.js";

const REACH = 46; // tiles of distance to the eye up to which they are drawn
const [TUFT, FLOWERS, PEBBLES, FERN, MUSHROOMS, STRAWS] = Array(6).keys();
/** What may lie on each ground, how often, and how many at most on a tile. */
const GROWS = {
  [GRASS]: { all: [TUFT, TUFT, TUFT, TUFT, FLOWERS, PEBBLES], most: 3 },
  [FOREST]: { all: [TUFT, FERN, FERN, MUSHROOMS, TUFT, PEBBLES], most: 3 },
  [MARSH]: { all: [TUFT, FERN, TUFT], most: 3 },
  [SAND]: { all: [STRAWS, PEBBLES, STRAWS, PEBBLES], most: 1 },
  [ROCK]: { all: [PEBBLES], most: 1 },
};
const PETALS = [[1, 0.98, 0.94], [1, 0.83, 0.32], [0.94, 0.55, 0.62], [0.72, 0.62, 0.95], [0.55, 0.72, 0.98]];
const GREEN = own("#ffffff", 1, OF_LEAVES);

/** Blades that stand in a ring and bend outward. Each is two triangles, seen from both sides. */
function blades(solid, n, out, high, wide, colour) {
  for (let k = 0; k < n; k++) {
    const a = k * 2.4;
    const [s, c, far, up] = [Math.sin(a), Math.cos(a), out * (0.55 + 0.45 * ((k * 5) % 7) / 7), high * (0.7 + 0.3 * ((k * 3) % 5) / 5)];
    const at = (r, y, w) => [r * s + w * c, y, r * c - w * s];
    solid.face([at(0.02, 0, -wide), at(0.02, 0, wide), at(far * 0.55, up * 0.7, 0), at(far, up, 0)], colour);
  }
  return solid;
}

const MODELS = {
  [TUFT]: () => blades(new Solid(), 7, 0.13, 0.19, 0.017, GREEN),
  [STRAWS]: () => blades(new Solid(), 6, 0.1, 0.22, 0.01, own("#ffffff", 1)),
  [FERN]: () => blades(new Solid(), 6, 0.2, 0.13, 0.045, GREEN),
  [FLOWERS]() {
    const solid = blades(new Solid(), 4, 0.09, 0.1, 0.016, made("#7fae55", OF_LEAVES));
    for (const [x, z, y] of [[0, 0.03, 0.17], [0.09, -0.04, 0.13], [-0.08, -0.05, 0.15]]) {
      solid.rod([x * 0.4, 0, z * 0.4], [x, y, z], [0.007, 0.006], "#6f9a4a", { sides: 3, caps: false });
      solid.turned([[0.012, y - 0.005], [0.042, y + 0.012], [0, y + 0.014]], own(), { sides: 5, off: [x, z] }).ball([x, y + 0.016, z], [0.014, 0.01, 0.014], "#f2c04a", { sides: 4, rows: 2 });
    }
    return solid;
  },
  [PEBBLES]() {
    const solid = new Solid();
    [[0, 0, 0.065], [0.1, 0.05, 0.04], [-0.05, 0.09, 0.032]].forEach(([x, z, r], k) => solid.clump([x, r * 0.25, z], [r, r * 0.65, r * 0.85], made(["#b5b0a6", "#a29d95", "#c6c1b6"][k], OF_STONE), k * 2 + 1, { sides: 5, rows: 3, rough: 0.2 }));
    return solid;
  },
  [MUSHROOMS]() {
    const solid = new Solid();
    for (const [x, z, s] of [[0, 0, 1], [0.07, 0.04, 0.7], [-0.03, 0.08, 0.55]]) {
      solid.turned([[0.016 * s, 0], [0.012 * s, 0.07 * s]], "#efe4cf", { sides: 5, off: [x, z] });
      solid.turned([[0.02 * s, 0.062 * s], [0.05 * s, 0.07 * s], [0.035 * s, 0.1 * s], [0, 0.115 * s]], "#c9553f", { sides: 7, off: [x, z] });
    }
    return solid;
  },
};

/** They take the colour of the ground they stand on, a little fresher, and snow covers them. */
const SHAPE = `
uniform sampler2D ground;
uniform vec2 size, wind;
void main() {
  vec4 below = texture(ground, spot.xz / size);
  float there = (1.0 - smoothstep(${REACH * 0.7}, ${REACH}.0, distance(eye, spot.xyz))) * (1.0 - smoothstep(0.25, 0.6, below.a));
  vec3 p = point;
  p.xz += p.y * p.y * 3.0 * (spin(wind, -dress.w) * (0.25 + 0.3 * sin(time * 2.0 - dot(spot.xz, vec2(0.75, 0.5)))) + 0.1 * sin(time * 1.6 + spot.xz * 5.0));
  settle(p, facing, spot.w * there);
  if (dress.r < 0.0 && share() > 0.5) tone = below.rgb * vec3(0.86, 1.06, 0.72) * (0.75 + 1.9 * p.y) * (0.5 - 0.5 * dress.r);
  open = 1.0;
}`;

export class Turf {
  constructor(gl) {
    this.programs = programs(gl, SHAPE);
    this.kinds = Object.values(MODELS).map((solid) => ({ model: new Model(gl, solid(), COPY), rows: new Rows(COPY) }));
  }

  gather({ now, land, camera, room, lanes, spares }, dt, still) {
    this.near = camera.now.far < REACH * spares * spares;
    if (!this.near || still) return;
    if (this.land !== land) Object.assign(this, { land, known: new Map() });
    for (const { rows } of this.kinds) rows.clear();
    const { width: w, height: h } = land;
    const { x, y, far } = camera.now;
    const reach = Math.ceil(Math.min(REACH, far * 0.75));
    for (let v = Math.max(0, Math.floor(y - reach)); v < Math.min(h, y + reach); v++)
      for (let u = Math.max(0, Math.floor(x - reach)); u < Math.min(w, x + reach); u++) {
        const t = v * w + u;
        if (!GROWS[land.kind[t]] || now.beds.has(t) || lanes?.[t * 4] || now.home[t] >= 0 || now.worn?.[t] > 0.3 || !camera.shows(u + 0.5, land.tops[t], v + 0.5, 1)) continue;
        for (const [kind, a, b, size, turn, colour] of this.on(t)) {
          if (room.far(a, b) < 0.06) continue;
          this.kinds[kind].rows.add(a, land.at(a, b), b, size, ...colour, turn);
        }
      }
    for (const { model, rows } of this.kinds) model.load(rows);
  }

  /** What lies on tile t, always the same: which kind, where, how large, turned by how much, in which colour. */
  on(t) {
    const known = this.known.get(t);
    if (known) return known;
    const { land } = this;
    const { all, most } = GROWS[land.kind[t]];
    const [cx, cy] = land.centre(t);
    const list = [];
    // Meadows and bare places: it grows in patches.
    const thick = chance(((t % land.width) / 4) | 0, 77 + (((t / land.width) / 4) | 0));
    const n = Math.round(most * (0.25 + 0.95 * thick) * (0.5 + chance(t, 170)));
    for (let k = 0; k < n; k++) {
      const kind = all[Math.floor(chance(t, 180 + k) * all.length)];
      const shade = -0.8 - 0.4 * chance(t, 220 + k);
      const colour = kind === FLOWERS ? PETALS[Math.floor(chance((t / 5) | 0, 230) * PETALS.length)] : [shade, shade, shade];
      list.push([kind, cx + 0.92 * (chance(t, 190 + k) - 0.5), cy + 0.92 * (chance(t, 200 + k) - 0.5), 0.8 + 0.6 * chance(t, 210 + k), chance(t, 240 + k) * 6.28, colour]);
    }
    this.known.set(t, list);
    return list;
  }

  draw(scene) {
    if (!this.near || scene.shading) return; // too small for shadows that anybody would miss
    this.programs.lit.use({ ...scene, snowy: 0 });
    for (const { model } of this.kinds) model.draw(scene);
  }
}
