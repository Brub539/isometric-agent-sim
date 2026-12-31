// What the ground looks like, tile by tile: its colour, its snow, the glow of fires, water and ice.
// Two small pictures with one pixel a tile hold it all; the graphics card blends between the pixels.

import { heat, lives } from "./fires.js";
import { Picture } from "./gl.js";
import { snow } from "./land.js";
import { FOREST, FRESH, GRASS, MARSH, ROCK, SAND, SEA, SNOW } from "./names.js";
import { clamp, rgb } from "./theme.js";
import { fierce } from "./wildfire.js";

export const COLOURS = {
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
const WORN = [0.85, 0.5]; // how trodden it is, by how many tiles away the home is
const TILLED = rgb("#8a6a4a"); // and of a plot
const EARTH = rgb("#8f6b49"); // where it was dug or heaped up
const CHAR = rgb("#3a332e"); // where a fire went through
const LIVING = [GRASS, FOREST, MARSH]; // turn yellow in a drought
const [BARE, ALIVE] = [Object.values(COLOURS).map(rgb), Object.keys(COLOURS).map((kind) => LIVING.includes(+kind))]; // by kind
const BLEND = 2; // tiles around that a colour leans towards
const REPAINT = 40; // ticks after which the ground is coloured anew
const SOOT = 0.8; // how black a tile is that has just burnt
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
    [this.base, this.pixels] = [0, 1].map(() => new Uint8Array(width * height * 4));
    this.rest = [0, 1, 2, 3].map(() => new Float32Array(width * height)); // colours before they blend, and what grows
    [this.marks, this.waters] = [0, 1].map(() => new Uint8Array(width * height * 4)); // the second: what changes seldom
  }

  /** `now`: what was read of the world. `mean`: C at the shore on these days. */
  look(now, mean) {
    if (now !== this.marked) this.mark((this.marked = now));
    const due = Math.abs(now.tick - this.painted) >= REPAINT;
    if (due) {
      this.painted = now.tick;
      this.paint(now, mean);
    }
    if (due || (now.char.size && now.tick !== this.charred)) this.char(now);
  }

  /** Every tile a little like its neighbours, so that one ground passes into the next. */
  paint(now, mean) {
    const { land, base, rest } = this;
    const { width: w, height: h, kind } = land;
    const [red, green, blue, growth] = rest;
    growth.fill(0);
    now.plant.forEach((t, k) => {
      growth[t] = clamp(now.biomass[k] - 0.12);
    });
    const worn = this.worn(now);
    for (let t = 0; t < kind.length; t++) {
      const moist = ALIVE[kind[t]] ? Math.min(1, 0.35 + now.moist[t] * 1.4) : 1;
      const own = BARE[kind[t]];
      red[t] = DRY[0] + (own[0] - DRY[0]) * moist;
      green[t] = DRY[1] + (own[1] - DRY[1]) * moist;
      blue[t] = DRY[2] + (own[2] - DRY[2]) * moist;
    }
    const around = rest.map((channel) => blur(channel, w, h));
    for (let k = 0; k < 3; k++) {
      const [own, near, thick] = [rest[k], around[k], around[3]];
      for (let t = 0; t < own.length; t++) {
        const lush = kind[t] > SAND ? Math.min(0.45, 0.9 * thick[t]) : 0;
        let c = own[t] * 0.4 + near[t] * 0.6;
        c += (LUSH[k] - c) * lush;
        base[t * 4 + k] = c + (TRODDEN[k] - c) * worn[t];
      }
      if (land.dug) for (let t = 0; t < own.length; t++) if (land.dug[t] && kind[t] > FRESH) base[t * 4 + k] += (EARTH[k] - base[t * 4 + k]) * 0.7;
      for (const [t, left] of now.beds) base[t * 4 + k] += (TILLED[k] - base[t * 4 + k]) * 0.75 * left;
    }
    for (let t = 0; t < kind.length; t++) base[t * 4 + 3] = kind[t] > FRESH ? 242 * snow(land.warmth[t], mean) : 0;
  }

  /** Blackens what burnt, and hands the picture over. A fire spreads faster than the ground is painted. */
  char(now) {
    const { base, pixels } = this;
    this.charred = now.tick;
    pixels.set(base);
    for (const [t, left] of now.char) {
      for (let k = 0; k < 3; k++) pixels[t * 4 + k] += (CHAR[k] - base[t * 4 + k]) * SOOT * left;
      pixels[t * 4 + 3] *= 1 - SOOT * left;
    }
    this.colours.load(pixels);
  }

  /** Bare earth: around homes, and wherever many have walked. */
  worn(now) {
    const { width, kind } = this.land;
    const worn = new Float32Array(kind.length);
    const reach = WORN.length - 1;
    now.house.forEach((home, h) => {
      if (now.strength[h] <= 0) return;
      for (let y = -reach; y <= reach; y++)
        for (let x = -reach; x <= reach; x++) {
          const [far, on] = [Math.round(Math.hypot(x, y)), this.land.stands.get(home)?.squares ?? [home]];
          for (const s of on) {
            const t = s + y * width + x;
            if (far <= reach && kind[t] > FRESH) worn[t] = Math.max(worn[t], WORN[far]);
          }
        }
    });
    // And the paths that feet have trodden.
    for (let t = 0; t < kind.length; t++) if (now.worn[t] > 0.05 && kind[t] > FRESH) worn[t] = Math.max(worn[t], 0.95 * Math.min(1, now.worn[t] * 1.5));
    return worn;
  }

  /** What may change with every tick. */
  mark(now) {
    const { marks } = this;
    const { width: w, height: h } = this.land;
    if (now.ice !== this.ice) {
      this.ice = now.ice;
      this.waters.fill(0);
      for (let t = 0; t < now.ice.length; t++) if (now.ice[t]) this.waters[t * 4 + 2] = 255;
      this.pools(now);
    }
    marks.set(this.waters);
    if (now.doused) for (let t = 0; t < now.doused.length; t++) marks[t * 4 + 3] = 255 * now.doused[t];
    const lit = (t, hot, strong) => {
      const [x, y] = [t % w, (t / w) | 0];
      const reach = Math.round(SHINES[0] + (SHINES[1] - SHINES[0]) * hot);
      const out = now.home[t] >= 0 && now.strength[now.home[t]] >= 2 ? BEHIND_WALLS : 1;
      for (let v = Math.max(0, y - reach); v <= Math.min(h - 1, y + reach); v++)
        for (let u = Math.max(0, x - reach); u <= Math.min(w - 1, x + reach); u++) {
          const near = 1 - Math.hypot(u - x, v - y) / (reach + 0.5);
          const at = (v * w + u) * 4;
          const bright = 255 * near * strong * (u === x && v === y ? 1 : out);
          marks[at] = Math.max(marks[at], bright); // the list keeps no less than 0
        }
    };
    for (const t of now.places.fire) lit(t, heat(now.fire[t]), 0.45 + 0.55 * lives(now.fire[t]));
    for (const t of now.places.blaze) lit(t, 0.4 * fierce(now.blaze[t]), 0.35 + 0.5 * fierce(now.blaze[t]));
    this.state.load(marks);
  }

  /** Notes how far the water of each pool lies below its banks, on its tiles and beside them. */
  pools(now) {
    const { pool, sizes, width } = this.land;
    for (let t = 0; t < pool.length; t++) {
      if (pool[t] < 0) continue;
      const low = now.wet[t] || now.ice[t] ? EBB * (1 - now.waters[pool[t]] / sizes[pool[t]]) : 1;
      for (const n of [t, t - 1, t + 1, t - width, t + width])
        if (n === t || pool[n] < 0) this.waters[n * 4 + 1] = Math.max(this.waters[n * 4 + 1], 255 * low);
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

/** The mean over the square around each tile: first along the rows, then along the columns. */
function blur(channel, w, h) {
  const [rows, all] = [new Float32Array(channel.length), new Float32Array(channel.length)];
  const pass = (from, to, step, across, lines, n) => {
    for (let line = 0; line < lines; line++) {
      const first = line * across;
      let sum = 0;
      let count = 0;
      for (let k = 0; k < BLEND; k++, count++) sum += from[first + k * step];
      for (let k = 0; k < n; k++) {
        if (k + BLEND < n) {
          sum += from[first + (k + BLEND) * step];
          count++;
        }
        if (k > BLEND) {
          sum -= from[first + (k - BLEND - 1) * step];
          count--;
        }
        to[first + k * step] = sum / count;
      }
    }
  };
  pass(channel, rows, 1, w, h, w);
  pass(rows, all, w, 1, w, h);
  return all;
}
