// What people have raised around their homes. The world knows one thing only: loads of wood and stone on
// a tile, with or without a door. How much of what, and what stands beside it, makes it look like a
// fence, a palisade, a stone wall, a gate or a tower. What a blow has taken from it is missing.

import { Model, Rows } from "./gl.js";
import { RISE } from "./land.js";
import { Solid, own, programs } from "./solids.js";

const WORK = 16; // numbers for each part
const REACH = 0.5; // tiles that an arm reaches from the middle of its tile
export const LIFT = RISE / 2; // tiles that each load raises a wall, as in the engine
const MOST = 6; // loads on a tile
const COURSE = LIFT / 2; // height of a row of stones
const LEAF = 0.78; // height of a door, where the wall is high enough
const [WOOD, PALE, DARK, ROPE, TIP] = ["#a97c4f", "#c49a68", "#80593a", "#d9c08f", "#e2c493"];
const ROCKS = ["#b9b5ad", "#a9a59e", "#c4c0b7", "#9f9b95"];
const EDGE = 0.46; // tiles from the middle of a tile to what goes around it
const TOP = 100; // the part on top of everything else
const [POST, DOOR, BAND] = [0, 10, 20];

/** Half a wall of stones, from the middle of a tile to its edge. Part: which stone, from below. */
function stones() {
  const solid = new Solid();
  const deep = 0.14;
  for (let row = 0; row < MOST * 2; row++)
    for (let k = 0; k < 3; k++) {
      const cuts = row % 2 ? [0, 0.17, 0.37, REACH] : [0, 0.23, 0.42, REACH];
      const inset = 0.006 * ((row * 3 + k * 5) % 4);
      const low = [cuts[k], row * COURSE, -deep + inset];
      const high = [cuts[k + 1] - 0.008, (row + 1) * COURSE - 0.006, deep - inset];
      solid.part(row * 3 + ((k * 2 + row) % 3)).box(low, high, ROCKS[(row * 2 + k * 3) % 4]);
    }
  return solid.part(TOP).box([0.12, 0, -deep], [0.36, 0.11, deep], ROCKS[2]);
}

/** Where walls of stone meet or end. */
function pier() {
  const solid = new Solid();
  for (let row = 0; row < MOST * 2; row++) {
    const half = 0.165 - 0.004 * (row % 2);
    solid.part(row * 3).box([-half, row * COURSE, -half], [half, (row + 1) * COURSE - 0.006, half], ROCKS[(row + 1) % 4]);
  }
  return solid.part(TOP).box([-0.18, 0, -0.18], [0.18, 0.13, 0.18], ROCKS[2]);
}

/** Sharpened logs side by side. Heights up to 1 are shares of the log, and what is above 1 its tip. */
function logs() {
  const solid = new Solid();
  const pitch = REACH / 4;
  for (let k = 0; k < 4; k++) {
    const [x, tip] = [pitch * (k + 0.5), 1.06 + 0.05 * ((k * 5) % 3)];
    solid.part([0, 2, 1, 3][k]).rod([x, 0, 0], [x, 1, 0], [0.066, 0.061], [WOOD, PALE, "#9b7047", "#b58a59"][k], { sides: 6, caps: false });
    solid.rod([x, 1, 0], [x, tip, 0], [0.061, 0], TIP, { sides: 6, caps: false });
  }
  for (const y of [0.3, 0.72]) solid.part(TOP).box([0, y - 0.04, 0.058], [REACH, y + 0.04, 0.082], ROPE);
  return solid;
}

function post() {
  const solid = new Solid().part(0).rod([0, 0, 0], [0, 1, 0], [0.088, 0.08], DARK, { sides: 7, caps: false });
  return solid.rod([0, 1, 0], [0, 1.19, 0], [0.08, 0], TIP, { sides: 7, caps: false });
}

/** A single load of wood: posts and two rails. */
function fence() {
  const solid = new Solid().part(0).rod([0, 0, 0], [0, 0.34, 0], [0.04, 0.035], DARK, { sides: 6 });
  solid.part(1).rod([0, 0.13, 0.035], [REACH, 0.13, 0.035], [0.025, 0.025], WOOD, { sides: 5 });
  return solid.part(2).rod([0, 0.26, 0.035], [REACH, 0.26, 0.035], [0.025, 0.025], PALE, { sides: 5 });
}

