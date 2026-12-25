// What people put up around their homes: fences, palisades, stone walls, gates, towers and granaries.
// Nobody says what a fort is. Each piece stands where somebody put it, joins whatever stands beside it,
// and shows by what is missing how much of it is left.

import { FOOD } from "./food.js";
import { Model, Rows } from "./gl.js";
import { TENDED } from "./plants.js";
import { Solid, around, own, programs } from "./solids.js";

const WORK = 16; // numbers for each part
const REACH = 0.5; // tiles that an arm reaches from the middle of its tile
export const [FENCE, PALISADE, STONE, GATE, TOWER, KEEP, GRANARY] = Array(7).keys();
export const DECK = 0.98; // height of a tower's platform, in tiles
export const SACKS = 9; // that fit into the front of a granary
const [WOOD, PALE, DARK, ROPE] = ["#a97c4f", "#c49a68", "#80593a", "#d9c08f"];
const ROCKS = ["#b9b5ad", "#a9a59e", "#c4c0b7", "#9f9b95"];
const WHOLE = 100; // the part that stands as long as anything does

/** Part: the order in which it goes when the piece is worn, the first ones last. */
function fence() {
  const solid = new Solid().part(0).rod([0, 0, 0], [0, 0.4, 0], [0.04, 0.035], DARK, { sides: 6 });
  solid.part(1).rod([0, 0.17, 0.035], [REACH, 0.17, 0.035], [0.025, 0.025], WOOD, { sides: 5 });
  return solid.part(2).rod([0, 0.32, 0.035], [REACH, 0.31, 0.035], [0.025, 0.025], PALE, { sides: 5 });
}

function palisade() {
  const solid = new Solid();
  const pitch = REACH / 4;
  for (let k = 0; k < 4; k++) {
    const [x, high] = [pitch * (k + 0.5), 0.76 + 0.06 * ((k * 5) % 3)];
    const colour = [WOOD, PALE, "#9b7047", "#b58a59"][k];
    solid.part([0, 2, 1, 3][k]).rod([x, 0, 0], [x, high - 0.13, 0], [0.066, 0.06], colour, { sides: 6, caps: false });
    solid.rod([x, high - 0.13, 0], [x, high, 0], [0.06, 0], "#e2c493", { sides: 6, caps: false });
  }
  for (const [y, z] of [[0.22, 0.07], [0.5, 0.07]])
    solid.part(0).box([0, y, z - 0.012], [REACH, y + 0.05, z + 0.012], ROPE);
  return solid;
}

/** Courses of blocks, every other one moved by half a block, with teeth on top. */
function stone() {
  const solid = new Solid();
  const [course, deep] = [0.16, 0.13];
  for (let row = 0; row < 4; row++)
    for (let k = 0; k < 3; k++) {
      const cuts = row % 2 ? [0, 0.17, 0.37, REACH] : [0, 0.23, 0.42, REACH];
      const inset = 0.006 * ((row * 3 + k * 5) % 4);
      const colour = ROCKS[(row * 2 + k * 3) % 4];
      solid.part(row);
      solid.box([cuts[k], row * course, -deep + inset], [cuts[k + 1] - 0.008, (row + 1) * course - 0.006, deep - inset], colour);
    }
  solid.part(4).box([0.1, 4 * course, -deep], [0.36, 4 * course + 0.12, deep], ROCKS[2]);
  return solid;
}

/** What stands in the middle of a tile where walls meet or end. */
function pier() {
  const solid = new Solid();
  for (let row = 0; row < 4; row++) solid.part(row).box([-0.155, row * 0.16, -0.155], [0.155, row * 0.16 + 0.155, 0.155], ROCKS[(row + 1) % 4]);
  return solid.part(4).box([-0.17, 0.64, -0.17], [0.17, 0.8, 0.17], ROCKS[2]);
}

function post() {
  const solid = new Solid().part(0).rod([0, 0, 0], [0, 0.8, 0], [0.085, 0.078], DARK, { sides: 7, caps: false });
  return solid.rod([0, 0.8, 0], [0, 0.95, 0], [0.078, 0], "#e2c493", { sides: 7, caps: false });
}

