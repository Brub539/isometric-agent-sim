// What lies under the grass. The island is cut at a height, everything above that is lifted off, and one looks
// into the hollows: caves, galleries, lakes and ore.

import { Model, Program, Rows, Surface } from "./gl.js";
import { RISE, SEA_LEVEL } from "./land.js";
import { LIT } from "./light.js";
import { FRESH, SEA } from "./names.js";
import { COPY, STANDING, Solid, programs } from "./solids.js";
import { chance, rgb } from "./theme.js";

/** As in the engine: the lowest block, and how many lie one above the other. */
export const DEEPEST = -6;
export const STOREYS = 16;
export const HIGHEST = DEEPEST + STOREYS - 1;
/** Metres that a block is high. */
export const BLOCK_HIGH = 20;

const HOLLOW = 0;
/** What a block can be made of, in the order of the engine: its name, its colour, and what it is good for. */
export const ROCKS = [
  ["Hollow", "#2a2622"],
  ["Earth", "#8a6242"],
  ["Sandstone", "#c0a582"],
  ["Limestone", "#dcd5bf"],
  ["Granite", "#8b8290"],
  ["Rubble", "#7d7063"],
  ["Clay", "#c9764f", "for pots that keep food"],
  ["Flint", "#4f6274", "for a better edge than plain stone"],
  ["Coal", "#26262b", "burns three times as long as wood"],
  ["Copper", "#2fa58a", "the first metal"],
  ["Rich iron", "#b5471f", "a whole iron edge out of one load"],
  ["Salt", "#f4f1ee", "keeps food through the winter"],
  ["Gold", "#f2bd2e", "treasure"],
  ["Gems", "#b04bd6", "treasure"],
];
export const FIRST_LODE = 6;
const [PROPPED, RAILS] = [2, 4]; // what people did to a block, as in the engine
const LODES = ROCKS.length - FIRST_LODE;
export const TONES = ROCKS.map(([, colour]) => rgb(colour).map((c) => c / 255));
const LAKE = [0.16, 0.42, 0.55];
const OPEN_WATER = [0.27, 0.58, 0.68];
const FARTHEST = 3; // tiles off the coast up to which the ground is drawn
export const ROOFS = 3; // blocks below the cut down to which hollows are laid open, so that one sees a cave wind on downwards
const HINTS = 7; // and down to which one still shows as a shadow
const DUST = [0.66, 0.58, 0.47]; // what lies over ore at the surface
const dusty = (rock, much) => TONES[rock].map((c, k) => c + (DUST[k] - c) * much);
const NEARBY = 90;

/** The blocks of an island, and where it is cut. */
export class Under {
  constructor(land) {
    Object.assign(this, { land, tiles: land.width * land.height, on: false, cut: 2, version: 0, mouths: [] });
  }

  /** Takes over what the engine says after something changed. */
  read(lists) {
    Object.assign(this, lists);
    this.exists = this.rock.length > 0;
    this.version++;
    if (this.exists) this.findMouths();
  }

  cell(t, z) {
    return (z - DEEPEST) * this.tiles + t;
  }

  /** The tile and the height of a block. */
  place(c) {
    return [c % this.tiles, Math.floor(c / this.tiles) + DEEPEST];
  }

  isHollow(t, z) {
    return z >= DEEPEST && z < this.land.level[t] && this.rock[this.cell(t, z)] === HOLLOW;
  }

  sides(t) {
    const { width: w, height: h } = this.land;
    const [x, y] = [t % w, (t / w) | 0];
    return [x < w - 1 ? t + 1 : -1, y < h - 1 ? t + w : -1, x ? t - 1 : -1, y ? t - w : -1];
  }

  /** Where one gets in: the tile of the first hollow, how high its floor is, and which way it opens, or -1 for a hole in the
   * ground. */
  findMouths() {
    const { level, kind } = this.land;
    this.mouths = [];
    for (const c of this.hollows) {
      const [t, z] = this.place(c);
      if (!this.isHollow(t, z)) continue;
      const way = this.sides(t).findIndex((n) => n >= 0 && level[n] === z && kind[n] > FRESH);
      if (way >= 0 || z === level[t] - 1) this.mouths.push({ t, z, way });
    }
  }

  /** Is this tile cut, or does its grass lie lower than the cut? */
  cuts(t) {
    return this.on && this.land.level[t] > this.cut + 1;
  }

