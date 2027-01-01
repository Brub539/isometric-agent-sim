// The lie of the land: blocks. Every tile has one flat top, as high as the engine has it, and upright sides
// down to whatever lies lower beside it. Waters lie flat on their tiles, in beds sunk into them.

import { FRESH, SEA } from "./names.js";
import { clamp } from "./theme.js";

export const RISE = 0.42; // of one level, in tiles
export const SEA_LEVEL = 0.17;
const FLOOR = 0.75; // levels that the sea floor falls with every tile from the coast
const DEEPEST = 4; // tiles from the coast where it falls no more
const SNOWS_BELOW = 10; // C
export const BED = 0.34; // of a river below its surface
export const BANK = 0.1; // of a river above it
const ABOVE = { water: 0.34, land: 0.1 }; // tiles that a floor on pillars lies above either
export const PILLARS = 4; // that carry a floor, as in the engine
const LEVEL = 2; // loads of earth that change it, as in the engine

/** How much of the ground snow covers, from 0 to 1, for a place's warmth and the mean of the season. */
export const snow = (warmth, mean) => clamp((SNOWS_BELOW - warmth - mean) / 8);

/** The places at which two lists of the same kind and length differ. Most don't, so four bytes at a time are compared. */
function differing(old, own) {
  const [a, b] = [old, own].map((list) => new Uint32Array(list.buffer, list.byteOffset, list.byteLength >> 2));
  const all = [];
  const look = (from, to) => {
    for (let t = from; t < to; t++) if (old[t] !== own[t]) all.push(t);
  };
  const each = old.BYTES_PER_ELEMENT;
  for (let k = 0; k < a.length; k++) {
    if (a[k] === b[k]) continue;
    const t = Math.floor((4 * k) / each);
    look(t, t + Math.max(1, 4 / each));
  }
  look(Math.floor((4 * a.length) / each), old.length);
  return all;
}

export class Land {
  /** `map`: width, height, and tile by tile level, kind, warmth, pool, flowx and flowy, and what people have
   * done to it: how many loads of earth lie there more than there were, and how many pillars. */
  constructor(map) {
    Object.assign(this, map);
    /** By the tiles that carry a floor on pillars: how high it lies. */
    this.floors = new Map();
    /** And by those of the sea that low water has bared. */
    this.bared = new Map();
    /** How often the ground has been seen to change, and the tiles where it has, until they are drawn. */
    [this.moved, this.changed] = [0, new Set()];
    this.raised = 0; // how often a whole level has
    this.ways = []; // which way the ground falls, once somebody has asked
    this.stands = new Map(); // the homes on it, by their tiles: see standing.js
    this.count();
    this.offshore = this.farFrom((kind) => kind !== SEA);
    /** How high the top of each tile lies, and the full water on it. Of dry land the second is 0. */
    [this.tops, this.waters] = [0, 1].map(() => new Float32Array(this.level.length));
    this.shape();
  }

  /** Tiles of each pool. */
  count() {
    const { pool } = this;
    let last = -1;
    for (let t = 0; t < pool.length; t++) if (pool[t] > last) last = pool[t];
    this.sizes = new Array(last + 1).fill(0);
    for (let t = 0; t < pool.length; t++) if (pool[t] >= 0) this.sizes[pool[t]]++;
  }

  /** Takes over a map on which people have moved earth, set pillars or turned a river. */
  reshape(map) {
    const others = new Set();
    for (const name of ["level", "dug", "props", "flowx", "flowy"]) {
      const before = others.size;
      for (const t of differing(this[name], map[name])) others.add(t);
      if (name === "level" && others.size > before) this.raised++;
    }
    const wet = (kind) => kind === FRESH || kind === SEA;
    const { kind } = this;
    for (let t = 0; t < kind.length; t++) if (kind[t] !== map.kind[t] && wet(kind[t]) !== wet(map.kind[t])) others.add(t);
    Object.assign(this, map);
    if (!others.size) return;
    this.count();
    this.moved++;
    this.ways = [];
    for (const t of others) {
      this.changed.add(t);
      this.lie(t);
    }
  }

  /** How high everything lies. */
  shape() {
    for (let t = 0; t < this.level.length; t++) this.lie(t);
  }

