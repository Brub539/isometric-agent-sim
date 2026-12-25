// The lie of the land, drawn: tiles, cliffs, water, trees. Used by the living world and by the maps.

import { chance, css, mix, rgb } from "./theme.js";
import { FOREST, FRESH, GRASS, MARSH, ROCK, SAND, SEA, SNOW } from "./names.js";

export const RISE = 0.4; // height of one terrace, in tile widths
const TERRACE = 3; // levels drawn as one: fewer, broader steps
const TREES = 10; // and from this one on for a tree here and there
const CLOSE = 60; // from this tile width on there is room for trees, tufts and the edges of tiles
const BASE = 0.6; // thickness of the slab below the sea, in terraces
const DROP = 0.18; // water lies a little below its banks
export const DEEP = "#1b6a86";
const SHALLOWS = [[5.2, "#227691"], [3.2, "#36899e"], [1.5, "#5aa9b3"]]; // rings around the coast: reach in tiles, colour

const C = {
  river: rgb("#6cc4d8"), bed: rgb("#d9cba4"), sand: rgb("#eadbb2"), grassLow: rgb("#b3cf8c"),
  grassHigh: rgb("#94ba7c"), dry: rgb("#d6cb93"), forest: rgb("#86b077"), marsh: rgb("#9dbd8c"), rock: rgb("#bfbcb4"), snow: rgb("#f3f6f7"),
  lush: rgb("#6fa564"), white: [255, 255, 255], black: [0, 0, 0], shade: rgb("#274055"),
};

export class Island {
  /** `land`: width, height, level, kind, and if known fertile, warmth, flowx, flowy. */
  constructor(land) {
    Object.assign(this, land);
    this.terrace = this.smooth(Array.from(this.level, (l) => Math.ceil(l / TERRACE)));
    this.top = Math.max(...this.terrace);
    this.coast = [];
    this.kind.forEach((kind, t) => {
      if (kind !== SEA && this.around(t, 1).some((n) => this.kind[n] === SEA)) this.coast.push(t);
    });
  }

  /** The tiles at most `reach` away, itself included. */
  around(t, reach) {
    const { width: w, height: h } = this, x = t % w, y = (t / w) | 0, out = [];
    for (let v = Math.max(0, y - reach); v <= Math.min(h - 1, y + reach); v++)
      for (let u = Math.max(0, x - reach); u <= Math.min(w - 1, x + reach); u++) out.push(v * w + u);
    return out;
  }

  /** Gives every tile the height most of its neighbours have, so that steps run in long lines. Rivers stay lowest. */
  smooth(heights) {
    const dry = (t) => this.kind[t] !== SEA && this.kind[t] !== FRESH;
    for (let round = 0; round < 3; round++)
      heights = heights.map((own, t) => {
        if (!dry(t)) return own;
        const near = this.around(t, 1).filter(dry).map((n) => heights[n]).sort((a, b) => a - b);
        return near[near.length >> 1];
      });
    return heights.map((own, t) => {
      if (this.kind[t] !== FRESH) return own;
      return Math.min(own, ...this.around(t, 1).filter(dry).map((n) => heights[n]));
    });
  }

  /** The sea around the island: rings that follow its coast. `origin` is where the corner of the world lies. */
  sea(g, [ox, oy], size) {
    for (const [reach, colour] of SHALLOWS) {
      g.fillStyle = colour;
      g.beginPath();
      for (const t of this.coast) {
        const [x, y] = this.place((t % this.width) + 0.5, ((t / this.width) | 0) + 0.5, -DROP, size);
        g.moveTo(ox + x + reach * size * 0.7, oy + y);
        g.ellipse(ox + x, oy + y, reach * size * 0.7, reach * size * 0.35, 0, 0, 7);
      }
      g.fill();
    }
  }

  /** Height of a tile's surface, in terraces. */
  ground(t) {
    return this.terrace[t] - (this.kind[t] === SEA || this.kind[t] === FRESH ? DROP : 0);
  }