  /** The height of what one sees on a tile when it is cut there, in levels, and whether that is the floor of a hollow. */
  top(t) {
    const { level, kind } = this.land;
    if (level[t] <= this.cut + 1) return { high: level[t], sunk: false, grass: true, wet: kind[t] <= FRESH };
    let z = this.cut;
    while (z >= this.cut - ROOFS && !this.isHollow(t, z)) z--;
    if (z < this.cut - ROOFS) return { high: this.cut + 1, sunk: false, block: this.cell(t, this.cut) };
    while (this.isHollow(t, z - 1)) z--;
    return { high: z, sunk: true, block: z > DEEPEST ? this.cell(t, z - 1) : -1, lake: this.water[this.cell(t, z)] > 0 };
  }

  /** How high things are drawn at a point while the island is cut. */
  at(x, y) {
    const t = this.land.tile(x, y);
    return this.cuts(t) ? this.top(t).high * RISE : this.land.at(x, y);
  }

  /** What is on tile t where it is cut, to read. */
  tell(t) {
    const { land } = this;
    if (!this.cuts(t)) return null;
    const { block, sunk, lake } = this.top(t);
    if (sunk) {
      const done = this.done[this.cell(t, this.top(t).high)];
      const dug = done & 1 ? "A dug tunnel" : "A cave";
      const fitted = [done & PROPPED ? "propped up" : "", done & RAILS ? "with rails" : ""].filter(Boolean).join(", ");
      const lines = [lake ? "An underground lake" : `${dug}${this.shows(t) ? " with daylight" : ""}${fitted ? `, ${fitted}` : ""}`];
      return [...lines, `${depth(land.level[t] - this.top(t).high)} under the grass`];
    }
    const [name, , use] = ROCKS[this.rock[block]];
    const left = this.left[block];
    return [left ? `${name}: ${left} ${left > 1 ? "loads" : "load"}, ${use}` : name, `${depth(land.level[t] - this.cut)} under the grass`];
  }

  shows(t) {
    return this.mouths.some((m) => m.t === t);
  }

  /** The ore that has come out, wherever it lies: tile, kind, loads. */
  piles() {
    const all = [];
    for (let k = 0; k + LODES < this.heaps.length; k += LODES + 1)
      for (let n = 0; n < LODES; n++) if (this.heaps[k + 1 + n] >= 0.5) all.push([this.heaps[k], FIRST_LODE + n, this.heaps[k + 1 + n]]);
    return all;
  }

  /** The ore that the cut runs through, by its kind: how many blocks of each. */
  ores() {
    const found = new Map();
    for (let t = 0; t < this.tiles; t++) {
      if (!this.cuts(t) || this.land.offshore[t] > 0) continue;
      const rock = this.rock[this.cell(t, this.cut)];
      if (rock >= FIRST_LODE) found.set(rock, (found.get(rock) ?? 0) + 1);
    }
    return found;
  }

  /** Corners of ten numbers (place, normal, colour, how open), and triangles. */
  mesh() {
    const { land, tiles } = this;
    const { width: w, offshore } = land;
    const drawn = (t) => t >= 0 && offshore[t] <= FARTHEST;
    const tops = Array.from({ length: tiles }, (_, t) => (drawn(t) ? this.top(t) : null));
    const [corners, triangles] = [[], []];
    const quad = (points, normal, colour, open) => {
      const first = corners.length / 10;
      points.forEach((p, k) => corners.push(...p, ...normal, ...colour, Array.isArray(open) ? open[k] : open));
      triangles.push(first, first + 1, first + 2, first, first + 2, first + 3);
    };
    for (let t = 0; t < tiles; t++) {
      const top = tops[t];
      if (!top) continue;
      const [x, y] = [t % w, (t / w) | 0];
      const flat = land.kind[t] === SEA ? SEA_LEVEL : top.wet ? top.high * RISE - 0.1 : top.high * RISE;
      // Below 0 the shader takes the colour of the grass.
      let colour = top.grass ? (top.wet ? OPEN_WATER : [-1, 0, 0]) : top.block < 0 ? TONES[4] : TONES[this.rock[top.block]];
      let open = 1;
      if (top.sunk) {
        if (this.rock[top.block] === HOLLOW) colour = TONES[2];
        open = Math.max(0.5, 0.86 - 0.09 * (this.cut - top.high));
      } else if (!top.grass) {
        const near = this.below(t);
        colour = colour.map((c) => c * (1 - near) * (0.95 + 0.1 * chance(top.block, 5)));
      }
      const box = (h) => [[x, h, y], [x, h, y + 1], [x + 1, h, y + 1], [x + 1, h, y]];
      quad(box(flat), [0, 1, 0], colour, open);
      if (top.lake) quad(box(top.high * RISE + 0.3), [0, 1, 0], LAKE, 0.9);
      // The walls down to each lower neighbour, storey by storey.
      this.sides(t).forEach((n, side) => {
        const low = drawn(n) ? (land.kind[n] === SEA && tops[n].grass ? 0 : tops[n].high) : Math.min(top.high, this.cut + 1) - 2;
        for (let z = top.high - 1; z >= low; z--) {
          if (z < DEEPEST) break;
          const rock = this.rock[this.cell(t, z)];
          const [a, b] = [z * RISE, Math.min((z + 1) * RISE, flat)];
          const [ends, normal] = [
            [[x + 1, y + 1], [x + 1, y], [1, 0, 0]],
            [[x, y + 1], [x + 1, y + 1], [0, 0, 1]],
            [[x, y], [x, y + 1], [-1, 0, 0]],
            [[x + 1, y], [x, y], [0, 0, -1]],
          ].map(([p, q, face]) => [[p, q], face])[side];
          const [[px, py], [qx, qy]] = ends;
          const grassy = top.grass && z === top.high - 1;
          const tone = (rock === HOLLOW ? TONES[1] : TONES[grassy ? 1 : rock]).map((c) => c * (z % 2 ? 0.94 : 1));
          const deep = tops[n]?.sunk ? 0.6 : 0.95;
          quad([[px, a, py], [qx, a, qy], [qx, b, qy], [px, b, py]], normal, tone, [deep * 0.8, deep * 0.8, deep, deep]);
        }
      });
    }
    return [new Float32Array(corners), new Uint32Array(triangles)];
  }

