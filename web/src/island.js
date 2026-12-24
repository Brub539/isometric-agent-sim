// The lie of the land, drawn: tiles, cliffs, water, trees. Used by the living world and by the maps.

import { chance, css, mix, rgb } from "./theme.js";
import { FOREST, FRESH, GRASS, MARSH, ROCK, SAND, SEA, SNOW } from "./names.js";

export const RISE = 0.27; // height of one level, in tile widths
const BASE = 1.6; // thickness of the slab below the sea, in levels
const DROP = 0.3; // water lies a little below its banks
const OPEN_SEA = 8; // tiles from the shore where the sea is as deep as it gets, and no longer painted
export const DEEP = "#17607f";

const C = {
  shallow: rgb("#4fc3cf"), deep: rgb(DEEP), river: rgb("#5ccbe0"), bed: rgb("#c9b48a"), sand: rgb("#f0dca8"), grassLow: rgb("#a5cf6b"),
  grassHigh: rgb("#6fae5c"), dry: rgb("#d3c06f"), forest: rgb("#5f9a55"), marsh: rgb("#86a764"), rock: rgb("#a6acb3"), snow: rgb("#f6fafc"),
  soil: rgb("#94694a"), soilDark: rgb("#6d4b39"), stone: rgb("#858c96"), stoneDark: rgb("#626975"), ice: rgb("#d3e0ea"), iceDark: rgb("#a8bccc"),
  sandSide: rgb("#d6bb82"), sandDark: rgb("#b4965f"), burnt: rgb("#4a4340"), white: [255, 255, 255], black: [0, 0, 0], shade: rgb("#1c3152"),
};

export class Island {
  /** `land`: width, height, level, kind, and if known fertile, warmth, flowx, flowy. */
  constructor(land) {
    Object.assign(this, land);
    this.top = Math.max(...this.level);
    this.depth = this.fromShore();
    const n = this.width * this.height;
    this.shade = new Float32Array(n);
    for (let t = 0; t < n; t++) this.shade[t] = this.inShade(t);
  }

  /** Height of a tile's surface, in levels. */
  ground(t) {
    return this.level[t] - (this.kind[t] === SEA || this.kind[t] === FRESH ? DROP : 0);
  }

  /** Where a point of the world lies in a picture whose tiles are `size` wide. z is in levels. */
  place(x, y, z, size) {
    return [((x - y) * size) / 2, ((x + y) * size) / 4 - z * size * RISE];
  }

  /** The box around the land: left, top, right, bottom, at the size given. */
  shores(size) {
    const box = [1e9, 1e9, -1e9, -1e9];
    this.kind.forEach((kind, t) => {
      if (kind === SEA) return;
      const [x, y] = this.place((t % this.width) + 0.5, ((t / this.width) | 0) + 0.5, this.level[t], size);
      box[0] = Math.min(box[0], x), box[1] = Math.min(box[1], y), box[2] = Math.max(box[2], x), box[3] = Math.max(box[3], y);
    });
    return box;
  }

  /** The box around the whole map: left, top, width, height. */
  box(size) {
    const { width: w, height: h } = this;
    return [(-h * size) / 2, -this.top * size * RISE - size * 0.5, ((w + h) * size) / 2, ((w + h) * size) / 4 + (this.top + BASE) * size * RISE + size * 0.5];
  }

  fromShore() {
    const { width: w, height: h, kind } = this, far = new Int16Array(w * h).fill(-1);
    let ring = [];
    for (let t = 0; t < w * h; t++) if (kind[t] !== SEA) (far[t] = 0), ring.push(t);
    while (ring.length) {
      const next = [];
      for (const t of ring) {
        const x = t % w, y = (t / w) | 0;
        for (const [nx, ny] of [[x + 1, y], [x - 1, y], [x, y + 1], [x, y - 1]]) {
          const n = ny * w + nx;
          if (nx >= 0 && ny >= 0 && nx < w && ny < h && far[n] < 0) (far[n] = far[t] + 1), next.push(n);
        }
      }
      ring = next;
    }
    return far;
  }