/** Two leaves between tall posts, along the wall. Part: 0 stays, 10 and 11 are the leaves, 20 planks. */
function gate() {
  const solid = new Solid().part(0);
  for (const x of [-0.42, 0.42]) {
    solid.rod([x, 0, 0], [x, 1.02, 0], [0.085, 0.08], DARK, { sides: 7 });
    solid.rod([x, 1.02, 0], [x, 1.1, 0], [0.1, 0.02], PALE, { sides: 7 });
  }
  solid.box([-0.5, 0.86, -0.05], [0.5, 0.96, 0.05], DARK);
  for (const side of [0, 1]) {
    solid.part(10 + side);
    for (let k = 0; k < 3; k++) {
      const x = side ? 0.012 + 0.115 * k : -0.355 + 0.115 * k;
      solid.box([x, 0.04, -0.028], [x + 0.105, 0.78 + 0.03 * ((k + side) % 2), 0.028], k % 2 ? PALE : WOOD);
    }
    const [a, b] = side ? [0.01, 0.355] : [-0.355, -0.01];
    for (const y of [0.18, 0.58]) solid.box([a, y, 0.028], [b, y + 0.06, 0.05], DARK);
  }
  for (let k = 0; k < 2; k++) solid.part(20 + k).box([-0.44, 0.3 + 0.24 * k, 0.09], [0.44, 0.39 + 0.24 * k, 0.13], "#ead0a4");
  return solid;
}

/** A platform on four legs, with a rail that leaves the ladder free. */
function tower() {
  const solid = new Solid().part(0);
  const [foot, top] = [0.4, 0.31];
  const corners = [[-1, -1], [1, -1], [1, 1], [-1, 1]];
  for (const [x, z] of corners) solid.rod([x * foot, 0, z * foot], [x * top, DECK + 0.02, z * top], [0.055, 0.045], DARK, { sides: 6 });
  corners.forEach(([x, z], k) => {
    const [u, v] = corners[(k + 1) % 4];
    solid.part(1).rod([x * 0.38, 0.2, z * 0.38], [u * 0.33, 0.78, v * 0.33], [0.024, 0.024], WOOD, { sides: 5 });
  });
  solid.part(0);
  for (let k = 0; k < 5; k++) solid.box([-0.42 + 0.168 * k, DECK - 0.05, -0.42], [-0.42 + 0.168 * k + 0.16, DECK, 0.42], k % 2 ? PALE : WOOD);
  corners.forEach(([x, z], k) => {
    const [u, v] = corners[(k + 1) % 4];
    solid.part(2).rod([x * 0.39, DECK, z * 0.39], [x * 0.39, DECK + 0.27, z * 0.39], [0.03, 0.03], DARK, { sides: 5 });
    if (k !== 2) for (const y of [0.13, 0.25]) solid.rod([x * 0.39, DECK + y, z * 0.39], [u * 0.39, DECK + y, v * 0.39], [0.022, 0.022], PALE, { sides: 5 });
  });
  solid.part(0);
  for (const x of [-0.1, 0.1]) solid.rod([x, 0, 0.62], [x, DECK + 0.08, 0.42], [0.02, 0.02], PALE, { sides: 4 });
  for (let k = 1; k < 7; k++) solid.rod([-0.1, k * 0.15, 0.62 - 0.03 * k], [0.1, k * 0.15, 0.62 - 0.03 * k], [0.016, 0.016], PALE, { sides: 4 });
  return solid;
}

/** The same in stone: a shaft with teeth around its top. */
function keep() {
  const solid = new Solid();
  const rows = 6;
  for (let row = 0; row < rows; row++) {
    const [low, high] = [(row * DECK) / rows, ((row + 1) * DECK) / rows - 0.006];
    const half = 0.43 - 0.008 * row;
    solid.part(Math.floor(row / 2));
    const cut = row % 2 ? 0.12 : -0.1;
    for (const [a, b, k] of [[-half, cut, 0], [cut + 0.008, half, 1]]) solid.box([a, low, -half], [b, high, half], ROCKS[(row + k * 2) % 4]);
  }
  for (const [x, z] of [[-1, -1], [0, -1], [1, -1], [1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0]])
    solid.part(3).box([x * 0.345 - 0.095, DECK, z * 0.345 - 0.095], [x * 0.345 + 0.095, DECK + 0.2, z * 0.345 + 0.095], ROCKS[(x + z + 4) % 4]);
  return solid;
}

