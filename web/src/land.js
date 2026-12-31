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
const ABOVE = { water: 0.34, land: 0.1 }; // tiles that a floor on pillars lies above either
export const PILLARS = 4; // that carry a floor, as in the engine
const LEVEL = 2; // loads of earth that change it, as in the engine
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
  /** `map`: width, height, and tile by tile level, kind, warmth, pool, flowx and flowy, and what people have
   * done to it: how many loads of earth lie there more than there were, and how many pillars. */
  constructor(map) {
    Object.assign(this, map);
    /** By the tiles that carry a floor on pillars: how high it lies. */
    this.floors = new Map();
    /** How often the ground has been seen to change, and the tiles whose waters have, until they are drawn. */
    [this.moved, this.turned] = [0, new Set()];
    this.side = this.width * FINE + 1;
    this.rows = this.height * FINE + 1;
    this.ways = []; // which way the ground falls, once somebody has asked
    this.stands = new Map(); // the homes on it, by their tiles: see standing.js
    this.count();
    this.offshore = this.farFrom((kind) => kind !== SEA);
    this.wild = new Float32Array(this.side * this.rows);
    /** For every height: how high full water stands there, how fresh it is, and how it flows. */
    this.water = new Float32Array(this.side * this.rows * 4);
    this.strays = [strayed(this.side, this.rows, 1), strayed(this.side, this.rows, 2)];
    this.shape();
    this.heights = this.wild.slice();
    this.lay();
  }

  /** Tiles of each pool. */
  count() {
    this.sizes = [];
    for (const k of this.pool) if (k >= 0) this.sizes[k] = (this.sizes[k] ?? 0) + 1;
  }

  /** Takes over a map on which people have moved earth, set pillars or turned a river. Only the heights near what is
   * different are worked out anew, and homes there have to be built again. */
  reshape(map) {
    const other = (names) => (t) => names.some((name) => this[name][t] !== map[name][t]);
    const [ground, water] = [other(["level", "dug", "props"]), other(["flowx", "flowy"])];
    const wet = (kind) => kind === FRESH || kind === SEA;
    const flooded = (t) => wet(this.kind[t]) !== wet(map.kind[t]);
    const all = Array.from(this.kind.keys());
    const changed = all.filter((t) => ground(t) || flooded(t) || water(t));
    for (const t of all) if (flooded(t) || (wet(map.kind[t]) && (ground(t) || water(t)))) this.turned.add(t);
    Object.assign(this, map);
    this.count();
    if (!changed.length) return;
    this.moved++;
    this.ways = [];
    const near = new Uint8Array(this.wild.length);
    for (const t of changed) {
      const [x, y] = [(t % this.width) * FINE, ((t / this.width) | 0) * FINE];
      for (let v = Math.max(0, y - 2 * FINE); v <= Math.min(this.rows - 1, y + 3 * FINE); v++)
        near.fill(1, v * this.side + Math.max(0, x - 2 * FINE), v * this.side + Math.min(this.side - 1, x + 3 * FINE) + 1);
    }
    this.shape(near);
    this.heights.set(this.wild);
    this.homes = [];
    this.lay();
  }

  /** Lays the floors that rest on pillars: over water, or level with the highest ground of their tile. */
  lay() {
    this.floors.clear();
    this.props?.forEach((n, t) => {
      if (n < PILLARS) return;
      const [x, y] = this.centre(t);
      let high = [SEA, FRESH].includes(this.kind[t]) ? this.surface(x, y) + ABOVE.water : -1;
      this.near(x, y, 0.5, (at) => (high = Math.max(high, this.wild[at] + ABOVE.land)));
      this.floors.set(t, high);
    });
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

  /** Works out every height, or those marked in `near`. Each comes from the nine tiles around it, the nearest above all. There are a
   * quarter of a million, so nothing is made anew for any of them. */
  shape(near) {
    const { width: w, height: h, side, rows, level, kind, flowx, flowy } = this;
    const all = level.length;
    const [ground, surface] = [new Float64Array(all), new Float64Array(all)];
    const [wet, fresh] = [new Uint8Array(all), new Uint8Array(all)];
    for (let t = 0; t < all; t++) {
      const sea = kind[t] === SEA;
      fresh[t] = kind[t] === FRESH;
      wet[t] = sea || fresh[t];
      // A single load of earth is half a step.
      const half = this.dug ? 0.5 * (this.dug[t] % LEVEL) : 0;
      ground[t] = sea ? (1 - this.offshore[t]) * FLOOR : level[t] + half;
      surface[t] = wet[t] ? (sea ? SEA_LEVEL : level[t] * RISE - BANK) : 0;
    }
    const table = { ground, surface, wet, fresh, flowx, flowy };
    const { strays } = this;
    const [tiles, much] = [new Int32Array(9), new Float64Array(9)];
    for (let v = 0; v < rows; v++)
      for (let u = 0; u < side; u++) {
        // Points stray a little, or all coasts and rivers would run along the edges of tiles.
        const at = v * side + u;
        if (near && !near[at]) continue;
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
    this.water.fill(0, at * 4, at * 4 + 4);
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

  /** Levels the ground under every building, given by its squares, and lets it grow wild again elsewhere. Only
   * around those that are new or gone does anything change. */
  build(plots) {
    const name = (p) => `${p.corner} ${p.wide} ${p.deep}`;
    const before = this.homes ?? [];
    const [had, has] = [before, plots].map((all) => new Set(all.map(name)));
    const changed = [...before.filter((p) => !has.has(name(p))), ...plots.filter((p) => !had.has(name(p)))];
    this.homes = plots;
    const middle = ({ corner, wide, deep }) => [(corner % this.width) + wide / 2, ((corner / this.width) | 0) + deep / 2];
    // How far off a point is, as if a building were as small as a square.
    const beside = ({ wide, deep }, dx, dy) => Math.hypot(Math.max(0, Math.abs(dx) - (wide - 1) / 2), Math.max(0, Math.abs(dy) - (deep - 1) / 2));
    const reach = ({ wide, deep }) => YARD[1] + Math.hypot(wide - 1, deep - 1) / 2;
    const around = (p, use) => this.near(...middle(p), reach(p), (at, dx, dy) => {
      const far = beside(p, dx, dy);
      if (far <= YARD[1]) use(at, far);
    });
    const anew = new Set();
    for (const p of changed)
      around(p, (at) => {
        anew.add(at);
        this.heights[at] = this.wild[at];
      });
    for (const p of plots) {
      if (this.floors.has(p.corner)) continue;
      const [x, y] = middle(p);
      const meets = (q) => middle(q).every((v, k) => Math.abs(v - [x, y][k]) < reach(p) + reach(q));
      if (!changed.some(meets)) continue;
      const floor = this.wild[this.nearest(x, y)];
      around(p, (at, far) => {
        if (anew.has(at)) this.heights[at] = floor + (this.heights[at] - floor) * ease(...YARD, far);
      });
    }
  }

  /** How high the ground is at a point, or the floor on pillars there. */
  at(x, y) {
    if (this.floors.size) {
      const floor = this.floors.get(this.tile(x, y));
      if (floor !== undefined) return floor;
    }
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
