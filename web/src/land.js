// The lie of the land: how high it is at every point, and where its waters stand when they are full.
// The engine knows whole levels, tile by tile. Here they become one smooth surface with soft terraces.

import { FRESH, SEA } from "./names.js";
import { chance, clamp } from "./theme.js";

export const FINE = 4; // heights along the side of a tile
const RISE = 0.54; // of one level, in tiles
export const SEA_LEVEL = 0.17;
const SLOPE = 0.55; // of a tile: the part of the way between two levels that climbs
const SOFT = 0.35; // how much of an even slope is left in the terraces
const FLOOR = 0.75; // levels that the sea floor falls with every tile from the coast
const DEEPEST = 4; // tiles from the coast where it falls no more
const BED = 0.34; // of a river below its surface
const BANK = 0.1; // of a river above it
const VAULT = 1; // height of the hill over a cavern, in tiles
const HILL = [1, 2.8]; // tiles from its middle to its walls, and to the foot of that hill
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

export class Land {
  /** `map`: width, height, and tile by tile level, kind, warmth, cave, pool, flowx and flowy. */
  constructor(map) {
    Object.assign(this, map);
    this.side = this.width * FINE + 1;
    this.rows = this.height * FINE + 1;
    this.caves = Array.from(this.cave.keys()).filter((t) => this.cave[t]);
    /** Tiles of each pool. */
    this.sizes = [];
    for (const k of this.pool) if (k >= 0) this.sizes[k] = (this.sizes[k] ?? 0) + 1;
    this.offshore = this.farFrom((kind) => kind !== SEA);
    this.wild = new Float32Array(this.side * this.rows);
    /** For every height: how high full water stands there, how fresh it is, and how it flows. */
    this.water = new Float32Array(this.side * this.rows * 4);
    this.shape();
    this.caves.forEach((t) => this.hollow(t));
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

  /** Works out every height. Each comes from the nine tiles around it, the nearest above all. */
  shape() {
    const tiles = Array.from(this.level, (level, t) => {
      const sea = this.kind[t] === SEA;
      return {
        ground: sea ? (1 - this.offshore[t]) * FLOOR : level,
        surface: sea ? SEA_LEVEL : level * RISE - BANK,
        wet: sea || this.kind[t] === FRESH,
        fresh: this.kind[t] === FRESH,
        flow: [this.flowx[t], this.flowy[t]],
      };
    });
    for (let v = 0; v < this.rows; v++)
      for (let u = 0; u < this.side; u++) {
        // Points stray a little, or all coasts and rivers would run along the edges of tiles.
        const [x, y] = [u / FINE + stray(u, v, 1), v / FINE + stray(u, v, 2)];
        const across = shares(x, this.width);
        const down = shares(y, this.height);
        const around = down.flatMap(([row, b]) =>
          across.map(([column, a]) => [a * b, tiles[row * this.width + column]]),
        );
        this.point(v * this.side + u, around);
      }
  }

  /** One height. `around`: how much it leans on each of the tiles near it. */
  point(at, around) {
    const sum = (value) => around.reduce((all, [k, tile]) => all + k * value(tile), 0);
    const height = terraced(sum((tile) => tile.ground));
    this.wild[at] = height;
    const wet = sum((tile) => tile.wet);
    if (!wet) return;
    const fresh = sum((tile) => tile.fresh);
    // It falls away under dry land, or it would come out again on the far side of low banks.
    const surface = sum((tile) => tile.wet && tile.surface) / wet - 0.5 * (1 - ease(0, 0.15, wet));
    const flow = [0, 1].map((k) => sum((tile) => tile.fresh && tile.flow[k]) / (fresh || 1));
    this.water.set([surface, fresh / wet, ...flow], at * 4);
    if (!fresh) return;
    const bank = height + (Math.max(height, surface + 0.05) - height) * ease(0, 0.12, fresh);
    this.wild[at] = bank + (surface - BED - bank) * ease(0.12, 0.62, fresh);
  }

  /** Raises the hill that a cavern lies in, around a flat floor and open towards its mouth. */
  hollow(t) {
    const [x, y] = this.centre(t);
    const way = this.outlook(t);
    const floor = this.wild[this.nearest(x, y)];
    this.near(x, y, HILL[1], (at, dx, dy, far) => {
      const front = (dx * Math.sin(way) + dy * Math.cos(way)) / (far || 1);
      const fades = 1 - ease(HILL[0] + 0.2, HILL[1], far);
      const open = ease(0, 0.75, front);
      const height = this.wild[at];
      const hill = height + Math.max(0, floor + VAULT - height) * fades * (1 - open);
      const around = hill + Math.min(0, floor - hill) * fades * open;
      this.wild[at] = floor + (around - floor) * ease(HILL[0] - 0.2, HILL[0] + 0.2, far);
    });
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

  /** Levels the ground under every home, given by its tile, and lets it grow wild again elsewhere. */
  build(tiles) {
    this.heights.set(this.wild);
    for (const [x, y] of tiles.map((t) => this.centre(t))) {
      const floor = this.wild[this.nearest(x, y)];
      this.near(x, y, YARD[1], (at, dx, dy, far) => {
        this.heights[at] = floor + (this.heights[at] - floor) * ease(...YARD, far);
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

  /** Which way the door of a home or the mouth of a cavern on tile t opens: down the hill. */
  outlook(t) {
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

/** The three tiles along a side of the map that a point leans on, and how much on each. */
function shares(place, tiles) {
  const near = Math.round(place - 0.5);
  const off = place - 0.5 - near;
  const each = [(0.5 - off) ** 2 / 2, 0.75 - off ** 2, (0.5 + off) ** 2 / 2];
  return each.map((share, k) => [clamp(near + k - 1, 0, tiles - 1), share]);
}

/** How far a point is moved along one axis, in tiles: smoothly from place to place. */
function stray(u, v, axis) {
  const [x, y] = [u / WAVE, v / WAVE];
  const [i, j] = [Math.floor(x), Math.floor(y)];
  const [a, b] = [ease(0, 1, x - i), ease(0, 1, y - j)];
  const at = (dx, dy) => chance(i + dx, (j + dy) * 4 + axis);
  const near = at(0, 0) + (at(1, 0) - at(0, 0)) * a;
  const far = at(0, 1) + (at(1, 1) - at(0, 1)) * a;
  return (near + (far - near) * b - 0.5) * STRAYS;
}
