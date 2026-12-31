// The lie of the land: how high it is at every point, and where its waters stand when they are full.
// The engine knows whole levels, tile by tile. Here they become one smooth surface with soft terraces.

import { FRESH, SEA } from "./names.js";
import { chance, clamp } from "./theme.js";

export const FINE = 4; // heights along the side of a tile
export const RISE = 0.54; // of one level, in tiles
export const SEA_LEVEL = 0.17;
const SLOPE = 0.55; // of a tile: the part of the way between two levels that climbs
const SOFT = 0.35; // how much of an even slope is left in the terraces
const FLOOR = 0.75; // levels that the sea floor falls with every tile from the coast
const DEEPEST = 4; // tiles from the coast where it falls no more
const SNOWS_BELOW = 10; // C
const BED = 0.34; // of a river below its surface
const BANK = 0.1; // of a river above it
const WAVE = 9; // points between the bends of coasts and rivers
const STRAYS = 0.95; // tiles between the farthest strays
const YARD = [0.75, 1.25]; // tiles around a home that are level, and that lie between level and wild

const ease = (from, to, v) => {
  const k = clamp((v - from) / (to - from));
  return k * k * (3 - 2 * k);
};

/** Turns an even slope into steps with rounded edges. The beach stays even. */
function terraced(level) {
  if (level < 1) return level * RISE;
  const whole = Math.floor(level);
  const part = level - whole;
  const step = ease(0.5 - SLOPE / 2, 0.5 + SLOPE / 2, part);
  return (whole + step + (part - step) * SOFT) * RISE;
}

/** How much of the ground snow covers, from 0 to 1, for a place's warmth and the mean of the season. */
export const snow = (warmth, mean) => clamp((SNOWS_BELOW - warmth - mean) / 8);