  /** Is the afternoon sun, low on the left of the picture, behind higher ground? */
  inShade(t) {
    const { width: w, height: h } = this, x = t % w, y = (t / w) | 0, z = this.ground(t);
    for (let k = 1; k < 7; k++) {
      if (x - k < 0 || y + k >= h) return 0;
      if (this.ground((y + k) * w + x - k) > z + 0.8 * k + 0.2) return 1;
    }
    return 0;
  }

  /** Colour of the ground, given how the island is doing: `state` may hold wet, moist, scorched. */
  colour(t, state) {
    const kind = this.kind[t], level = this.level[t], grain = chance(t, level) * 0.05;
    let c;
    if (kind === SEA) return mix(C.shallow, C.deep, Math.min(1, (this.depth[t] - 1) / (OPEN_SEA - 1)) ** 0.7);
    if (kind === FRESH) return state.wet && !state.wet[t] ? mix(C.bed, C.black, grain) : C.river;
    if (kind === SAND) c = C.sand;
    else if (kind === ROCK) c = mix(C.rock, C.stone, (level % 3) * 0.18);
    else if (kind === SNOW) c = C.snow;
    else {
      c = kind === GRASS ? mix(C.grassLow, C.grassHigh, Math.min(1, level / 7)) : kind === FOREST ? C.forest : C.marsh;
      if (state.moist) c = mix(C.dry, c, Math.min(1, 0.25 + state.moist[t] * 1.5));
    }
    if (state.scorched && state.scorched[t]) c = mix(c, C.burnt, 0.7);
    c = mix(c, C.black, grain);
    return this.shade[t] ? mix(c, C.shade, 0.24) : c;
  }

  /** Paints one tile, its two cliffs that face us, and what stands on it. `paint`, if given, is the colour of its top. */
  tile(g, t, size, state = {}, paint = null) {
    const { width: w, height: h } = this, x = t % w, y = (t / w) | 0, z = this.ground(t), kind = this.kind[t];
    const [cx, top] = this.place(x, y, z, size), half = size / 2, quarter = size / 4, rise = size * RISE;
    const left = cx - half, right = cx + half, mid = top + quarter, low = top + half;
    const water = kind === SEA || kind === FRESH;
    if (kind === SEA && this.depth[t] >= OPEN_SEA) return;

    for (const side of [0, 1]) {
      // side 0 faces left (+y), side 1 faces right (+x)
      const nx = x + side, ny = y + 1 - side, edge = nx >= w || ny >= h;
      const floor = edge ? -BASE : this.ground(ny * w + nx);
      if (floor >= z || (edge && kind === SEA)) continue;
      const drop = (z - floor) * rise, outer = side ? right : left;
      let bright = C.soil, dark = C.soilDark;
      if (kind === ROCK) (bright = C.stone), (dark = C.stoneDark);
      else if (kind === SNOW) (bright = C.ice), (dark = C.iceDark);
      else if (kind === SAND) (bright = C.sandSide), (dark = C.sandDark);
      else if (kind === SEA) (bright = mix(C.deep, C.shallow, 0.18)), (dark = C.deep);
      if (paint) (bright = mix(paint, C.black, 0.12)), (dark = mix(paint, C.black, 0.26));
      else if (kind === FRESH && (!state.wet || state.wet[t])) (bright = mix(C.river, C.white, 0.3)), (dark = C.river);
      const face = side ? dark : bright;
      const wall = (from, to, colour) => {
        g.fillStyle = css(colour);
        g.beginPath();
        g.moveTo(outer, mid + from);
        g.lineTo(cx, low + from);
        g.lineTo(cx, low + to);
        g.lineTo(outer, mid + to);
        g.fill();
      };
      wall(0, drop + 0.6, face);
      if (kind === GRASS || kind === FOREST || kind === MARSH) wall(0, Math.min(drop, 0.24 * rise), mix(paint || this.colour(t, state), C.black, side ? 0.3 : 0.1));
      if (size > 14) {
        g.strokeStyle = css(mix(face, C.black, 0.14));
        g.lineWidth = Math.max(0.6, size / 60);
        g.beginPath();
        for (let k = 1; k < z - floor - 0.05; k++) {
          g.moveTo(outer, mid + k * rise);
          g.lineTo(cx, low + k * rise);
        }
        g.stroke();
      }
    }

    const colour = paint || this.colour(t, state);
    const lap = 0.35; // tiles overlap by a hair, so that no seams shine through
    g.fillStyle = css(colour);
    g.beginPath();
    g.moveTo(cx, top - lap);
    g.lineTo(right + lap, mid);
    g.lineTo(cx, low + lap);
    g.lineTo(left - lap, mid);
    g.fill();
    if (water || size < 14) return;

    // Light on edges that stand proud, shade at the foot of walls.
    for (const side of [0, 1]) {
      const nx = x - 1 + side, ny = y - side;
      if (nx < 0 || ny < 0) continue;
      const rises = this.ground(ny * w + nx) - z, outer = side ? right : left;
      if (rises > 0.5) {
        g.fillStyle = css(C.shade, 0.16);
        g.beginPath();
        g.moveTo(cx, top);
        g.lineTo(outer, mid);
        g.lineTo(outer + (cx - outer) * 0.3, mid + quarter * 0.0);
        g.lineTo(cx, top + quarter * 0.55);
        g.fill();
      } else if (rises < -0.2 && !this.shade[t]) {
        g.strokeStyle = css(C.white, 0.45);
        g.lineWidth = Math.max(0.7, size / 50);
        g.beginPath();
        g.moveTo(cx, top);
        g.lineTo(outer, mid);
        g.stroke();
      }
    }
    if (!paint) this.dress(g, t, size, z, colour);
  }