  /** Where a point of the world lies in a picture whose tiles are `size` wide. z is in terraces. */
  place(x, y, z, size) {
    return [((x - y) * size) / 2, ((x + y) * size) / 4 - z * size * RISE];
  }

  /** The box around the land: left, top, right, bottom, at the size given. */
  shores(size) {
    const box = [1e9, 1e9, -1e9, -1e9];
    this.kind.forEach((kind, t) => {
      if (kind === SEA) return;
      const [x, y] = this.place((t % this.width) + 0.5, ((t / this.width) | 0) + 0.5, this.terrace[t], size);
      box[0] = Math.min(box[0], x), box[1] = Math.min(box[1], y), box[2] = Math.max(box[2], x), box[3] = Math.max(box[3], y);
    });
    return box;
  }

  /** The box around the whole map: left, top, width, height. */
  box(size) {
    const { width: w, height: h } = this;
    return [(-h * size) / 2, -this.top * size * RISE - size * 0.5, ((w + h) * size) / 2, ((w + h) * size) / 4 + (this.top + BASE) * size * RISE + size * 0.5];
  }

  /** Colour of the bare ground of one tile. `state` may hold wet and moist. */
  plain(t, state) {
    const kind = this.kind[t];
    if (kind === SAND) return C.sand;
    if (kind === ROCK) return C.rock;
    if (kind === SNOW) return C.snow;
    const c = kind === GRASS ? mix(C.grassLow, C.grassHigh, Math.min(1, this.level[t] / 7)) : kind === FOREST ? C.forest : C.marsh;
    return state.moist ? mix(C.dry, c, Math.min(1, 0.35 + state.moist[t] * 1.4)) : c;
  }

  /**
   * Works out the colour of every tile: each a little like its neighbours, so that one ground passes into the next, and
   * greener where more grows. `state.growth` and `state.snow`, if given, say how much of each there is, from 0 to 1.
   */
  tint(state = {}) {
    const { width: w, height: h, kind } = this, bare = Array.from(kind, (k, t) => (k > FRESH ? this.plain(t, state) : null));
    this.colours = bare.map((own, t) => {
      if (kind[t] === SEA) return null;
      if (kind[t] === FRESH) return state.wet && !state.wet[t] ? C.bed : C.river;
      const x = t % w, y = (t / w) | 0, sum = [0, 0, 0];
      let n = 0, green = 0;
      for (let v = Math.max(0, y - 2); v < Math.min(h, y + 3); v++)
        for (let u = Math.max(0, x - 2); u < Math.min(w, x + 3); u++) {
          const c = bare[v * w + u];
          if (!c) continue;
          for (let k = 0; k < 3; k++) sum[k] += c[k];
          green += state.growth ? state.growth[v * w + u] : 0;
          n++;
        }
      const grown = mix(mix(own, sum.map((v) => v / n), 0.6), C.lush, Math.min(0.45, (0.9 * green) / n));
      return state.snow ? mix(grown, C.snow, state.snow[t]) : grown;
    });
  }

  colour(t) {
    return this.colours[t];
  }

  /** Paints one tile, its two cliffs that face us, and what stands on it. `paint`, if given, is the colour of its top. */
  tile(g, t, size, paint = null) {
    const { width: w, height: h } = this, x = t % w, y = (t / w) | 0, z = this.ground(t), kind = this.kind[t];
    if (kind === SEA) return;
    const [cx, top] = this.place(x, y, z, size), half = size / 2, left = cx - half, right = cx + half, mid = top + size / 4, low = top + half;
    const colour = paint || this.colours[t];
    for (const side of [0, 1]) {
      // side 0 faces left (+y), side 1 faces right (+x)
      const nx = x + side, ny = y + 1 - side, edge = nx >= w || ny >= h, floor = edge ? -BASE : this.ground(ny * w + nx);
      if (floor >= z) continue;
      const drop = (z - floor) * size * RISE + 0.6, outer = side ? right : left;
      g.fillStyle = css(mix(colour, C.shade, side ? 0.22 : 0.1));
      g.beginPath();
      g.moveTo(outer, mid);
      g.lineTo(cx, low);
      g.lineTo(cx, low + drop);
      g.lineTo(outer, mid + drop);
      g.fill();
    }
    const lap = 0.35; // tiles overlap by a hair, so that no seams shine through
    g.fillStyle = css(colour);
    g.beginPath();
    g.moveTo(cx, top - lap);
    g.lineTo(right + lap, mid);
    g.lineTo(cx, low + lap);
    g.lineTo(left - lap, mid);
    g.fill();
    if (!paint) this.dress(g, t, size, z, colour);
  }