export class Land {
  /** `map`: width, height, and tile by tile level, kind, warmth, pool, flowx and flowy. */
  constructor(map) {
    Object.assign(this, map);
    this.side = this.width * FINE + 1;
    this.rows = this.height * FINE + 1;
    this.ways = []; // which way doors open, once somebody has asked
    /** Tiles of each pool. */
    this.sizes = [];
    for (const k of this.pool) if (k >= 0) this.sizes[k] = (this.sizes[k] ?? 0) + 1;
    this.offshore = this.farFrom((kind) => kind !== SEA);
    this.wild = new Float32Array(this.side * this.rows);
    /** For every height: how high full water stands there, how fresh it is, and how it flows. */
    this.water = new Float32Array(this.side * this.rows * 4);
    this.shape();
    this.heights = this.wild.slice();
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

  /** Works out every height. Each comes from the nine tiles around it, the nearest above all. There are a
   * quarter of a million, so nothing is made anew for any of them. */
  shape() {
    const { width: w, height: h, side, rows, level, kind, flowx, flowy } = this;
    const all = level.length;
    const [ground, surface] = [new Float64Array(all), new Float64Array(all)];
    const [wet, fresh] = [new Uint8Array(all), new Uint8Array(all)];
    for (let t = 0; t < all; t++) {
      const sea = kind[t] === SEA;
      fresh[t] = kind[t] === FRESH;
      wet[t] = sea || fresh[t];
      ground[t] = sea ? (1 - this.offshore[t]) * FLOOR : level[t];
      surface[t] = wet[t] ? (sea ? SEA_LEVEL : level[t] * RISE - BANK) : 0;
    }
    const table = { ground, surface, wet, fresh, flowx, flowy };
    const strays = [strayed(side, rows, 1), strayed(side, rows, 2)];
    const [tiles, much] = [new Int32Array(9), new Float64Array(9)];
    for (let v = 0; v < rows; v++)
      for (let u = 0; u < side; u++) {
        // Points stray a little, or all coasts and rivers would run along the edges of tiles.
        const at = v * side + u;
        const [x, y] = [u / FINE + strays[0][at], v / FINE + strays[1][at]];
        const [column, row] = [Math.round(x - 0.5), Math.round(y - 0.5)];
        const [across, down] = [x - 0.5 - column, y - 0.5 - row];
        for (let k = 0; k < 9; k++) {
          const [i, j] = [k % 3, (k / 3) | 0];
          tiles[k] = clamp(row + j - 1, 0, h - 1) * w + clamp(column + i - 1, 0, w - 1);
          much[k] = share(across, i) * share(down, j);
        }
        this.point(at, tiles, much, table);
      }
  }

  /** One height. `much`: how much it leans on each of the nine tiles near it. */
  point(at, tiles, much, table) {
    let [ground, wet, fresh, surface, flowx, flowy] = [0, 0, 0, 0, 0, 0];
    for (let k = 0; k < 9; k++) {
      const [t, a] = [tiles[k], much[k]];
      ground += a * table.ground[t];
      if (!table.wet[t]) continue;
      wet += a;
      surface += a * table.surface[t];
      if (!table.fresh[t]) continue;
      fresh += a;
      flowx += a * table.flowx[t];
      flowy += a * table.flowy[t];
    }
    const height = terraced(ground);
    this.wild[at] = height;
    if (!wet) return;
    // It falls away under dry land, or it would come out again on the far side of low banks.
    const top = surface / wet - 0.5 * (1 - ease(0, 0.15, wet));
    this.water[at * 4] = top;
    this.water[at * 4 + 1] = fresh / wet;
    this.water[at * 4 + 2] = flowx / (fresh || 1);
    this.water[at * 4 + 3] = flowy / (fresh || 1);
    if (!fresh) return;
    const bank = height + (Math.max(height, top + 0.05) - height) * ease(0, 0.12, fresh);
    this.wild[at] = bank + (top - BED - bank) * ease(0.12, 0.62, fresh);
  }

  /** Calls `use` with every height within reach of a point: its number, and how far off it is. */
  near(x, y, reach, use) {
    const [u, v] = [x * FINE, y * FINE];
    const span = (middle, end) => [
      Math.max(0, Math.ceil(middle - reach * FINE)),
      Math.min(end - 1, Math.floor(middle + reach * FINE)),
    ];
    const [left, right] = span(u, this.side);
    const [top, low] = span(v, this.rows);
    for (let j = top; j <= low; j++)
      for (let i = left; i <= right; i++) {
        const [dx, dy] = [(i - u) / FINE, (j - v) / FINE];
        const far = Math.hypot(dx, dy);
        if (far <= reach) use(j * this.side + i, dx, dy, far);
      }
  }

  /** The number of the height nearest to a point. */
  nearest(x, y) {
    const [u, v] = [clamp(x, 0, this.width) * FINE, clamp(y, 0, this.height) * FINE];
    return Math.round(v) * this.side + Math.round(u);
  }

  /** Levels the ground under every home, given by its tile, and lets it grow wild again elsewhere. Only
   * around homes that are new or gone does anything change. */
  build(tiles) {
    const before = this.homes ?? [];
    const [had, has] = [new Set(before), new Set(tiles)];
    const changed = [...before.filter((t) => !has.has(t)), ...tiles.filter((t) => !had.has(t))];
    this.homes = tiles;
    const anew = new Set();
    for (const [x, y] of changed.map((t) => this.centre(t)))
      this.near(x, y, YARD[1], (at) => {
        anew.add(at);
        this.heights[at] = this.wild[at];
      });
    for (const [x, y] of tiles.map((t) => this.centre(t))) {
      if (!changed.some((t) => Math.abs((t % this.width) + 0.5 - x) < 2 * YARD[1] && Math.abs(((t / this.width) | 0) + 0.5 - y) < 2 * YARD[1])) continue;
      const floor = this.wild[this.nearest(x, y)];
      this.near(x, y, YARD[1], (at, dx, dy, far) => {
        if (anew.has(at)) this.heights[at] = floor + (this.heights[at] - floor) * ease(...YARD, far);
      });
    }
  }

  /** How high the ground is at a point. */
  at(x, y) {
    const u = clamp(x * FINE, 0, this.side - 1.001);
    const v = clamp(y * FINE, 0, this.rows - 1.001);
    const at = (v | 0) * this.side + (u | 0);
    const { heights: h, side } = this;
    const [a, b] = [u % 1, v % 1];
    const far = h[at + side] * (1 - a) + h[at + side + 1] * a;
    return (h[at] * (1 - a) + h[at + 1] * a) * (1 - b) + far * b;
  }

  /** How high full water stands near a point. */
  surface(x, y) {
    return this.water[this.nearest(x, y) * 4];
  }

  tile(x, y) {
    const { width: w, height: h } = this;
    return clamp(y | 0, 0, h - 1) * w + clamp(x | 0, 0, w - 1);
  }

  /** Where tile t has its middle. */
  centre(t) {
    return [(t % this.width) + 0.5, ((t / this.width) | 0) + 0.5];
  }

  /** Which way the door of a home on tile t opens: down the hill. */
  outlook(t) {
    return (this.ways[t] ??= this.downhill(t));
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

/** How much a point leans on the k-th of three tiles in a row, when it is so far off the middle one. */
function share(off, k) {
  return k === 1 ? 0.75 - off * off : ((k ? 0.5 + off : 0.5 - off) * (k ? 0.5 + off : 0.5 - off)) / 2;
}

/** How far each point is moved along one axis, in tiles: smoothly from place to place. */
function strayed(side, rows, axis) {
  const wide = Math.ceil(side / WAVE) + 1;
  const knots = Float64Array.from({ length: wide * (Math.ceil(rows / WAVE) + 1) }, (_, k) => chance(k % wide, ((k / wide) | 0) * 4 + axis));
  const part = Float64Array.from({ length: WAVE }, (_, k) => ease(0, 1, k / WAVE));
  const all = new Float64Array(side * rows);
  for (let v = 0; v < rows; v++)
    for (let u = 0; u < side; u++) {
      const at = ((v / WAVE) | 0) * wide + ((u / WAVE) | 0);
      const [a, b] = [part[u % WAVE], part[v % WAVE]];
      const near = knots[at] + (knots[at + 1] - knots[at]) * a;
      const far = knots[at + wide] + (knots[at + wide + 1] - knots[at + wide]) * a;
      all[v * side + u] = (near + (far - near) * b - 0.5) * STRAYS;
    }
  return all;
}
