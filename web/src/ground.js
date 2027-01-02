// What the ground looks like, tile by tile: its colour, its snow, the glow of fires, water and ice.
// Two small pictures with one pixel a tile hold it all; the graphics card blends between the pixels.

import { finish, pauses } from "./chores.js";
import { heat, lives } from "./fires.js";
import { Picture } from "./gl.js";
import { snow } from "./land.js";
import { bared } from "./lanes.js";
import { FOREST, FRESH, GRASS, MARSH, ROCK, SAND, SEA, SNOW, ripeness } from "./names.js";
import { DESERT, VOLCANO } from "./sights.js";
import { clamp, rgb } from "./theme.js";
import { fierce } from "./wildfire.js";

export const COLOURS = {
  [SEA]: "#e3d6ae", // its floor
  [FRESH]: "#c9bd97",
  [SAND]: "#eadbb2",
  [GRASS]: "#a3c97b",
  [FOREST]: "#82b36f",
  [MARSH]: "#9dbd8c",
  [ROCK]: "#bfbcb4",
  [SNOW]: "#f3f6f7",
};
const DRY = rgb("#dccb8a");
const LUSH = rgb("#6fa564");
const TRODDEN = rgb("#c9ad82"); // earth around a home
const WORN = [0.85, 0.5]; // how trodden it is, by how many tiles away the home is
const TILLED = rgb("#6f5038"); // and of a plot
const CROPS = [rgb("#6f9440"), rgb("#dcb24e")]; // on it, as they grow and when the grain is ripe
const IN_EAR = 0.5; // grain on a stalk from which on it turns golden with the season
const EARTH = rgb("#8f6b49"); // where it was dug or heaped up
const SET_ASIDE = rgb("#b9b38f"); // set aside for the dead
const FOULED = rgb("#6d5a66"); // over a plain grave and around it
const CRUST = rgb("#fbfaf6"); // of a salt flat
const MURK = rgb("#7c8a58"); // the ground of a swamp
const BASALT = rgb("#77706c"); // the rock of a volcano and of its lava
const ASHEN = rgb("#6b655c"); // ash on the ground
const RUST = [rgb("#d08a3c"), rgb("#4fb7b3")]; // around a hot spring, and the floor of it
const DUNES = rgb("#ecc983"); // the sand of a desert
const SALT = 3; // in the ground, as in the engine
const CHAR = rgb("#3a332e"); // where a fire went through
const LIVING = [GRASS, FOREST, MARSH]; // turn yellow in a drought
const [BARE, ALIVE] = [Object.values(COLOURS).map(rgb), Object.keys(COLOURS).map((kind) => LIVING.includes(+kind))]; // by kind
const BLEND = 2; // tiles around that a colour leans towards
const REPAINT = 40; // ticks after which the ground is coloured anew
const THAWS = 0.4; // seconds after which ice and the water in pools are looked at anew
const RESTS = 1.2; // and seconds, however fast the clock runs
const SOOT = 0.8; // how black a tile is that has just burnt
const SHINES = [2, 4]; // tiles that a fire lights up, the smallest and the largest
const BEHIND_WALLS = 0.45; // share of its light that comes out of a home
const THIN = 105; // of 255: how white ice is that nobody trusts yet
const EBB = 0.3; // of DROP: how far a pool falls before its last tile is dry
export const DROP = 0.6; // tiles that the surface of a dry pool lies below its banks

export class Ground {
  constructor(gl, land) {
    this.land = land;
    const { width, height } = land;
    this.colours = new Picture(gl, 0, width, height);
    this.state = new Picture(gl, 1, width, height);
    this.painted = -Infinity;
    this.dunes = desert(land);
    this.basalt = basalt(land);
    this.murky = new Set(land.bog);
    [this.base, this.next, this.pixels] = [0, 1, 2].map(() => new Uint8Array(width * height * 4));
    this.rest = [0, 1, 2, 3].map(() => new Float32Array(width * height)); // colours before they blend, and what grows
    [this.marks, this.waters] = [0, 1].map(() => new Uint8Array(width * height * 4)); // the second: what changes seldom
  }