  /** How dark a hollow close under the cut makes the rock above it. */
  below(t) {
    for (let d = ROOFS + 1; d <= HINTS; d++) if (this.isHollow(t, this.cut - d)) return 0.3 - 0.04 * (d - ROOFS);
    return 0;
  }
}

/** So many blocks as metres. */
export const depth = (blocks) => `${blocks * BLOCK_HIGH} m`;

/** What the height of the cut is called. */
export function heightOf(z) {
  const top = (z + 1) * BLOCK_HIGH;
  return top > 0 ? `${top} m above sea` : top === 0 ? "At sea level" : `${-top} m below sea`;
}

const VERTEX = `
layout(location = 0) in vec3 place;
layout(location = 1) in vec3 facing;
layout(location = 2) in vec3 paint;
layout(location = 3) in float light;
uniform mat4 view;
out vec3 at, normal, tone;
out float open;
void main() {
  at = place;
  normal = facing;
  tone = paint;
  open = light;
  gl_Position = view * vec4(at, 1);
}`;
const FRAGMENT = `
in vec3 at, normal, tone;
in float open;
out vec4 colour;
${LIT}
void main() {
  vec3 seen = tone;
  if (tone.r < 0.0) {
    vec4 cover = texture(ground, at.xz / size);
    seen = mix(cover.rgb, vec3(0.95, 0.965, 0.98), cover.a);
  }
  vec2 grain = abs(normal.y) > 0.5 ? at.xz : vec2(at.x + at.z, at.y * 2.0);
  seen *= 0.9 + 0.13 * noise(grain * 3.1) + 0.07 * noise(grain * 9.0);
  colour = vec4(shine(seen, at, normal, open), 1);
}`;

/** The cut island as it is drawn. */
export class Cut {
  constructor(gl) {
    this.gl = gl;
    this.lit = new Program(gl, VERTEX, FRAGMENT);
    this.shade = new Program(gl, VERTEX, "void main() {}");
  }

  look(under) {
    const name = `${under.version} ${under.cut} ${under.land.moved}`;
    if (this.under === under && this.name === name) return;
    Object.assign(this, { under, name });
    const [corners, triangles] = under.mesh();
    if (this.surface) this.surface.load(corners, triangles);
    else this.surface = new Surface(this.gl, [3, 3, 3, 1], corners, triangles);
  }

  draw(scene) {
    (scene.shading ? this.shade : this.lit).use(scene);
    this.surface.draw();
  }
}

/** An opening in a bank: dark inside, with stones around it. */
function arch() {
  const solid = new Solid();
  const [dark, stones] = ["#17130f", ["#9b948a", "#b0a99d", "#857e76"]];
  solid.ball([0, 0.02, -0.12], [0.36, 0.5, 0.2], dark, { sides: 10, rows: 5, to: 0.5 });
  solid.ball([0, 0.012, 0.02], [0.36, 0.012, 0.22], dark, { sides: 10, rows: 2 });
  for (let k = 0; k <= 6; k++) {
    const a = (k / 6) * Math.PI;
    solid.ball([Math.cos(a) * 0.42, 0.03 + Math.sin(a) * 0.5, 0.02], [0.12, 0.11, 0.13], stones[k % 3], { sides: 5, rows: 3 });
  }
  return solid;
}