  /** Trees, tufts and pebbles. Scenery only, sparse from afar: nothing here touches the simulation. */
  dress(g, t, size, z, colour) {
    const kind = this.kind[t], x = t % this.width, y = (t / this.width) | 0;
    const spot = (k) => this.place(x + 0.2 + 0.6 * chance(t, 10 + k), y + 0.2 + 0.6 * chance(t, 20 + k), z, size);
    if (kind === FOREST) {
      if (size < TREES || chance(t, 3) > (size < CLOSE ? 0.17 : 0.4)) return;
      const cold = this.warmth ? this.warmth[t] < 14 : false;
      tree(g, ...spot(0), size * (0.75 + 0.35 * chance(t, 30)), cold, chance(t, 40));
      return;
    }
    if (size < CLOSE || chance(t, 4) > 0.35) return;
    const [px, py] = spot(1);
    if (kind === GRASS || kind === MARSH) {
      g.strokeStyle = css(mix(colour, [40, 90, 50], 0.35));
      g.lineWidth = Math.max(0.7, size / 55);
      g.beginPath();
      for (const s of [-1, 0, 1]) {
        g.moveTo(px + s * size * 0.016, py);
        g.lineTo(px + s * size * 0.034, py - size * 0.07 * (1 - 0.2 * Math.abs(s)));
      }
      g.stroke();
    } else if (kind === ROCK) dot(g, px, py, size * 0.035, css(mix(colour, C.black, 0.14)));
  }

  /** Calls f with every tile, those behind first. */
  backToFront(f) {
    const { width: w, height: h } = this;
    for (let d = 0; d < w + h - 1; d++) for (let x = Math.max(0, d - h + 1); x < Math.min(w, d + 1); x++) f((d - x) * w + x);
  }
}

export function dot(g, x, y, r, colour) {
  g.fillStyle = colour;
  g.beginPath();
  g.arc(x, y, r, 0, 7);
  g.fill();
}

function tree(g, x, y, s, cold, hue) {
  const leaf = cold ? mix([44, 98, 84], [60, 116, 92], hue) : mix([62, 128, 66], [98, 150, 62], hue);
  g.fillStyle = "rgba(20,40,40,0.22)";
  g.beginPath();
  g.ellipse(x, y, s * 0.27, s * 0.12, 0, 0, 7);
  g.fill();
  g.fillStyle = "#6b4a35";
  g.fillRect(x - s * 0.035, y - s * 0.24, s * 0.07, s * 0.25);
  if (cold) {
    for (let k = 0; k < 3; k++) {
      const w = s * (0.27 - 0.065 * k), b = y - s * (0.16 + 0.22 * k);
      g.fillStyle = css(mix(leaf, [255, 255, 255], 0.09 * k));
      g.beginPath();
      g.moveTo(x - w, b);
      g.lineTo(x, b - s * 0.36);
      g.lineTo(x + w, b);
      g.fill();
    }
  } else {
    dot(g, x, y - s * 0.44, s * 0.27, css(mix(leaf, [0, 20, 30], 0.25)));
    dot(g, x - s * 0.02, y - s * 0.47, s * 0.245, css(leaf));
    dot(g, x - s * 0.08, y - s * 0.54, s * 0.13, css(mix(leaf, [255, 255, 200], 0.25)));
  }
}