  /** `now`: what was read of the world. `mean`: C at the shore on these days. */
  look(now, mean, chores) {
    if (now !== this.marked) this.mark((this.marked = now), chores);
    const paint = () => {
      Object.assign(this, { begun: now.tick, old: false });
      return this.paint(now, mean);
    };
    if (this.painted === -Infinity) finish(paint());
    else if (this.old || Math.abs(now.tick - this.begun) >= REPAINT) chores.begin("ground", RESTS, paint);
    if (this.fresh || (now.char.size && now.tick !== this.charred)) this.char(now);
  }

  /** Every tile a little like its neighbours, so that one ground passes into the next. */
  *paint(now, mean) {
    const { land, next: base, rest } = this;
    const { width: w, height: h, kind } = land;
    const [red, green, blue, growth] = rest;
    growth.fill(0);
    const gold = new Uint8Array(kind.length); // 1 where there is ripe grain
    const turned = ripeness(now.tick) > 0.85;
    now.plant.forEach((t, k) => {
      growth[t] = clamp(now.biomass[k] - 0.12);
      if (turned && now.grain?.[k] > IN_EAR) gold[t] = 1;
    });
    const bare = growth.slice();
    yield;
    const worn = this.worn(now);
    for (let t = 0; t < kind.length; t++) {
      if (pauses(t)) yield;
      const moist = ALIVE[kind[t]] ? Math.min(1, 0.35 + now.moist[t] * 1.4) : 1;
      const salt = land.mines?.[t] === SALT;
      const steam = land.steam?.[t] ?? 0;
      const own = steam > 0.75 ? RUST[kind[t] === FRESH ? 1 : 0] : salt ? CRUST : kind[t] === ROCK && this.basalt?.[t] ? BASALT : kind[t] === SAND && this.dunes?.[t] ? DUNES : kind[t] === MARSH && this.murky?.has(t) ? MURK : BARE[kind[t]];
      red[t] = DRY[0] + (own[0] - DRY[0]) * moist;
      green[t] = DRY[1] + (own[1] - DRY[1]) * moist;
      blue[t] = DRY[2] + (own[2] - DRY[2]) * moist;
    }
    const around = [];
    for (const channel of rest) {
      yield;
      around.push(blur(channel, w, h));
    }
    for (let k = 0; k < 3; k++) {
      const [own, near, thick] = [rest[k], around[k], around[3]];
      for (let t = 0; t < own.length; t++) {
        if (pauses(t)) yield;
        const lush = kind[t] > SAND ? Math.min(0.45, 0.9 * thick[t]) : 0;
        let c = own[t] * 0.4 + near[t] * 0.6;
        c += (LUSH[k] - c) * lush;
        if (now.ash?.[t] && kind[t] > FRESH) c += (ASHEN[k] - c) * 0.6 * now.ash[t] * (1 - lush);
        base[t * 4 + k] = c + (TRODDEN[k] - c) * worn[t];
      }
      if (land.dug) for (let t = 0; t < own.length; t++) if (land.dug[t] && kind[t] > FRESH) base[t * 4 + k] += (EARTH[k] - base[t * 4 + k]) * 0.7;
      if (now.rest) for (let t = 0; t < own.length; t++) if (now.rest[t]) base[t * 4 + k] += (SET_ASIDE[k] - base[t * 4 + k]) * 0.75;
      if (now.foul) for (let t = 0; t < own.length; t++) if (now.foul[t] > 0.03 && kind[t] > FRESH) base[t * 4 + k] += (FOULED[k] - base[t * 4 + k]) * 0.8 * Math.min(1, now.foul[t] * 1.3);
      // From afar a field is a patch of dark earth, green with what grows on it and golden when that is ripe.
      for (const [t, left] of now.beds) {
        const earth = TILLED[k] + (CROPS[gold[t]][k] - TILLED[k]) * Math.min(gold[t] ? 0.9 : 0.6, 1.3 * bare[t]);
        base[t * 4 + k] += (earth - base[t * 4 + k]) * 0.85 * left;
      }
    }
    yield;
    for (let t = 0; t < kind.length; t++) base[t * 4 + 3] = kind[t] > FRESH ? 242 * snow(land.warmth[t], mean) * (1 - (land.steam?.[t] ?? 0)) : 0;
    [this.base, this.next] = [base, this.base];
    Object.assign(this, { painted: now.tick, fresh: true });
  }