/** Round, on legs that keep the mice out, with a cone of thatch. Part 10 and more: sacks. */
function granary() {
  const solid = new Solid().part(0);
  for (const [x, z] of around(5, 0.36)) {
    solid.rod([x, 0, z], [x, 0.24, z], [0.045, 0.04], DARK, { sides: 5 });
    solid.rod([x, 0.24, z], [x, 0.27, z], [0.09, 0.09], ROCKS[0], { sides: 6 });
  }
  solid.rod([0, 0.27, 0], [0, 0.32, 0], [0.52, 0.52], DARK, { sides: 12 });
  const ring = around(14, 0.46, 0.2244);
  // The front stays open, so that one sees what is in it.
  ring.forEach(([x, z], k) => {
    const [u, v] = ring[(k + 1) % 14];
    const front = z > 0.3 && v > 0.3;
    solid.part(0).face([[x, 0.32, z], [u, 0.32, v], [u, front ? 0.42 : 0.78, v], [x, front ? 0.42 : 0.78, z]], k % 2 ? ROPE : "#cdb07c");
    solid.face([[u, 0.32, v], [x, 0.32, z], [x, front ? 0.42 : 0.78, z], [u, front ? 0.42 : 0.78, v]], "#6d5338");
  });
  solid.rod([0, 0.76, 0], [0, 1.22, 0], [0.64, 0], own("#e2c68e", 0.6), { sides: 12 });
  solid.rod([0, 1.18, 0], [0, 1.27, 0], [0.05, 0.03], DARK, { sides: 6 });
  for (let k = 0; k < SACKS; k++) {
    const [row, j] = [Math.floor(k / 3), k % 3];
    solid.part(10 + k).ball([-0.2 + 0.2 * j, 0.41 + 0.12 * row, 0.27 - 0.07 * row + (j === 1 ? 0.06 : 0)], [0.11, 0.09, 0.1], own(), { sides: 7, rows: 4 });
  }
  return solid;
}

/** A pennant on a pole. Part 1 waves. */
function flag() {
  const solid = new Solid().part(0).rod([0, 0, 0], [0, 0.85, 0], [0.022, 0.016], DARK, { sides: 5 });
  solid.part(1);
  const n = 5;
  for (let k = 0; k < n; k++) {
    const at = (j) => [(0.52 * j) / n, 0.13 * (1 - j / n)];
    const [[a, up], [b, over]] = [at(k), at(k + 1)];
    const four = [[a, 0.68 - up, 0], [b, 0.68 - over, 0], [b, 0.68 + over, 0], [a, 0.68 + up, 0]];
    solid.face(four, own()).face(four.toReversed(), own());
  }
  return solid;
}

/** Low ridges of dark earth, as long as a tile, so that those of several tiles run on. */
function furrows() {
  const solid = new Solid();
  const [ridges, wide, n] = [4, 1, 32];
  const up = (v) => 0.022 - 0.026 * Math.cos(v * ridges * 2 * Math.PI) - 0.05 * Math.max(0, Math.abs(v - 0.5) - 0.46) * 20;
  const tone = (v) => ["#6f5238", "#7d5d40", "#8b6a4a"][Math.round(1 - Math.cos(v * ridges * 2 * Math.PI))];
  for (let k = 0; k < n; k++) {
    const [a, b] = [k / n, (k + 1) / n];
    const at = (x, v) => [x, up(v), (v - 0.5) * wide];
    solid.face([at(-0.5, a), at(-0.5, b), at(0.5, b), at(0.5, a)], tone((a + b) / 2));
  }
  return solid;
}

const JOIN = `
layout(location = 6) in vec4 state; // how much of it is left, the rise to its far end, its length, a jolt
layout(location = 7) in vec4 more; // for a gate: how far open, planks and height; for a granary: sacks
uniform vec4 clearing;
float kept(float index, float parts) { return clamp(state.x * parts - index, 0.0, 1.0); }
/** What hides whatever is being looked at sinks into the ground, but for its foot. */
float lowered() {
  vec2 way = normalize(eye.xz - clearing.xy), off = spot.xz - clearing.xy;
  float before = dot(off, way), beside = abs(dot(off, vec2(-way.y, way.x)));
  return 1.0 - 0.72 * clearing.w * smoothstep(0.3, 0.8, before) * (1.0 - smoothstep(2.6, 3.4, before)) * (1.0 - smoothstep(1.3, 2.0, beside));
}
/** From afar a wall is drawn higher and thicker, never longer. */
void build(vec3 p, vec3 n, float parts) {
  float grows = visible(1.0, 5.5);
  p.x *= state.z;
  p.y = p.y * lowered() * grows + p.x / ${REACH} * state.y / max(state.z, 0.01);
  p.z = p.z * grows + p.y * state.w;
  settle(p, n, 1.0);
}`;

/** Worn away part by part: what goes sinks. */
const WORN = (parts) => `${JOIN}
void main() {
  float there = part >= ${WHOLE}.0 ? 1.0 : kept(part, ${parts}.0);
  vec3 p = point;
  p.y *= mix(0.0, 1.0, there);
  if (there == 0.0) p = vec3(0, -0.2, 0);
  build(p, facing, ${parts}.0);
}`;

const LEAVES = `${JOIN}
void main() {
  vec3 p = point, n = facing;
  if (part >= 20.0) p *= step(0.5, more.y * 2.0 - (part - 20.0));
  else if (part >= 10.0) {
    float side = part - 10.0;
    vec2 hinge = vec2(side < 0.5 ? -0.37 : 0.37, 0.0);
    float turn = (side < 0.5 ? 1.0 : -1.0) * more.x * 1.5;
    float gone = step(state.x, 0.02);
    p.xz = hinge + spin(p.xz - hinge, turn);
    n.xz = spin(n.xz, turn);
    p *= 1.0 - gone;
    p.y *= 0.35 + 0.65 * smoothstep(0.0, 0.6, state.x);
  }
  p.y *= more.z;
  build(p, n, 1.0);
}`;