  /** How high tile t lies. A single load of earth is half a step. */
  lie(t) {
    const { level, kind, dug, props, tops, waters } = this;
    const sea = kind[t] === SEA;
    waters[t] = sea ? SEA_LEVEL : kind[t] === FRESH ? level[t] * RISE - BANK : 0;
    if (sea) tops[t] = (1 - this.offshore[t]) * FLOOR * RISE;
    else tops[t] = kind[t] === FRESH ? waters[t] - BED : (level[t] + (dug ? 0.5 * (dug[t] % LEVEL) : 0)) * RISE;
    // Floors that rest on pillars lie over water, or just above the ground of their tile.
    if (props?.[t] >= PILLARS) this.floors.set(t, waters[t] ? waters[t] + ABOVE.water : tops[t] + ABOVE.land);
    else if (this.floors.size) this.floors.delete(t);
  }

  /** Tiles from each tile to the nearest of a kind, up to DEEPEST. */
  farFrom(right) {
    const { width: w, height: h } = this;
    const far = Array.from(this.kind, (kind) => (right(kind) ? 0 : DEEPEST));
    for (let round = 1; round < DEEPEST; round++)
      far.forEach((d, t) => {
        if (d !== round - 1) return;
        const [x, y] = [t % w, (t / w) | 0];
        const sides = [x && t - 1, x < w - 1 && t + 1, y && t - w, y < h - 1 && t + w];
        for (const n of sides) if (n !== false && far[n] > round) far[n] = round;
      });
    return far;
  }

  /** How high the ground is at a point, or the floor on pillars there. */
  at(x, y) {
    const t = this.tile(x, y);
    // Who walks on ice stands on it, and not on the bed of the lake; who walks on the flats at ebb, on them.
    const low = this.ice?.[t] ? Math.max(this.tops[t], this.waters[t]) : this.tops[t];
    return (this.floors.size && this.floors.get(t)) || (this.bared.size && this.bared.get(t)) || low;
  }

  /** The sea has fallen, or come back: `firm` says of each tile whether one can stand on it. */
  fall(firm) {
    if (firm === this.firm || !firm?.length || !this.flats?.length) return;
    this.firm = firm;
    this.bared.clear();
    for (const t of this.flats) if (firm[t]) this.bared.set(t, SEA_LEVEL + 0.05);
  }

  /** How high full water stands at a point. */
  surface(x, y) {
    return this.waters[this.tile(x, y)];
  }

  tile(x, y) {
    const { width: w, height: h } = this;
    return clamp(y | 0, 0, h - 1) * w + clamp(x | 0, 0, w - 1);
  }

  /** Where the building on tile t has its middle, or else the tile. */
  place(t) {
    const home = this.stands.get(t);
    return home ? [home.x, home.y] : this.centre(t);
  }

  /** Where tile t has its middle. */
  centre(t) {
    return [(t % this.width) + 0.5, ((t / this.width) | 0) + 0.5];
  }

  /** Which way the door of a home on tile t opens. Where none stands: down the hill. */
  outlook(t) {
    const home = this.stands.get(t);
    return home ? (home.way * Math.PI) / 2 : (this.ways[t] ??= this.downhill(t));
  }

  downhill(t) {
    const [x, y] = this.centre(t);
    const sides = [0, 1, 2, 3].map((k) => (k * Math.PI) / 2);
    const high = (way) => this.level[this.tile(x + Math.sin(way), y + Math.cos(way))];
    const falls = (way) => high(way + Math.PI) - high(way);
    return sides.reduce((best, way) => (falls(way) > falls(best) ? way : best));
  }

  /** The middle of the dry land, in tiles. */
  middle() {
    const dry = this.dry().map((t) => this.centre(t));
    const half = (k) => {
      const all = dry.map((p) => p[k]);
      return (Math.min(...all) + Math.max(...all)) / 2;
    };
    return { x: half(0), y: half(1) };
  }

  /** The points of the land that lie farthest out, all around. */
  rim() {
    const dry = this.dry().map((t) => this.centre(t));
    return Array.from({ length: 24 }, (_, k) => {
      const [a, b] = [Math.cos((k * Math.PI) / 12), Math.sin((k * Math.PI) / 12)];
      return dry.reduce((best, p) => (p[0] * a + p[1] * b > best[0] * a + best[1] * b ? p : best));
    });
  }

  dry() {
    return Array.from(this.kind.keys()).filter((t) => this.kind[t] !== SEA);
  }
}