  /** Blackens what burnt, and hands the picture over. A fire spreads faster than the ground is painted. */
  char(now) {
    const { base, pixels } = this;
    Object.assign(this, { charred: now.tick, fresh: false });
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
    // Where there is a plan the lanes are drawn as paths, and no ring around each home.
    const planned = now.quarters?.some((what) => what > 0);
    if (planned) bared(now.quarters, this.land, (t, bare) => kind[t] > FRESH && (worn[t] = bare));
    const reach = planned ? 0 : WORN.length - 1;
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
  mark(now, chores) {
    const { marks } = this;
    const { width: w, height: h } = this.land;
    if (now.ice !== this.ice && (!this.ice || chores.turn("ice", THAWS))) {
      this.ice = now.ice;
      this.waters.fill(0);
      for (let t = 0; t < now.ice.length; t++) if (now.ice[t]) this.waters[t * 4 + 2] = this.isThin(now, t) ? THIN : 255;
      this.pools(now);
    }
    marks.set(this.waters);
    for (const t of now.places.doused) marks[t * 4 + 3] = 255 * now.doused[t];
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
    for (const t of now.molten ?? []) lit(t, 0.35, 0.55);
    for (const t of now.places.blaze) lit(t, 0.4 * fierce(now.blaze[t]), 0.35 + 0.5 * fierce(now.blaze[t]));
    for (const [t, bright] of now.lamps ?? []) marks[t * 4] = Math.max(marks[t * 4], 255 * bright);
    this.state.load(marks);
  }

  /** Whether ice is of a great lake and not to be trusted yet. Only such a lake is a pool of more than 8 by 8 tiles. */
  isThin({ firm }, t) {
    return firm?.length && !firm[t] && this.land.sizes[this.land.pool[t]] > 64;
  }

  /** Notes how far the water of each pool lies below its banks, on its tiles and beside them. */
  pools(now) {
    const { pool, sizes, width } = this.land;
    const { waters } = this;
    const around = [0, -1, 1, -width, width];
    for (let t = 0; t < pool.length; t++) {
      if (pool[t] < 0) continue;
      const low = 255 * (now.wet[t] || now.ice[t] ? EBB * (1 - now.waters[pool[t]] / sizes[pool[t]]) : 1);
      for (let k = 0; k < 5; k++) {
        const n = t + around[k];
        if ((!k || pool[n] < 0) && waters[n * 4 + 1] < low) waters[n * 4 + 1] = low;
      }
    }
  }

  /** The colour of the ground at a point, from 0 to 1. */
  colour(x, y) {
    const t = this.land.tile(x, y);
    return [0, 1, 2].map((k) => this.pixels[t * 4 + k] / 255);
  }

  /** Something about the ground has changed: it is painted as soon as it can be. */
  stale() {
    this.old = true;
  }

  drop() {
    this.colours.drop();
    this.state.drop();
  }
}

/** Where rock is that came out of a volcano, or undefined where there is none. */
function basalt({ sights = [], width, kind }) {
  for (let k = 0; k < sights.length; k += 4) {
    if (sights[k] !== VOLCANO) continue;
    const [x, y, reach] = [sights[k + 1], sights[k + 2], 2 * sights[k + 3]];
    return Uint8Array.from(kind, (_, t) => (Math.hypot((t % width) - x, ((t / width) | 0) - y) < reach ? 1 : 0));
  }
  return undefined;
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

/** The tiles of deserts, if there are any. */
function desert({ sights = [], width, height }) {
  let all;
  for (let k = 0; k < sights.length; k += 4) {
    const [kind, x, y, wide] = sights.subarray(k, k + 4);
    if (kind !== DESERT) continue;
    all ??= new Uint8Array(width * height);
    const reach = 0.72 * wide;
    for (let v = Math.max(0, Math.floor(y - reach)); v < Math.min(height, y + reach); v++)
      for (let u = Math.max(0, Math.floor(x - reach)); u < Math.min(width, x + reach); u++) if (Math.hypot(u - x, v - y) < reach) all[v * width + u] = 1;
  }
  return all;
}