  /** Trees, tufts, reeds and pebbles. Scenery only: nothing here touches the simulation. */
  dress(g, t, size, z, colour) {
    const kind = this.kind[t], x = t % this.width, y = (t / this.width) | 0;
    const spot = (k) => this.place(x + 0.15 + 0.7 * chance(t, 10 + k), y + 0.15 + 0.7 * chance(t, 20 + k), z, size);
    if (kind === FOREST) {
      const n = 1 + (chance(t, 3) > 0.45);
      const spots = Array.from({ length: n }, (_, k) => spot(k)).sort((a, b) => a[1] - b[1]);
      spots.forEach(([px, py], k) => tree(g, px, py, size * (0.62 + 0.3 * chance(t, 30 + k)), this.warmth ? this.warmth[t] < 14 : false, chance(t, 40 + k)));
      return;
    }
    if (size < 22) return;
    const n = (chance(t, 4) * 4) | 0;
    for (let k = 0; k < n; k++) {
      const [px, py] = spot(k), r = chance(t, 50 + k);
      if (kind === GRASS || kind === MARSH) {
        g.strokeStyle = css(mix(colour, [20, 70, 40], 0.42));
        g.lineWidth = Math.max(0.7, size / 55);
        const tall = size * (kind === MARSH ? 0.13 : 0.06);
        g.beginPath();
        for (const s of [-1, 0, 1]) {
          g.moveTo(px + s * size * 0.016, py);
          g.lineTo(px + s * size * 0.034, py - tall * (1 - 0.2 * Math.abs(s)));
        }
        g.stroke();
        if (kind === GRASS && r < 0.2) dot(g, px + size * 0.06, py, size * 0.018, ["#ffffff", "#ffe07a", "#f4a9cd"][(r * 15) | 0]);
      } else if (kind === ROCK) {
        const s = size * (0.025 + 0.03 * r);
        g.fillStyle = css(mix(colour, C.black, 0.22));
        g.beginPath();
        g.ellipse(px, py, s, s * 0.65, 0, 0, 7);
        g.fill();
        g.fillStyle = css(mix(colour, C.white, 0.25));
        g.beginPath();
        g.ellipse(px, py - s * 0.3, s * 0.85, s * 0.5, 0, 0, 7);
        g.fill();
      } else if (kind === SAND) dot(g, px, py, size * 0.012, css(mix(colour, [110, 80, 40], 0.3)));
    }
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