/** A hole in the ground. */
function hole() {
  const solid = new Solid().ball([0, 0.015, 0], [0.42, 0.012, 0.42], "#17130f", { sides: 12, rows: 2 });
  for (let k = 0; k < 9; k++) {
    const a = (k / 9) * 2 * Math.PI;
    solid.ball([Math.cos(a) * 0.45, 0.02, Math.sin(a) * 0.45], [0.12, 0.07, 0.12], ["#9b948a", "#b0a99d", "#857e76"][k % 3], { sides: 5, rows: 2 });
  }
  return solid;
}

/** Entrances on the surface, and the rust, soot and green that ore leaves in the grass above it. */
export class Mouths {
  constructor(gl) {
    this.programs = programs(gl, STANDING);
    const stain = new Solid();
    for (let k = 0; k < 5; k++) {
      const [a, r] = [k * 2.4, 0.12 + 0.07 * k];
      stain.ball([Math.cos(a) * r, 0.01, Math.sin(a) * r], [0.13 - 0.012 * k, 0.035, 0.11], [1, 1, 1, 1], { sides: 5, rows: 2 });
    }
    this.kinds = Object.fromEntries(Object.entries({ arch: arch(), hole: hole(), stain }).map(([name, solid]) => [name, { model: new Model(gl, solid, COPY), rows: new Rows(COPY) }]));
  }

  gather({ stack: under, land, camera, now }, dt, still) {
    if (!under?.exists || (still && this.seen === under.version)) return;
    this.seen = under.version;
    for (const { rows } of Object.values(this.kinds)) rows.clear();
    const { arch, hole, stain } = this.kinds;
    for (const { t, way } of under.mouths) {
      const [x, y] = land.centre(t);
      if (!camera.sees(x, y)) continue;
      if (way < 0) hole.rows.add(x, land.at(x, y), y, -1, 1, 1, 1, chance(t, 90) * 6);
      else {
        const [dx, dy] = [[1, 0], [0, 1], [-1, 0], [0, -1]][way];
        const [u, v] = [x + 0.42 * dx, y + 0.42 * dy];
        const foot = Math.min(land.at(x + 0.7 * dx, y + 0.7 * dy) + 0.02, land.at(u, v));
        arch.rows.add(u, foot, v, -1.15, 1, 1, 1, Math.atan2(dx, dy));
      }
    }
    if (!camera.distant)
      for (let t = 0; t < under.tiles; t++) {
        const rock = under.stains[t];
        if (!rock || land.kind[t] <= FRESH || now.home[t] >= 0) continue; // floors lie over it
        const [x, y] = land.centre(t).map((c, k) => c + 0.4 * (chance(t, 92 + k) - 0.5));
        if (camera.sees(x, y)) stain.rows.add(x, land.at(x, y), y, 0.6 + 0.4 * chance(t, 94), ...dusty(rock, 0.45), chance(t, 95) * 6);
      }
    for (const { model, rows } of Object.values(this.kinds)) model.load(rows, camera);
  }

  draw(scene) {
    const program = scene.shading ? this.programs.shade : this.programs.lit;
    program.use({ ...scene, snowy: 0, sway: 0, nearby: NEARBY, clearing: [0, 0, 1, 0] });
    for (const { model } of Object.values(this.kinds)) if (model.copies) model.draw(scene);
  }
}

/** Two posts and a beam under a roof. */
export function props() {
  const [wood, dark] = ["#a97c4f", "#7d5a39"];
  const solid = new Solid();
  for (const x of [-0.42, 0.42]) solid.rod([x, 0, 0], [x, 0.62, 0], [0.055, 0.05], wood, { sides: 6 });
  solid.rod([-0.5, 0.66, 0], [0.5, 0.66, 0], [0.06, 0.06], dark, { sides: 6 });
  for (const s of [-1, 1]) solid.rod([s * 0.42, 0.42, 0], [s * 0.2, 0.64, 0], [0.03, 0.03], dark, { sides: 4, caps: false });
  return solid;
}

/** Half a block of rails, from its middle outwards. */
export function rails() {
  const solid = new Solid();
  for (const x of [-0.13, 0.13]) solid.box([x - 0.018, 0.03, -0.02], [x + 0.018, 0.065, 0.5], "#8b8f96");
  for (const z of [0.05, 0.22, 0.39]) solid.box([-0.21, 0, z - 0.035], [0.21, 0.035, z + 0.035], "#7d5a39");
  return solid;
}