const STORE = `${JOIN}
void main() {
  vec3 p = point;
  bool sack = part >= 10.0;
  if (sack && more.x < part - 9.5) p = vec3(0, 0.4, 0);
  build(p, facing, 1.0);
  if (sack) tone = more.yzw * paint.rgb;
}`;

const PENNANT = `${JOIN}
void main() {
  vec3 p = point;
  float beat = time * 4.0 + spot.x;
  if (part == 1.0) p.z += 0.09 * p.x * 2.0 * sin(beat - p.x * 9.0);
  float size = visible(1.0, 13.0);
  vec3 q = p * size;
  settle(q, facing, 1.0);
}`;

const LIES = `
void main() { settle(point, facing, spot.w); }`;

export class Works {
  constructor(gl) {
    const kind = (solid, shape) => ({ programs: programs(gl, shape), model: new Model(gl, solid, WORK), rows: new Rows(WORK) });
    this.arms = { [FENCE]: kind(fence(), WORN(3)), [PALISADE]: kind(palisade(), WORN(4)), [STONE]: kind(stone(), WORN(5)) };
    this.posts = { [PALISADE]: kind(post(), WORN(1)), [STONE]: kind(pier(), WORN(5)) };
    this.gates = kind(gate(), LEAVES);
    this.towers = { [TOWER]: kind(tower(), WORN(3)), [KEEP]: kind(keep(), WORN(4)) };
    this.granaries = kind(granary(), STORE);
    this.flags = kind(flag(), PENNANT);
    this.fields = kind(furrows(), LIES);
    this.kinds = [this.arms, this.posts, this.towers].flatMap(Object.values).concat(this.gates, this.granaries, this.flags, this.fields);
  }

  gather(view) {
    this.kinds.forEach(({ rows }) => rows.clear());
    const { works, camera } = view;
    for (const piece of works?.all ?? []) if (camera.sees(piece.x, piece.y)) this.add(view, piece);
    this.till(view);
    this.kinds.forEach(({ model, rows }) => model.load(rows));
  }

  /** One piece: `arms` are the headings of the neighbours it joins, each with its length. */
  add({ land }, { x, y, what, left, arms = [], heading = 0, colour, open = 0, planks = 0, jolt = 0, sacks = 0, look = 0, made }) {
    const high = land.at(x, y);
    const put = (rows, way, rise, long, more = [0, 0, 0, 0], dress = [1, 1, 1], up = 0) =>
      rows.add(x, high + up, y, 1, ...dress, way, left, rise, long, jolt, ...more);
    const wall = what === GATE ? made : what;
    if (what === GATE) put(this.gates.rows, heading, 0, 1, [open, planks, made === FENCE ? 0.6 : 1, 0]);
    else if (this.towers[what]) put(this.towers[what].rows, heading, 0, 1);
    else if (what === GRANARY) return put(this.granaries.rows, heading, 0, 1, [sacks, ...FOOD[look]], colour);
    if (this.towers[what] && colour && left > 0.5) put(this.flags.rows, 0.9, 0, 1, [0, 0, 0, 0], colour, DECK);
    if (what === TOWER || what === KEEP || what === GATE) return;
    const straight = arms.length === 2 && Math.abs(Math.cos(arms[0][0] - arms[1][0]) + 1) < 1e-3;
    if (this.posts[wall] && !straight) put(this.posts[wall].rows, 0, 0, 1);
    for (const [way, long] of arms) {
      const far = REACH * long;
      const rise = land.at(x + far * Math.sin(way + Math.PI / 2), y + far * Math.cos(way + Math.PI / 2)) - high;
      put(this.arms[wall].rows, way, rise, long);
    }
  }

  /** The earth is dark and ridged under plants that somebody tends. */
  till({ now, land, camera }) {
    now.plant.forEach((t, k) => {
      if (now.biomass[k] <= 0 || !(now.care[k] > TENDED)) return;
      const [x, y] = land.centre(t);
      if (camera.sees(x, y)) this.fields.rows.add(x, land.at(x, y), y, 1, 1, 1, 1, 0, 1, 0, 1, 0, 0, 0, 0, 0);
    });
  }

  draw(scene) {
    for (const { programs: pair, model } of this.kinds) {
      if (!model.copies) continue;
      (scene.shading ? pair.shade : pair.lit).use({ ...scene, clearing: [...scene.interest.slice(0, 2), 1, scene.interest[2]], snowy: 1 });
      model.draw();
    }
  }
}