/** Two leaves between posts. Heights are shares: of the wall for the posts, of the door for the leaves. */
function gate() {
  const solid = new Solid().part(POST);
  for (const x of [-0.42, 0.42]) {
    solid.rod([x, 0, 0], [x, 1, 0], [0.09, 0.082], own(DARK, 0), { sides: 7, caps: false });
    solid.rod([x, 1, 0], [x, 1.09, 0], [0.105, 0.02], PALE, { sides: 7 });
  }
  for (const side of [0, 1]) {
    solid.part(DOOR + side);
    for (let k = 0; k < 3; k++) {
      const x = side ? 0.012 + 0.115 * k : -0.355 + 0.115 * k;
      solid.box([x, 0.04, -0.028], [x + 0.105, 0.94 + 0.03 * ((k + side) % 2), 0.028], k % 2 ? PALE : WOOD);
    }
    const [a, b] = side ? [0.01, 0.355] : [-0.355, -0.01];
    for (const y of [0.2, 0.7]) solid.box([a, y, -0.05], [b, y + 0.08, 0.05], DARK);
  }
  return solid.part(BAND).box([-0.46, 0, -0.055], [0.46, 1, 0.055], DARK);
}

/** The shaft of a tower. Part: which stone, from below. */
function shaft() {
  const solid = new Solid();
  for (let row = 0; row < MOST * 2; row++) {
    const half = 0.44 - 0.004 * row;
    const cut = row % 2 ? 0.12 : -0.1;
    [[-half, cut], [cut + 0.008, half]].forEach(([a, b], k) =>
      solid.part(row * 3 + k).box([a, row * COURSE, -half], [b, (row + 1) * COURSE - 0.006, half], ROCKS[(row + k * 2) % 4]));
  }
  for (const [x, z] of [[-1, -1], [0, -1], [1, -1], [1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0]])
    solid.part(TOP).box([x * 0.33 - 0.09, 0, z * 0.33 - 0.09], [x * 0.33 + 0.09, 0.2, z * 0.33 + 0.09], ROCKS[(x + z + 4) % 4]);
  return solid;
}