/** A cart. What is in it takes the colour of its row. */
export function cart() {
  const solid = new Solid().box([-0.2, 0.12, -0.27], [0.2, 0.36, 0.27], "#8a6440").box([-0.22, 0.33, -0.29], [0.22, 0.38, 0.29], "#5e5f66").box([-0.17, 0.375, -0.24], [0.17, 0.384, 0.24], "#3a2c22"); // the dark inside
  for (const x of [-0.15, 0.15]) for (const z of [-0.16, 0.16]) solid.rod([x - 0.03, 0.1, z], [x + 0.03, 0.1, z], [0.09, 0.09], "#4a4b51", { sides: 8 });
  return solid;
}

/** Lumps of ore, in the colour of the row. */
export function lumps() {
  const solid = new Solid();
  for (const [x, z, r, h] of [[0, 0, 0.2, 0.17], [0.2, 0.08, 0.14, 0.11], [-0.17, 0.1, 0.15, 0.12], [0.05, -0.19, 0.15, 0.11], [0.02, 0.02, 0.12, 0.27]])
    solid.ball([x, h * 0.5, z], [r, h, r], [1, 1, 1, 1], { sides: 5, rows: 3 });
  return solid;
}

/** What people set up below ground, and the ore that they brought to the entrances. */
export class Diggings {
  constructor(gl) {
    this.programs = programs(gl, STANDING);
    this.kinds = Object.fromEntries(Object.entries({ props: props(), rails: rails(), cart: cart(), lumps: lumps() }).map(([name, solid]) => [name, { model: new Model(gl, solid, COPY), rows: new Rows(COPY) }]));
  }

  gather(view) {
    const { stack: under, land, camera, now, moves } = view;
    for (const { rows } of Object.values(this.kinds)) rows.clear();
    if (under?.exists) {
      const { props, rails, cart, lumps } = this.kinds;
      const tone = (rock) => TONES[rock];
      for (const [t, rock, loads] of under.piles()) {
        if (now.home[t] >= 0) continue; // it lies indoors
        const [x, y] = view.room.clear(...land.centre(t).map((c, k) => c + 0.55 * (chance(t * 16 + rock, 60 + k) - 0.5)), 0.15);
        if (camera.sees(x, y)) lumps.rows.add(x, land.at(x, y), y, Math.min(0.8, 0.4 + 0.15 * Math.sqrt(loads)), ...dusty(rock, 0.25), chance(t, rock) * 6);
      }
      if (under.on)
        for (const c of under.hollows) {
          const done = under.done[c];
          if (!(done & (PROPPED | RAILS))) continue;
          const [t, z] = under.place(c);
          if (z > under.cut || !under.cuts(t) || under.top(t).high !== z) continue;
          const [x, y] = land.centre(t);
          const rail = (n) => n >= 0 && [z, z - 1, z + 1].some((h) => under.isHollow(n, h) && under.done[under.cell(n, h)] & RAILS);
          const open = under.sides(t).map((n) => n >= 0 && under.isHollow(n, z));
          if (done & PROPPED) props.rows.add(x, z * RISE, y, -0.98, 1, 1, 1, open[0] || open[2] ? Math.PI / 2 : 0);
          if (done & RAILS) {
            const ways = under.sides(t).map(rail);
            const along = ways.some(Boolean) ? ways : open;
            along.forEach((on, way) => on && rails.rows.add(x, z * RISE + 0.02, y, -1, 1, 1, 1, [Math.PI / 2, 0, -Math.PI / 2, Math.PI][way]));
          }
        }
      if (now.cart)
        for (let i = 0; i < now.px.length; i++) {
          const at = now.cart[i] > 0 && now.energy[i] > 0 ? view.beneath(i) : null;
          if (!at?.seen) continue;
          const way = moves.bodies[i]?.heading ?? 0;
          const [x, y] = [at.x + 0.42 * Math.sin(way), at.y + 0.42 * Math.cos(way)];
          cart.rows.add(x, at.high, y, -1, 1, 1, 1, way);
          lumps.rows.add(x, at.high + 0.3, y, 0.8, ...tone(now.lode[i] || 5), way);
        }
    }
    for (const { model, rows } of Object.values(this.kinds)) model.load(rows, camera);
  }

  draw(scene) {
    const program = scene.shading ? this.programs.shade : this.programs.lit;
    program.use({ ...scene, snowy: 0, sway: 0, nearby: NEARBY, clearing: [0, 0, 1, 0] });
    for (const { model } of Object.values(this.kinds)) if (model.copies) model.draw(scene);
  }
}
