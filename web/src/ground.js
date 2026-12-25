// What the ground looks like, tile by tile: its colour, its snow, the glow of fires, water and ice.
// Two small pictures with one pixel a tile hold it all; the graphics card blends between the pixels.

import { heat, lives } from "./fires.js";
import { Picture } from "./gl.js";
import { snow } from "./land.js";
import { FOREST, FRESH, GRASS, MARSH, ROCK, SAND, SEA, SNOW } from "./names.js";
import { TENDED } from "./plants.js";
import { clamp, rgb } from "./theme.js";

const COLOURS = {
  [SEA]: "#e3d6ae", // its floor
  [FRESH]: "#c9bd97",
  [SAND]: "#eadbb2",
  [GRASS]: "#a6c784",
  [FOREST]: "#86b077",
  [MARSH]: "#9dbd8c",
  [ROCK]: "#bfbcb4",
  [SNOW]: "#f3f6f7",
};
const DRY = rgb("#d6cb93");
const LUSH = rgb("#6fa564");
const TRODDEN = rgb("#c9ad82"); // earth around a home
const WORN = [0.85, 0.75, 0.45, 0.15]; // how trodden it is, by how many tiles away the home is
const LIVING = [GRASS, FOREST, MARSH]; // turn yellow in a drought
const BLEND = 2; // tiles around that a colour leans towards
const REPAINT = 40; // ticks after which the ground is coloured anew
const SHINES = [2, 4]; // tiles that a fire lights up, the smallest and the largest
const BEHIND_WALLS = 0.45; // share of its light that comes out of a home
const EBB = 0.3; // of DROP: how far a pool falls before its last tile is dry
export const DROP = 0.6; // tiles that the surface of a dry pool lies below its banks

export class Ground {
  constructor(gl, land) {
    this.land = land;
    const { width, height } = land;
    this.colours = new Picture(gl, 0, width, height);
    this.state = new Picture(gl, 1, width, height);
    this.painted = -Infinity;
    this.bare = Array.from(land.kind, (kind) => rgb(COLOURS[kind]));
    this.pixels = new Uint8Array(width * height * 4);
    this.marks = new Uint8Array(width * height * 4);
  }

  /** `now`: what was read of the world. `mean`: C at the shore on these days. */
  look(now, mean) {
    this.mark(now);
    if (Math.abs(now.tick - this.painted) < REPAINT) return;
    this.painted = now.tick;
    this.paint(now, mean);
    this.fresh = true;
  }

  /** Every tile a little like its neighbours, so that one ground passes into the next. */
  paint(now, mean) {
    const { land, bare, pixels } = this;
    const growth = new Float32Array(bare.length);
    const tilled = new Set();
    now.plant.forEach((t, k) => {
      growth[t] = clamp(now.biomass[k] - 0.12);
      if (now.biomass[k] > 0 && now.care[k] > TENDED) tilled.add(t);
    });
    const worn = this.worn(now);
    const own = [0, 1, 2].map(() => new Float32Array(bare.length));
    bare.forEach((colour, t) => {
      const living = LIVING.includes(land.kind[t]);
      const moist = living ? Math.min(1, 0.35 + now.moist[t] * 1.4) : 1;
      for (let k = 0; k < 3; k++) own[k][t] = DRY[k] + (colour[k] - DRY[k]) * moist;
    });
    const around = own.map((channel) => this.blur(channel));
    const green = this.blur(growth);
    bare.forEach((_, t) => {
      const lush = land.kind[t] > SAND ? Math.min(0.45, 0.9 * green[t]) : 0;
      const trodden = Math.max(worn[t], tilled.has(t) ? 0.6 : 0);
      for (let k = 0; k < 3; k++) {
        let c = own[k][t] * 0.4 + around[k][t] * 0.6;
        c += (LUSH[k] - c) * lush;
        pixels[t * 4 + k] = c + (TRODDEN[k] - c) * trodden;
      }
      pixels[t * 4 + 3] = land.kind[t] > FRESH ? 242 * snow(land.warmth[t], mean) : 0;
    });
    this.colours.load(pixels);
  }

  /** The earth around homes, where everybody walks: it makes a clearing of a camp. */
  worn(now) {
    const { width, kind } = this.land;
    const worn = new Float32Array(kind.length);
    const reach = WORN.length - 1;
    now.house.forEach((home, h) => {
      if (now.strength[h] <= 0) return;
      for (let y = -reach; y <= reach; y++)
        for (let x = -reach; x <= reach; x++) {
          const [t, far] = [home + y * width + x, Math.round(Math.hypot(x, y))];
          if (far <= reach && kind[t] > FRESH) worn[t] = Math.max(worn[t], WORN[far]);
        }
    });
    return worn;
  }

  /** The mean over the square around each tile: first along the rows, then along the columns. */
  blur(channel) {
    const { width: w, height: h } = this.land;
    const pass = (from, step, place, end) =>
      from.map((_, t) => {
        const at = place(t);
        const low = Math.max(-BLEND, -at);
        const high = Math.min(BLEND, end - 1 - at);
        let sum = 0;
        for (let k = low; k <= high; k++) sum += from[t + k * step];
        return sum / (high - low + 1);
      });
    const rows = pass(channel, 1, (t) => t % w, w);
    return pass(rows, w, (t) => (t / w) | 0, h);
  }

  /** What may change with every tick. */
  mark(now) {
    const { marks } = this;
    const { width: w, height: h } = this.land;
    marks.fill(0);
    for (let t = 0; t < now.ice.length; t++) if (now.ice[t]) marks[t * 4 + 2] = 255;
    this.pools(now);
    now.fire.forEach((left, t) => {
      if (left <= 0) return;
      const [x, y] = [t % w, (t / w) | 0];
      const [reach, strong] = [Math.round(SHINES[0] + (SHINES[1] - SHINES[0]) * heat(left)), 0.45 + 0.55 * lives(left)];
      const out = now.home[t] >= 0 && now.strength[now.home[t]] >= 2 ? BEHIND_WALLS : 1;
      for (let v = Math.max(0, y - reach); v <= Math.min(h - 1, y + reach); v++)
        for (let u = Math.max(0, x - reach); u <= Math.min(w - 1, x + reach); u++) {
          const near = 1 - Math.hypot(u - x, v - y) / (reach + 0.5);
          const at = (v * w + u) * 4;
          const bright = 255 * near * strong * (u === x && v === y ? 1 : out);
          marks[at] = Math.max(marks[at], bright); // the list keeps no less than 0
        }
    });
    this.state.load(marks);
  }

  /** Notes how far the water of each pool lies below its banks, on its tiles and beside them. */
  pools(now) {
    const { pool, sizes, width } = this.land;
    for (let t = 0; t < pool.length; t++) {
      if (pool[t] < 0) continue;
      const low = now.wet[t] || now.ice[t] ? EBB * (1 - now.waters[pool[t]] / sizes[pool[t]]) : 1;
      for (const n of [t, t - 1, t + 1, t - width, t + width])
        if (n === t || pool[n] < 0) this.marks[n * 4 + 1] = Math.max(this.marks[n * 4 + 1], 255 * low);
    }
  }

  /** The colour of the ground at a point, from 0 to 1. */
  colour(x, y) {
    const t = this.land.tile(x, y);
    return [0, 1, 2].map((k) => this.pixels[t * 4 + k] / 255);
  }

  /** Paints the ground at the next look, whenever that is. */
  stale() {
    this.painted = -Infinity;
  }

  drop() {
    this.colours.drop();
    this.state.drop();
  }
}