/** The wooden part of a tower: legs, as high as there is wood, and on them a platform with a rail. */
function platform() {
  const solid = new Solid().part(0);
  const [foot, top] = [0.41, 0.33];
  const corners = [[-1, -1], [1, -1], [1, 1], [-1, 1]];
  corners.forEach(([x, z], k) => {
    const [u, v] = corners[(k + 1) % 4];
    solid.part(0).rod([x * foot, 0, z * foot], [x * top, 1, z * top], [0.055, 0.045], DARK, { sides: 6, caps: false });
    solid.part(1).rod([x * 0.39, 0.2, z * 0.39], [u * 0.35, 0.8, v * 0.35], [0.024, 0.024], WOOD, { sides: 5, caps: false });
    solid.part(TOP).rod([x * 0.39, 0, z * 0.39], [x * 0.39, 0.27, z * 0.39], [0.03, 0.03], DARK, { sides: 5 });
    if (k !== 2) for (const y of [0.13, 0.25]) solid.rod([x * 0.39, y, z * 0.39], [u * 0.39, y, v * 0.39], [0.022, 0.022], PALE, { sides: 5 });
  });
  for (let k = 0; k < 5; k++) solid.box([-0.42 + 0.168 * k, -0.05, -0.42], [-0.26 + 0.168 * k, 0, 0.42], k % 2 ? PALE : WOOD);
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

const JOIN = `
layout(location = 6) in vec4 loads; // stone and wood, how far the ground rises to the far end, and length
layout(location = 7) in vec4 more; // a jolt, how far a door is open, how much of it is left, spare
uniform vec4 clearing;
/** What hides whatever is being looked at sinks into the ground, but for its foot. */
float lowered() {
  vec2 way = normalize(eye.xz - clearing.xy), off = spot.xz - clearing.xy;
  float before = dot(off, way), beside = abs(dot(off, vec2(-way.y, way.x)));
  float hides = smoothstep(0.3, 0.8, before) * (1.0 - smoothstep(2.6, 3.4, before));
  return 1.0 - 0.72 * clearing.w * hides * (1.0 - smoothstep(1.3, 2.0, beside));
}
/** From afar a wall is drawn higher and thicker, never longer. */
void build(vec3 p, vec3 n) {
  float grows = visible(1.0, 5.5);
  p.x *= loads.w;
  p.y = p.y * lowered() * grows + p.x / ${REACH} * loads.z / max(loads.w, 0.01);
  p.z = p.z * grows + p.y * more.x;
  settle(p, n, 1.0);
}
const vec3 GONE = vec3(0, -0.3, 0);
/** How long log k is, in tiles: the last load can be there in part. */
float log_(float k) {
  return (floor(loads.y + 1e-3) + step(k + 0.5, fract(loads.y + 1e-3) * 4.0)) * ${LIFT};
}
/** Where wood begins: on top of the stones. */
float sill() { return loads.x * ${LIFT}; }
`;

const MASONRY = `${JOIN}
void main() {
  vec3 p = point;
  if (part == ${TOP}.0) p = loads.x > 1.4 && loads.y < 0.3 ? p + vec3(0, floor(loads.x * 2.0 + 0.2) * ${COURSE}, 0) : GONE;
  else if (part > loads.x * 6.0 - 0.5) p = GONE;
  build(p, facing);
}`;

const TIMBER = `${JOIN}
void main() {
  vec3 p = point;
  float whole = part == ${TOP}.0 ? floor(loads.y + 1e-3) * ${LIFT} : log_(part);
  p.y = sill() + (p.y > 1.0 ? whole + p.y - 1.0 : p.y * whole);
  if (whole == 0.0) p = GONE;
  build(p, facing);
}`;

const RAILS = `${JOIN}
void main() {
  build(part < loads.y * 3.0 ? point : GONE, facing);
}`;

const LEAVES = `${JOIN}
void main() {
  vec3 p = point, n = facing;
  float wall = ceil(loads.x + loads.y - 1e-3) * ${LIFT}, leaf = min(wall, ${LEAF});
  if (part == ${BAND}.0) p.y = wall > leaf + 0.05 ? mix(leaf, wall, p.y) : 0.0;
  else if (part >= ${DOOR}.0) {
    float side = part - ${DOOR}.0;
    vec2 hinge = vec2(side < 0.5 ? -0.37 : 0.37, 0.0);
    float turn = (side < 0.5 ? 1.0 : -1.0) * more.y * 1.5;
    p.xz = hinge + spin(p.xz - hinge, turn);
    n.xz = spin(n.xz, turn);
    p.y *= leaf * (0.4 + 0.6 * smoothstep(0.0, 0.7, more.z));
    if (more.z <= 0.0) p = GONE;
  } else p.y = p.y > 1.0 ? wall + 0.06 + p.y - 1.0 : p.y * (wall + 0.06);
  build(p, n);
  if (part == 0.0 && loads.x >= loads.y) tone = vec3(0.68, 0.665, 0.635);
}`;

const LEGS = `${JOIN}
void main() {
  vec3 p = point;
  float whole = loads.y * ${LIFT};
  p.y = sill() + (part == ${TOP}.0 ? whole + p.y : p.y * whole);
  build(p, facing);
}`;

const PENNANT = `${JOIN}
void main() {
  vec3 p = point;
  if (part == 1.0) p.z += 0.18 * p.x * sin(time * 4.0 + spot.x - p.x * 9.0);
  p = p * visible(1.0, 13.0) + vec3(0, loads.x * visible(1.0, 5.5) * lowered(), 0);
  settle(p, facing, 1.0);
}`;

export class Works {
  constructor(gl) {
    const kind = (solid, shape) => ({ programs: programs(gl, shape), model: new Model(gl, solid, WORK), rows: new Rows(WORK) });
    this.stones = kind(stones(), MASONRY);
    this.piers = kind(pier(), MASONRY);
    this.logs = kind(logs(), TIMBER);
    this.posts = kind(post(), TIMBER);
    this.fences = kind(fence(), RAILS);
    this.gates = kind(gate(), LEAVES);
    this.shafts = kind(shaft(), MASONRY);
    this.platforms = kind(platform(), LEGS);
    this.flags = kind(flag(), PENNANT);
    this.kinds = Object.values(this).filter((k) => k.rows);
  }

  gather(view, dt) {
    this.kinds.forEach(({ rows }) => rows.clear());
    for (const piece of view.layout.look(view, dt)) if (view.camera.sees(piece.x, piece.y)) this.add(view, piece);
    this.kinds.forEach(({ model, rows }) => model.load(rows, view.camera));
  }

  /** One raised tile, see layout.js. */
  add({ land, now }, piece) {
    const { x, y, stone, wood, arms, straight, gate, tower, colour, jolt, open, door } = piece;
    const high = land.at(x, y);
    const put = (kind, way, rise, long, dress = [1, 1, 1], first = stone) =>
      kind.rows.add(x, high, y, 1, ...dress, way, first, wood, rise, long, jolt, open, door, 0);
    // In a straight line of wall one door across it is enough. Around a home or by itself it goes all around.
    if (gate && straight && now.home[piece.t] < 0) return put(this.gates, arms[0][0], 0, 1);
    if (gate) return this.surround(land, piece);
    if (tower) {
      if (stone > 0.1) put(this.shafts, 0, 0, 1);
      if (wood > 0.1) put(this.platforms, 0, 0, 1);
      return put(this.flags, 0.9, 0, 1, colour, (stone + wood) * LIFT);
    }
    const low = wood > 0 && Math.ceil(wood + stone - 1e-3) <= 1 && wood >= stone;
    if (!straight && !low) {
      if (stone > 0.1) put(this.piers, 0, 0, 1);
      if (wood > 0.1) put(this.posts, 0, 0, 1);
    }
    for (const [way, long] of arms) {
      const far = REACH * long;
      const rise = land.at(x + far * Math.cos(way), y - far * Math.sin(way)) - high;
      if (low) put(this.fences, way, rise, long);
      else {
        if (stone > 0.1) put(this.stones, way, rise, long);
        if (wood > 0.1) put(this.logs, way, rise, long);
      }
    }
  }

  /** A fence or a wall around a tile, with its door. */
  surround(land, { x, y, wood, stone, ring, jolt, open, door }) {
    const low = wood + stone <= 1 + 1e-3 && wood >= stone;
    const put = (kind, u, v, way, rise, long) =>
      kind.rows.add(u, land.at(u, v), v, 1, 1, 1, 1, way, stone, wood, rise, long, jolt, open, door, 0);
    const corners = new Set();
    for (const { side: [dx, dy], door: opens } of ring) {
      const [cx, cy] = [x + EDGE * dx, y + EDGE * dy];
      const way = Math.atan2(-dy, dx) + Math.PI / 2;
      if (opens && door > 0) put(this.gates, cx, cy, way, 0, 1);
      for (const end of [-1, 1]) {
        const [u, v] = [cx - EDGE * end * dy, cy + EDGE * end * dx];
        const corner = `${u.toFixed(2)},${v.toFixed(2)}`;
        const towards = Math.atan2(end * dx, end * dy); // along the side, to its middle
        if (!low && !corners.has(corner)) {
          if (stone > 0.1) put(this.piers, u, v, 0, 0, 1);
          if (wood > 0.1) put(this.posts, u, v, 0, 0, 1);
        }
        corners.add(corner);
        if (opens) continue;
        const rise = land.at(cx, cy) - land.at(u, v);
        if (low) put(this.fences, u, v, towards, rise, 2 * EDGE);
        else {
          if (stone > 0.1) put(this.stones, u, v, towards, rise, 2 * EDGE);
          if (wood > 0.1) put(this.logs, u, v, towards, rise, 2 * EDGE);
        }
      }
    }
  }

  draw(scene) {
    const clearing = [...scene.interest.slice(0, 2), 1, scene.interest[2]];
    for (const { programs: pair, model } of this.kinds) {
      if (!model.copies) continue;
      (scene.shading ? pair.shade : pair.lit).use({ ...scene, clearing, snowy: 1 });
      model.draw(scene);
    }
  }
}
